use std::collections::{BTreeMap, BTreeSet};

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crayon_core::{
    Actor, ActorType, CorrelationContext, CrayonError, EventEnvelope, Permission, RiskLevel,
};

use crate::ids::WorkItemId;
use crate::status::{SideStateReason, WorkStatus};

/// Domain roles understood by the work state machine. The transition table
/// declares which roles may perform each transition; each role maps onto
/// `crayon-core` RBAC permissions (`work_item:<action>`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WorkRole {
    /// Creates/triages items and moves `Inbox -> Backlog`.
    Contributor,
    /// Plans work: `Backlog/Planned/Ready`, estimates, assignment, cancel, defer.
    Planner,
    /// Executes work: `Assigned -> InProgress -> Review`, `Blocked`/`Waiting`.
    Executor,
    /// Reviews work in `Review`: accept, request changes, or reject.
    Reviewer,
    /// Final approval gate: `ApprovalRequired -> Done/Rejected`.
    Approver,
    /// Administrative override (reopen terminal states, bypass soft guards).
    Admin,
    /// Non-human actors (agent/workflow/system) executing within a lease.
    Automation,
}

impl WorkRole {
    pub const ALL: [WorkRole; 7] = [
        WorkRole::Contributor,
        WorkRole::Planner,
        WorkRole::Executor,
        WorkRole::Reviewer,
        WorkRole::Approver,
        WorkRole::Admin,
        WorkRole::Automation,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Contributor => "contributor",
            Self::Planner => "planner",
            Self::Executor => "executor",
            Self::Reviewer => "reviewer",
            Self::Approver => "approver",
            Self::Admin => "admin",
            Self::Automation => "automation",
        }
    }
}

impl std::fmt::Display for WorkRole {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Minimum role -> permission contract the state machine enforces. Tenants may
/// define finer RBAC roles in `crayon-core`.
pub fn default_role_permissions(role: WorkRole) -> BTreeSet<Permission> {
    let p = Permission::new;
    match role {
        WorkRole::Contributor => BTreeSet::from([
            p("work_item", "create"),
            p("work_item", "read"),
            p("work_item", "triage"),
            p("work_item", "comment"),
        ]),
        WorkRole::Planner => BTreeSet::from([
            p("work_item", "create"),
            p("work_item", "read"),
            p("work_item", "triage"),
            p("work_item", "comment"),
            p("work_item", "plan"),
            p("work_item", "prioritize"),
            p("work_item", "assign"),
            p("work_item", "cancel"),
            p("work_item", "defer"),
            p("work_item", "link"),
            p("work_item", "reopen"),
        ]),
        WorkRole::Executor => BTreeSet::from([
            p("work_item", "read"),
            p("work_item", "comment"),
            p("work_item", "start"),
            p("work_item", "submit_review"),
            p("work_item", "block"),
            p("work_item", "wait"),
            p("work_item", "resume"),
        ]),
        WorkRole::Reviewer => BTreeSet::from([
            p("work_item", "read"),
            p("work_item", "comment"),
            p("work_item", "review"),
            p("work_item", "reject"),
        ]),
        WorkRole::Approver => BTreeSet::from([
            p("work_item", "read"),
            p("work_item", "comment"),
            p("work_item", "approve"),
            p("work_item", "reject"),
        ]),
        WorkRole::Admin => WorkRole::ALL
            .iter()
            .filter(|r| **r != WorkRole::Admin)
            .flat_map(|r| default_role_permissions(*r))
            .chain([p("work_item", "override")])
            .collect(),
        WorkRole::Automation => BTreeSet::from([
            p("work_item", "read"),
            p("work_item", "start"),
            p("work_item", "submit_review"),
            p("work_item", "block"),
            p("work_item", "wait"),
            p("work_item", "resume"),
        ]),
    }
}

/// The set of work-domain roles an actor holds for a given operation.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ActorGrants {
    pub roles: BTreeSet<WorkRole>,
    /// Team IDs the actor belongs to (team-queue assignment checks).
    pub team_ids: BTreeSet<String>,
}

impl ActorGrants {
    pub fn new(roles: impl IntoIterator<Item = WorkRole>) -> Self {
        Self {
            roles: roles.into_iter().collect(),
            team_ids: BTreeSet::new(),
        }
    }

    pub fn with_role(mut self, role: WorkRole) -> Self {
        self.roles.insert(role);
        self
    }

    pub fn with_team(mut self, team_id: impl Into<String>) -> Self {
        self.team_ids.insert(team_id.into());
        self
    }

    pub fn permissions(&self) -> BTreeSet<Permission> {
        self.roles
            .iter()
            .flat_map(|role| default_role_permissions(*role))
            .collect()
    }

    pub fn has_permission(&self, permission: &Permission) -> bool {
        self.permissions().iter().any(|p| p.grants(permission))
    }

    pub fn has_any_role(&self, roles: &BTreeSet<WorkRole>) -> bool {
        !self.roles.is_disjoint(roles)
    }
}

/// Guard conditions evaluated before a transition is allowed. Guards read the
/// [`TransitionContext`] snapshot; they never mutate anything.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Guard {
    /// Title non-empty and at least one acceptance criterion.
    AcceptanceCriteriaDefined,
    /// An active assignee (human or agent) is set.
    HasAssignee,
    /// An active, unexpired lease exists for the item.
    HasActiveLease,
    /// The active lease is held by the acting actor.
    LeaseHeldByActor,
    /// Every `Blocks` dependency is `Done`.
    BlockersResolved,
    /// At least one repository/PR link is attached (delivery evidence).
    HasDeliveryEvidence,
    /// At least one review verdict is recorded.
    HasReviewVerdict,
    /// Latest review verdict is `Approved`.
    ReviewApproved,
    /// Acting actor is not the executor (four-eyes). Evaluated by the machine.
    DifferentActorFromExecutor,
    /// Parent item (if any) is not cancelled/rejected.
    ParentNotAbandoned,
    /// Estimate is set (planning commitment).
    HasEstimate,
    /// Item belongs to a project.
    HasProject,
    /// A non-empty reason is supplied.
    ReasonProvided,
}

impl Guard {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::AcceptanceCriteriaDefined => "acceptance_criteria_defined",
            Self::HasAssignee => "has_assignee",
            Self::HasActiveLease => "has_active_lease",
            Self::LeaseHeldByActor => "lease_held_by_actor",
            Self::BlockersResolved => "blockers_resolved",
            Self::HasDeliveryEvidence => "has_delivery_evidence",
            Self::HasReviewVerdict => "has_review_verdict",
            Self::ReviewApproved => "review_approved",
            Self::DifferentActorFromExecutor => "different_actor_from_executor",
            Self::ParentNotAbandoned => "parent_not_abandoned",
            Self::HasEstimate => "has_estimate",
            Self::HasProject => "has_project",
            Self::ReasonProvided => "reason_provided",
        }
    }

    /// Guards that protect approval/terminal integrity. `admin_override` never
    /// bypasses these.
    pub const fn is_hard_guard(self) -> bool {
        matches!(
            self,
            Self::ReviewApproved | Self::DifferentActorFromExecutor | Self::HasReviewVerdict
        )
    }
}

impl std::fmt::Display for Guard {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Immutable snapshot of everything guards need. Built by the caller from the
/// aggregate so the state machine stays pure.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TransitionContext {
    pub title: String,
    pub acceptance_criteria_count: usize,
    pub definition_of_done_count: usize,
    pub has_assignee: bool,
    pub has_active_lease: bool,
    pub lease_holder_id: Option<String>,
    pub unresolved_blockers: Vec<WorkItemId>,
    pub has_delivery_evidence: bool,
    pub has_review_verdict: bool,
    pub review_approved: bool,
    pub executor_actor_id: Option<String>,
    pub parent_abandoned: bool,
    pub has_estimate: bool,
    pub has_project: bool,
    pub reason: Option<String>,
}

impl TransitionContext {
    fn reason_present(&self) -> bool {
        self.reason.as_deref().is_some_and(|r| !r.trim().is_empty())
    }

    /// Evaluates every guard except `DifferentActorFromExecutor`, which needs
    /// the acting actor id and is checked by [`WorkStateMachine::validate`].
    fn evaluate(&self, guard: Guard, actor_id: &str) -> Result<(), CrayonError> {
        let failed = match guard {
            Guard::AcceptanceCriteriaDefined => {
                self.title.trim().is_empty() || self.acceptance_criteria_count == 0
            }
            Guard::HasAssignee => !self.has_assignee,
            Guard::HasActiveLease => !self.has_active_lease,
            Guard::LeaseHeldByActor => self.lease_holder_id.as_deref() != Some(actor_id),
            Guard::BlockersResolved => !self.unresolved_blockers.is_empty(),
            Guard::HasDeliveryEvidence => !self.has_delivery_evidence,
            Guard::HasReviewVerdict => !self.has_review_verdict,
            Guard::ReviewApproved => !self.review_approved,
            Guard::DifferentActorFromExecutor => false,
            Guard::ParentNotAbandoned => self.parent_abandoned,
            Guard::HasEstimate => !self.has_estimate,
            Guard::HasProject => !self.has_project,
            Guard::ReasonProvided => !self.reason_present(),
        };
        if failed {
            let detail = match guard {
                Guard::BlockersResolved => format!(
                    "unresolved blockers: {}",
                    self.unresolved_blockers
                        .iter()
                        .map(ToString::to_string)
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
                _ => format!("guard '{guard}' failed"),
            };
            return Err(CrayonError::validation_field(guard.as_str(), detail));
        }
        Ok(())
    }
}

/// Everything the state machine needs to authorise and validate one transition.
#[derive(Debug, Clone)]
pub struct TransitionRequest {
    pub item_id: WorkItemId,
    pub from: WorkStatus,
    pub to: WorkStatus,
    pub actor: Actor,
    pub grants: ActorGrants,
    pub context: TransitionContext,
    pub expected_version: u64,
    pub correlation: CorrelationContext,
    pub now: DateTime<Utc>,
    /// Typed reason, mandatory when entering a side state.
    pub side_state_reason: Option<SideStateReason>,
    /// Bypass soft guards. Requires the `Admin` role; hard guards still apply.
    pub admin_override: bool,
}

/// Result of a successful transition: the new version, the emitted domain event
/// and the side effects the caller must apply.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TransitionOutcome {
    pub item_id: WorkItemId,
    pub from: WorkStatus,
    pub to: WorkStatus,
    pub new_version: u64,
    pub event: EventEnvelope,
    pub side_effects: Vec<SideEffect>,
    pub overridden_guards: Vec<Guard>,
}

/// Side effects are *descriptions*; the service applies them. Keeping them
/// explicit keeps the state machine deterministic and testable.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SideEffect {
    ClearSideStateReason,
    ReleaseLease,
    RequireLeaseForExecution,
    RecordCompletedAt,
    ClearCompletedAt,
    NotifyAssignee,
    NotifyReviewers,
    NotifyApprovers,
    RequestHumanApproval,
    CancelLinkedExecutions,
}

/// Transition table entry (BLUEPRINT §12.4): source, destination, allowed
/// roles, guards, event emitted, audit requirement, side effects.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TransitionRule {
    pub from: WorkStatus,
    pub to: WorkStatus,
    pub allowed_roles: BTreeSet<WorkRole>,
    pub guards: Vec<Guard>,
    pub event_type: &'static str,
    pub audit_required: bool,
    pub side_effects: Vec<SideEffect>,
}

pub const WORK_EVENT_VERSION: u32 = 1;
pub const WORK_SOURCE_DOMAIN: &str = "work";
pub const WORK_SOURCE_COMPONENT: &str = "work-state-machine";
pub const WORK_AGGREGATE_TYPE: &str = "work_item";

/// Immutable default transition table (BLUEPRINT §12.4 baseline).
pub fn default_transition_table() -> Vec<TransitionRule> {
    use Guard as G;
    use SideEffect as S;
    use WorkRole as R;
    use WorkStatus as W;

    let triage = BTreeSet::from([R::Contributor, R::Planner, R::Admin]);
    let planning = BTreeSet::from([R::Planner, R::Admin]);
    let execution = BTreeSet::from([R::Executor, R::Automation, R::Admin]);
    let review = BTreeSet::from([R::Reviewer, R::Admin]);
    let approval = BTreeSet::from([R::Approver, R::Admin]);
    let pause = BTreeSet::from([R::Executor, R::Planner, R::Automation, R::Admin]);
    let admin_only = BTreeSet::from([R::Admin]);

    let rule = |from: W,
                to: W,
                allowed_roles: BTreeSet<WorkRole>,
                guards: Vec<Guard>,
                event_type: &'static str,
                audit_required: bool,
                side_effects: Vec<SideEffect>| TransitionRule {
        from,
        to,
        allowed_roles,
        guards,
        event_type,
        audit_required,
        side_effects,
    };

    vec![
        // --- Main line ---
        rule(
            W::Inbox,
            W::Backlog,
            triage.clone(),
            vec![],
            "work.task.triaged.v1",
            false,
            vec![],
        ),
        rule(
            W::Backlog,
            W::Planned,
            planning.clone(),
            vec![G::HasProject, G::HasEstimate],
            "work.task.planned.v1",
            false,
            vec![],
        ),
        rule(
            W::Planned,
            W::Ready,
            planning.clone(),
            vec![G::AcceptanceCriteriaDefined, G::BlockersResolved],
            "work.task.ready.v1",
            false,
            vec![],
        ),
        rule(
            W::Ready,
            W::Assigned,
            planning.clone(),
            vec![G::HasAssignee],
            "work.task.assigned.v1",
            true,
            vec![S::NotifyAssignee],
        ),
        rule(
            W::Assigned,
            W::InProgress,
            execution.clone(),
            vec![
                G::HasActiveLease,
                G::LeaseHeldByActor,
                G::HasAssignee,
                G::BlockersResolved,
                G::ParentNotAbandoned,
            ],
            "work.task.started.v1",
            true,
            vec![S::RequireLeaseForExecution],
        ),
        rule(
            W::InProgress,
            W::Review,
            execution.clone(),
            vec![G::HasActiveLease, G::LeaseHeldByActor, G::HasDeliveryEvidence],
            "work.task.submitted_for_review.v1",
            true,
            vec![S::NotifyReviewers],
        ),
        rule(
            W::Review,
            W::ApprovalRequired,
            review.clone(),
            vec![G::HasReviewVerdict, G::ReviewApproved],
            "work.task.approval_requested.v1",
            true,
            vec![S::NotifyApprovers, S::RequestHumanApproval],
        ),
        rule(
            W::ApprovalRequired,
            W::Done,
            approval.clone(),
            vec![
                G::HasReviewVerdict,
                G::ReviewApproved,
                G::DifferentActorFromExecutor,
                G::BlockersResolved,
            ],
            "work.task.completed.v1",
            true,
            vec![S::ReleaseLease, S::RecordCompletedAt, S::NotifyAssignee],
        ),
        // --- Review loop ---
        rule(
            W::Review,
            W::InProgress,
            review,
            vec![G::HasReviewVerdict, G::ReasonProvided],
            "work.task.changes_requested.v1",
            true,
            vec![S::NotifyAssignee],
        ),
        // --- Side states (enter) ---
        rule(
            W::InProgress,
            W::Blocked,
            pause.clone(),
            vec![G::ReasonProvided],
            "work.task.blocked.v1",
            true,
            vec![S::NotifyAssignee],
        ),
        rule(
            W::Assigned,
            W::Blocked,
            pause.clone(),
            vec![G::ReasonProvided],
            "work.task.blocked.v1",
            true,
            vec![],
        ),
        rule(
            W::Ready,
            W::Blocked,
            planning.clone(),
            vec![G::ReasonProvided],
            "work.task.blocked.v1",
            true,
            vec![],
        ),
        rule(
            W::InProgress,
            W::Waiting,
            pause.clone(),
            vec![G::ReasonProvided],
            "work.task.waiting.v1",
            true,
            vec![],
        ),
        rule(
            W::Assigned,
            W::Waiting,
            pause,
            vec![G::ReasonProvided],
            "work.task.waiting.v1",
            true,
            vec![],
        ),
        // --- Side states (resume) ---
        rule(
            W::Blocked,
            W::InProgress,
            execution.clone(),
            vec![G::HasActiveLease, G::LeaseHeldByActor, G::BlockersResolved],
            "work.task.unblocked.v1",
            true,
            vec![S::ClearSideStateReason],
        ),
        rule(
            W::Blocked,
            W::Assigned,
            planning.clone(),
            vec![G::BlockersResolved],
            "work.task.unblocked.v1",
            true,
            vec![S::ClearSideStateReason],
        ),
        rule(
            W::Waiting,
            W::InProgress,
            execution.clone(),
            vec![G::HasActiveLease, G::LeaseHeldByActor],
            "work.task.resumed.v1",
            true,
            vec![S::ClearSideStateReason],
        ),
        rule(
            W::Waiting,
            W::Assigned,
            planning.clone(),
            vec![],
            "work.task.resumed.v1",
            true,
            vec![S::ClearSideStateReason],
        ),
        // --- Cancellation ---
        rule(
            W::Inbox,
            W::Cancelled,
            triage,
            vec![G::ReasonProvided],
            "work.task.cancelled.v1",
            true,
            vec![S::CancelLinkedExecutions],
        ),
        rule(
            W::Backlog,
            W::Cancelled,
            planning.clone(),
            vec![G::ReasonProvided],
            "work.task.cancelled.v1",
            true,
            vec![S::CancelLinkedExecutions],
        ),
        rule(
            W::Planned,
            W::Cancelled,
            planning.clone(),
            vec![G::ReasonProvided],
            "work.task.cancelled.v1",
            true,
            vec![S::CancelLinkedExecutions],
        ),
        rule(
            W::Ready,
            W::Cancelled,
            planning.clone(),
            vec![G::ReasonProvided],
            "work.task.cancelled.v1",
            true,
            vec![S::CancelLinkedExecutions],
        ),
        rule(
            W::Assigned,
            W::Cancelled,
            planning.clone(),
            vec![G::ReasonProvided],
            "work.task.cancelled.v1",
            true,
            vec![S::ReleaseLease, S::CancelLinkedExecutions],
        ),
        rule(
            W::InProgress,
            W::Cancelled,
            planning.clone(),
            vec![G::ReasonProvided],
            "work.task.cancelled.v1",
            true,
            vec![S::ReleaseLease, S::CancelLinkedExecutions],
        ),
        // --- Rejection ---
        rule(
            W::Review,
            W::Rejected,
            approval.clone(),
            vec![G::HasReviewVerdict, G::DifferentActorFromExecutor, G::ReasonProvided],
            "work.task.rejected.v1",
            true,
            vec![S::ReleaseLease, S::NotifyAssignee],
        ),
        rule(
            W::ApprovalRequired,
            W::Rejected,
            approval,
            vec![G::DifferentActorFromExecutor, G::ReasonProvided],
            "work.task.rejected.v1",
            true,
            vec![S::ReleaseLease, S::NotifyAssignee],
        ),
        // --- Deferral ---
        rule(
            W::Backlog,
            W::Deferred,
            planning.clone(),
            vec![G::ReasonProvided],
            "work.task.deferred.v1",
            false,
            vec![],
        ),
        rule(
            W::Planned,
            W::Deferred,
            planning.clone(),
            vec![G::ReasonProvided],
            "work.task.deferred.v1",
            false,
            vec![],
        ),
        rule(
            W::Ready,
            W::Deferred,
            planning.clone(),
            vec![G::ReasonProvided],
            "work.task.deferred.v1",
            false,
            vec![],
        ),
        rule(
            W::Deferred,
            W::Backlog,
            planning.clone(),
            vec![],
            "work.task.undeferred.v1",
            false,
            vec![S::ClearSideStateReason],
        ),
        // --- Reopen (documented exception for terminal states) ---
        rule(
            W::Done,
            W::InProgress,
            planning.clone(),
            vec![G::ReasonProvided],
            "work.task.reopened.v1",
            true,
            vec![S::ClearCompletedAt, S::RequireLeaseForExecution],
        ),
        rule(
            W::Rejected,
            W::InProgress,
            planning.clone(),
            vec![G::ReasonProvided],
            "work.task.reopened.v1",
            true,
            vec![S::ClearSideStateReason, S::RequireLeaseForExecution],
        ),
        rule(
            W::Cancelled,
            W::Backlog,
            admin_only,
            vec![G::ReasonProvided],
            "work.task.reopened.v1",
            true,
            vec![S::ClearSideStateReason],
        ),
    ]
}

/// Pure, deterministic work-item state machine (BLUEPRINT §12.4, §12.9).
///
/// It owns no storage. It validates one requested transition against the
/// table, actor grants, guards and optimistic-concurrency token, then returns
/// the event and side effects for the caller to persist atomically.
#[derive(Debug, Clone)]
pub struct WorkStateMachine {
    rules: BTreeMap<(WorkStatus, WorkStatus), TransitionRule>,
}

impl Default for WorkStateMachine {
    fn default() -> Self {
        Self::new(default_transition_table())
    }
}

impl WorkStateMachine {
    /// Later rules for the same `(from, to)` pair replace earlier ones, so a
    /// tenant-customised table can tighten the default one.
    pub fn new(rules: Vec<TransitionRule>) -> Self {
        Self {
            rules: rules.into_iter().map(|r| ((r.from, r.to), r)).collect(),
        }
    }

    pub fn rule(&self, from: WorkStatus, to: WorkStatus) -> Option<&TransitionRule> {
        self.rules.get(&(from, to))
    }

    pub fn rules(&self) -> impl Iterator<Item = &TransitionRule> {
        self.rules.values()
    }

    pub fn allowed_targets(&self, from: WorkStatus) -> Vec<WorkStatus> {
        let mut targets: Vec<WorkStatus> = self
            .rules
            .values()
            .filter(|r| r.from == from)
            .map(|r| r.to)
            .collect();
        targets.sort();
        targets.dedup();
        targets
    }

    pub fn validate(&self, req: &TransitionRequest) -> Result<TransitionOutcome, CrayonError> {
        let rule = self.rule(req.from, req.to).ok_or_else(|| {
            CrayonError::conflict(format!(
                "transition '{}' -> '{}' is not defined",
                req.from, req.to
            ))
        })?;

        // 1. Actor must be active.
        if !req.actor.is_active {
            return Err(CrayonError::authorization("actor is inactive or offboarded"));
        }

        // 2. Role guard. Non-human actors may only act through `Automation` or
        //    `Admin`; they can never borrow human planning/review/approval roles.
        let effective_roles = effective_roles(&req.actor, &req.grants);
        let is_admin = effective_roles.contains(&WorkRole::Admin);
        if !effective_roles.iter().any(|r| rule.allowed_roles.contains(r)) {
            return Err(CrayonError::authorization(format!(
                "transition '{}' -> '{}' requires one of roles [{}]; actor '{}' ({}) holds [{}]",
                req.from,
                req.to,
                join_roles(&rule.allowed_roles),
                req.actor.actor_id,
                req.actor.actor_type,
                join_roles(&effective_roles)
            )));
        }
        let override_allowed = req.admin_override && is_admin;

        // 3. Side-state reason must be present and match the destination state.
        if req.to.is_side_state() {
            match &req.side_state_reason {
                Some(reason) => reason.validate_for(req.to)?,
                None => {
                    return Err(CrayonError::validation_field(
                        "side_state_reason",
                        format!("entering side state '{}' requires a typed reason", req.to),
                    ));
                }
            }
        } else if req.side_state_reason.is_some() {
            return Err(CrayonError::validation_field(
                "side_state_reason",
                "side_state_reason is only valid when entering a side state",
            ));
        }

        // 4. Guards. Hard guards (review/approval integrity) are never overridable.
        let mut overridden = Vec::new();
        for guard in &rule.guards {
            match req.context.evaluate(*guard, &req.actor.actor_id) {
                Ok(()) => {}
                Err(_) if override_allowed && !guard.is_hard_guard() => overridden.push(*guard),
                Err(err) => return Err(err),
            }
        }

        // 5. Four-eyes: approval/rejection by a human must come from someone
        //    other than the executor. Enforced unconditionally for humans.
        if rule.guards.contains(&Guard::DifferentActorFromExecutor)
            && req.actor.actor_type == ActorType::HumanUser
            && req.context.executor_actor_id.as_deref() == Some(req.actor.actor_id.as_str())
        {
            return Err(CrayonError::authorization(
                "four-eyes violation: approver must differ from executor",
            ));
        }

        // 6. Completing from the approval gate is a human decision. A non-human
        //    actor needs an explicit human approval verdict on record.
        if req.from == WorkStatus::ApprovalRequired
            && req.to == WorkStatus::Done
            && req.actor.actor_type.is_non_human()
            && !req.context.review_approved
        {
            return Err(CrayonError::authorization(
                "human approval is required to complete work from approval_required",
            ));
        }

        Ok(TransitionOutcome {
            item_id: req.item_id.clone(),
            from: req.from,
            to: req.to,
            new_version: req.expected_version + 1,
            event: self.build_event(req, rule)?,
            side_effects: rule.side_effects.clone(),
            overridden_guards: overridden,
        })
    }

    pub fn transition(&self, req: TransitionRequest) -> Result<TransitionOutcome, CrayonError> {
        self.validate(&req)
    }

    fn build_event(
        &self,
        req: &TransitionRequest,
        rule: &TransitionRule,
    ) -> Result<EventEnvelope, CrayonError> {
        let payload = serde_json::json!({
            "work_item_id": req.item_id,
            "from_status": req.from,
            "to_status": req.to,
            "version": req.expected_version + 1,
            "occurred_at": req.now,
            "reason": req.context.reason,
            "side_state_reason": req.side_state_reason,
            "audit_required": rule.audit_required,
        });
        EventEnvelope::new(
            rule.event_type,
            WORK_EVENT_VERSION,
            WORK_SOURCE_DOMAIN,
            WORK_SOURCE_COMPONENT,
            &req.correlation,
            WORK_AGGREGATE_TYPE,
            req.item_id.to_string(),
            payload,
        )
    }

    /// Default risk level of a transition (used for audit / approval routing).
    pub fn risk_level(from: WorkStatus, to: WorkStatus) -> RiskLevel {
        match (from, to) {
            (WorkStatus::ApprovalRequired, WorkStatus::Done) => RiskLevel::High,
            (WorkStatus::Done, _) | (_, WorkStatus::Rejected) => RiskLevel::High,
            (_, WorkStatus::Cancelled) => RiskLevel::Medium,
            _ => RiskLevel::Low,
        }
    }
}

/// Non-human actors are reduced to `Automation` (+ `Admin` if explicitly held)
/// so an agent can never exercise `Planner`/`Reviewer`/`Approver` authority.
fn effective_roles(actor: &Actor, grants: &ActorGrants) -> BTreeSet<WorkRole> {
    let mut roles = grants.roles.clone();
    if actor.actor_type.is_non_human() {
        roles.retain(|r| matches!(r, WorkRole::Automation | WorkRole::Admin));
    }
    roles
}

fn join_roles(roles: &BTreeSet<WorkRole>) -> String {
    roles
        .iter()
        .map(|r| r.as_str())
        .collect::<Vec<_>>()
        .join(", ")
}

/// Builder for [`TransitionRequest`] with sane defaults.
#[derive(Debug, Clone)]
pub struct TransitionRequestBuilder {
    req: TransitionRequest,
}

impl TransitionRequestBuilder {
    pub fn new(
        item_id: WorkItemId,
        from: WorkStatus,
        to: WorkStatus,
        actor: Actor,
        correlation: CorrelationContext,
        now: DateTime<Utc>,
    ) -> Self {
        Self {
            req: TransitionRequest {
                item_id,
                from,
                to,
                actor,
                grants: ActorGrants::default(),
                context: TransitionContext::default(),
                expected_version: 1,
                correlation,
                now,
                side_state_reason: None,
                admin_override: false,
            },
        }
    }

    pub fn grants(mut self, grants: ActorGrants) -> Self {
        self.req.grants = grants;
        self
    }

    pub fn context(mut self, context: TransitionContext) -> Self {
        self.req.context = context;
        self
    }

    pub fn expected_version(mut self, version: u64) -> Self {
        self.req.expected_version = version;
        self
    }

    pub fn reason(mut self, reason: impl Into<String>) -> Self {
        self.req.context.reason = Some(reason.into());
        self
    }

    pub fn side_state_reason(mut self, reason: SideStateReason) -> Self {
        self.req.side_state_reason = Some(reason);
        self
    }

    pub fn admin_override(mut self) -> Self {
        self.req.admin_override = true;
        self
    }

    pub fn build(self) -> TransitionRequest {
        self.req
    }
}
