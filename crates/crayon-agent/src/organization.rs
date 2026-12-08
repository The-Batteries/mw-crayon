//! Layer 2: Agent Organization (§10.1, §10.2, §10.9, §10.11).
//!
//! Defines teams, roles, reporting hierarchy, goals, budgets,
//! assignments, exclusive work leases, and idempotent heartbeat scheduling.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use chrono::{DateTime, Duration, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crayon_core::{Actor, ActorType, CrayonError, CrayonResult, Currency, Money, Permission};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AgentLifecycleStatus {
    PendingApproval,
    Active,
    Paused,
    Retired,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgentRole {
    pub id: String,
    pub name: String,
    pub organization_id: String,
    pub team_id: Option<String>,
    pub capabilities: BTreeSet<Permission>,
    pub can_approve_hires: bool,
    pub can_manage_team: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OrgTeam {
    pub id: String,
    pub organization_id: String,
    pub workspace_id: String,
    pub name: String,
    pub lead_agent_id: Option<String>,
    pub member_agent_ids: BTreeSet<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgentOrgRecord {
    pub agent_id: String,
    pub organization_id: String,
    pub workspace_id: String,
    pub team_id: Option<String>,
    pub role_id: String,
    pub manager_agent_id: Option<String>,
    pub manager_user_id: String,
    pub lifecycle_status: AgentLifecycleStatus,
    pub approved_by_user_id: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeyResult {
    pub id: String,
    pub description: String,
    pub target_value: Decimal,
    pub current_value: Decimal,
    pub unit: String,
    pub achieved: bool,
}

impl KeyResult {
    pub fn record_progress(&mut self, value: Decimal) {
        self.current_value = value;
        self.achieved = self.current_value >= self.target_value;
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GoalStatus {
    Draft,
    Active,
    Completed,
    Paused,
    Cancelled,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgentGoal {
    pub id: String,
    pub organization_id: String,
    pub workspace_id: String,
    pub owner_agent_id: Option<String>,
    pub team_id: Option<String>,
    pub parent_goal_id: Option<String>,
    pub title: String,
    pub description: String,
    pub key_results: Vec<KeyResult>,
    pub status: GoalStatus,
    pub priority: u32,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BudgetPeriod {
    Daily,
    Monthly,
    Custom {
        start: DateTime<Utc>,
        end: DateTime<Utc>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BudgetLimitKind {
    PerRunCost,
    PerRunTokens,
    PerRunOperations,
    PerRunDuration,
    PeriodCost,
    PeriodTokens,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum BudgetCheckOutcome {
    WithinBudget,
    Exhausted {
        limit_kind: BudgetLimitKind,
        reason: String,
    },
}

impl BudgetCheckOutcome {
    pub const fn is_exhausted(&self) -> bool {
        matches!(self, Self::Exhausted { .. })
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunUsage {
    pub run_id: String,
    pub cost: Money,
    pub tokens: u64,
    pub operations: u32,
    pub elapsed_ms: u64,
}

/// Per-run and period budget enforcing predictable stop (§10.2, §10.11, §10.12).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgentBudget {
    pub agent_id: String,
    pub organization_id: String,
    pub per_run_max_cost: Money,
    pub per_run_max_tokens: u64,
    pub per_run_max_operations: u32,
    pub per_run_max_duration_ms: u64,
    pub period: BudgetPeriod,
    pub period_max_cost: Money,
    pub period_spent_cost: Money,
    pub period_max_tokens: u64,
    pub period_spent_tokens: u64,
}

impl AgentBudget {
    pub fn new(
        agent_id: impl Into<String>,
        organization_id: impl Into<String>,
        currency: Currency,
        per_run_max_cost: Decimal,
        per_run_max_tokens: u64,
        per_run_max_operations: u32,
        per_run_max_duration_ms: u64,
        period: BudgetPeriod,
        period_max_cost: Decimal,
        period_max_tokens: u64,
    ) -> CrayonResult<Self> {
        if per_run_max_cost < Decimal::ZERO || period_max_cost < Decimal::ZERO {
            return Err(CrayonError::validation("budget cost limits must be >= 0"));
        }
        Ok(Self {
            agent_id: agent_id.into(),
            organization_id: organization_id.into(),
            per_run_max_cost: Money::new(per_run_max_cost, currency),
            per_run_max_tokens,
            per_run_max_operations,
            per_run_max_duration_ms,
            period,
            period_max_cost: Money::new(period_max_cost, currency),
            period_spent_cost: Money::zero(currency),
            period_max_tokens,
            period_spent_tokens: 0,
        })
    }

    pub fn can_start_run(&self) -> BudgetCheckOutcome {
        if self.period_spent_cost.amount >= self.period_max_cost.amount {
            return BudgetCheckOutcome::Exhausted {
                limit_kind: BudgetLimitKind::PeriodCost,
                reason: format!(
                    "period cost budget exhausted ({} / {})",
                    self.period_spent_cost, self.period_max_cost
                ),
            };
        }
        if self.period_spent_tokens >= self.period_max_tokens {
            return BudgetCheckOutcome::Exhausted {
                limit_kind: BudgetLimitKind::PeriodTokens,
                reason: format!(
                    "period token budget exhausted ({} / {})",
                    self.period_spent_tokens, self.period_max_tokens
                ),
            };
        }
        BudgetCheckOutcome::WithinBudget
    }

    /// Evaluate current run usage + period totals without overspending silently;
    /// returns `BudgetCheckOutcome::Exhausted` when any ceiling is reached or exceeded.
    pub fn check_and_consume(&mut self, usage: &RunUsage) -> CrayonResult<BudgetCheckOutcome> {
        if usage.cost.currency != self.per_run_max_cost.currency
            || usage.cost.currency != self.period_max_cost.currency
        {
            return Err(CrayonError::validation_field(
                "currency",
                "usage currency does not match agent budget currency",
            ));
        }

        if usage.cost.amount > self.per_run_max_cost.amount {
            return Ok(BudgetCheckOutcome::Exhausted {
                limit_kind: BudgetLimitKind::PerRunCost,
                reason: format!(
                    "per-run cost limit exceeded ({} > {})",
                    usage.cost, self.per_run_max_cost
                ),
            });
        }
        if usage.tokens > self.per_run_max_tokens {
            return Ok(BudgetCheckOutcome::Exhausted {
                limit_kind: BudgetLimitKind::PerRunTokens,
                reason: format!(
                    "per-run token limit exceeded ({} > {})",
                    usage.tokens, self.per_run_max_tokens
                ),
            });
        }
        if usage.operations > self.per_run_max_operations {
            return Ok(BudgetCheckOutcome::Exhausted {
                limit_kind: BudgetLimitKind::PerRunOperations,
                reason: format!(
                    "per-run operations limit exceeded ({} > {})",
                    usage.operations, self.per_run_max_operations
                ),
            });
        }
        if usage.elapsed_ms > self.per_run_max_duration_ms {
            return Ok(BudgetCheckOutcome::Exhausted {
                limit_kind: BudgetLimitKind::PerRunDuration,
                reason: format!(
                    "per-run duration limit exceeded ({}ms > {}ms)",
                    usage.elapsed_ms, self.per_run_max_duration_ms
                ),
            });
        }

        let next_period_cost = self.period_spent_cost.checked_add(&usage.cost)?;
        if next_period_cost.amount > self.period_max_cost.amount {
            return Ok(BudgetCheckOutcome::Exhausted {
                limit_kind: BudgetLimitKind::PeriodCost,
                reason: format!(
                    "period cost limit would be exceeded ({} > {})",
                    next_period_cost, self.period_max_cost
                ),
            });
        }

        let next_period_tokens = self.period_spent_tokens.saturating_add(usage.tokens);
        if next_period_tokens > self.period_max_tokens {
            return Ok(BudgetCheckOutcome::Exhausted {
                limit_kind: BudgetLimitKind::PeriodTokens,
                reason: format!(
                    "period token limit would be exceeded ({} > {})",
                    next_period_tokens, self.period_max_tokens
                ),
            });
        }

        self.period_spent_cost = next_period_cost;
        self.period_spent_tokens = next_period_tokens;

        // If hitting the exact ceiling, still signal Exhausted so next turn stops predictably.
        if self.period_spent_cost.amount >= self.period_max_cost.amount {
            return Ok(BudgetCheckOutcome::Exhausted {
                limit_kind: BudgetLimitKind::PeriodCost,
                reason: "period cost limit reached".to_string(),
            });
        }
        if self.period_spent_tokens >= self.period_max_tokens {
            return Ok(BudgetCheckOutcome::Exhausted {
                limit_kind: BudgetLimitKind::PeriodTokens,
                reason: "period token limit reached".to_string(),
            });
        }

        Ok(BudgetCheckOutcome::WithinBudget)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AssignmentStatus {
    Queued,
    Claimed,
    InProgress,
    Blocked,
    Completed,
    Cancelled,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgentAssignment {
    pub id: String,
    pub organization_id: String,
    pub workspace_id: String,
    pub agent_id: String,
    pub goal_id: Option<String>,
    pub work_item_id: String,
    pub priority: u32,
    pub status: AssignmentStatus,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LeaseStatus {
    Active,
    Released,
    Expired,
    Recovered,
}

/// Exclusive bounded claim over a work item with fencing token (§10.2, §10.4).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkLease {
    pub lease_id: String,
    pub assignment_id: String,
    pub work_item_id: String,
    pub holder_agent_id: String,
    pub holder_worker_id: String,
    pub fencing_token: u64,
    pub acquired_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
    pub last_heartbeat_at: DateTime<Utc>,
    pub status: LeaseStatus,
}

impl WorkLease {
    pub fn is_expired_at(&self, now: DateTime<Utc>) -> bool {
        self.status == LeaseStatus::Active && self.expires_at <= now
    }
}

/// Layer 2 Organizational governance registry: teams, roles, hierarchy, goals, budgets, assignments.
#[derive(Debug, Default)]
pub struct AgentOrganization {
    pub roles: BTreeMap<String, AgentRole>,
    pub teams: BTreeMap<String, OrgTeam>,
    pub agents: BTreeMap<String, AgentOrgRecord>,
    pub goals: BTreeMap<String, AgentGoal>,
    pub budgets: BTreeMap<String, AgentBudget>,
    pub assignments: BTreeMap<String, AgentAssignment>,
}

impl AgentOrganization {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register_role(&mut self, role: AgentRole) -> CrayonResult<()> {
        if role.id.trim().is_empty() || role.name.trim().is_empty() {
            return Err(CrayonError::validation("role id and name must not be empty"));
        }
        self.roles.insert(role.id.clone(), role);
        Ok(())
    }

    pub fn create_team(&mut self, team: OrgTeam) -> CrayonResult<()> {
        if team.id.trim().is_empty() || team.name.trim().is_empty() {
            return Err(CrayonError::validation("team id and name must not be empty"));
        }
        self.teams.insert(team.id.clone(), team);
        Ok(())
    }

    /// Register a new agent in PendingApproval state with reporting hierarchy cycle checks.
    pub fn hire_agent(&mut self, mut record: AgentOrgRecord) -> CrayonResult<AgentOrgRecord> {
        if !self.roles.contains_key(&record.role_id) {
            return Err(CrayonError::not_found("agent_role", &record.role_id));
        }
        if let Some(team_id) = &record.team_id
            && !self.teams.contains_key(team_id)
        {
            return Err(CrayonError::not_found("team", team_id));
        }
        if let Some(mgr_id) = &record.manager_agent_id {
            if mgr_id == &record.agent_id {
                return Err(CrayonError::validation_field(
                    "manager_agent_id",
                    "agent cannot report to itself",
                ));
            }
            if !self.agents.contains_key(mgr_id) {
                return Err(CrayonError::not_found("manager_agent", mgr_id));
            }
            // Check that adding this edge doesn't create a reporting cycle.
            let mut cursor = Some(mgr_id.clone());
            let mut visited = BTreeSet::new();
            while let Some(curr) = cursor {
                if curr == record.agent_id || !visited.insert(curr.clone()) {
                    return Err(CrayonError::conflict(
                        "reporting hierarchy cycle detected",
                    ));
                }
                cursor = self
                    .agents
                    .get(&curr)
                    .and_then(|a| a.manager_agent_id.clone());
            }
        }
        record.lifecycle_status = AgentLifecycleStatus::PendingApproval;
        record.approved_by_user_id = None;
        if let Some(team_id) = &record.team_id
            && let Some(team) = self.teams.get_mut(team_id)
        {
            team.member_agent_ids.insert(record.agent_id.clone());
        }
        self.agents.insert(record.agent_id.clone(), record.clone());
        Ok(record)
    }

    /// Manager approval for hiring/activating an agent (§10.11).
    pub fn approve_and_activate_agent(
        &mut self,
        approver: &Actor,
        agent_id: &str,
    ) -> CrayonResult<&AgentOrgRecord> {
        if approver.actor_type != ActorType::HumanUser || !approver.is_active {
            return Err(CrayonError::authorization(
                "only an active human manager may approve agent activation",
            ));
        }
        let rec = self
            .agents
            .get_mut(agent_id)
            .ok_or_else(|| CrayonError::not_found("agent", agent_id))?;
        if rec.lifecycle_status == AgentLifecycleStatus::Retired {
            return Err(CrayonError::conflict("cannot activate a retired agent"));
        }
        rec.lifecycle_status = AgentLifecycleStatus::Active;
        rec.approved_by_user_id = Some(approver.actor_id.clone());
        rec.updated_at = Utc::now();
        Ok(rec)
    }

    pub fn retire_agent(&mut self, approver: &Actor, agent_id: &str) -> CrayonResult<()> {
        if approver.actor_type == ActorType::AiAgent || !approver.is_active {
            return Err(CrayonError::authorization(
                "ai_agent actors cannot retire agents",
            ));
        }
        let rec = self
            .agents
            .get_mut(agent_id)
            .ok_or_else(|| CrayonError::not_found("agent", agent_id))?;
        rec.lifecycle_status = AgentLifecycleStatus::Retired;
        rec.updated_at = Utc::now();
        Ok(())
    }

    pub fn reporting_chain(&self, agent_id: &str) -> CrayonResult<Vec<String>> {
        let mut chain = Vec::new();
        let mut seen = BTreeSet::new();
        let mut curr = Some(agent_id.to_string());
        while let Some(id) = curr {
            if !seen.insert(id.clone()) {
                return Err(CrayonError::DataIntegrity {
                    message: "reporting hierarchy cycle detected".to_string(),
                });
            }
            let rec = self
                .agents
                .get(&id)
                .ok_or_else(|| CrayonError::not_found("agent", &id))?;
            chain.push(id);
            curr = rec.manager_agent_id.clone();
        }
        Ok(chain)
    }

    pub fn create_goal(&mut self, goal: AgentGoal) -> CrayonResult<()> {
        if goal.title.trim().is_empty() {
            return Err(CrayonError::validation_field("title", "goal title required"));
        }
        self.goals.insert(goal.id.clone(), goal);
        Ok(())
    }

    pub fn set_budget(&mut self, budget: AgentBudget) {
        self.budgets.insert(budget.agent_id.clone(), budget);
    }

    pub fn enqueue_assignment(&mut self, assignment: AgentAssignment) -> CrayonResult<()> {
        if !self.agents.contains_key(&assignment.agent_id) {
            return Err(CrayonError::not_found("agent", &assignment.agent_id));
        }
        self.assignments.insert(assignment.id.clone(), assignment);
        Ok(())
    }

    /// Return queued assignments for an agent ordered by priority (lower numeric value = higher priority, or higher? let's sort highest priority value first).
    pub fn queued_assignments_for_agent(&self, agent_id: &str) -> Vec<&AgentAssignment> {
        let mut items: Vec<&AgentAssignment> = self
            .assignments
            .values()
            .filter(|a| a.agent_id == agent_id && a.status == AssignmentStatus::Queued)
            .collect();
        items.sort_by(|a, b| {
            b.priority
                .cmp(&a.priority)
                .then_with(|| a.created_at.cmp(&b.created_at))
        });
        items
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HeartbeatTrigger {
    Scheduled,
    Assignment,
    ReviewRequest,
    ApprovalCallback,
    ManualInvoke,
    WorkflowEvent,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HeartbeatEvent {
    pub idempotency_key: String,
    pub agent_id: String,
    pub worker_id: String,
    pub lease_id: Option<String>,
    pub trigger: HeartbeatTrigger,
    pub occurred_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "action", rename_all = "snake_case")]
pub enum HeartbeatAction {
    ClaimedAndRun {
        assignment_id: String,
        work_item_id: String,
        lease_id: String,
        fencing_token: u64,
    },
    RenewedLease {
        lease_id: String,
        fencing_token: u64,
        new_expires_at: DateTime<Utc>,
    },
    Dormant {
        reason: String,
    },
    BlockedBudget {
        reason: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HeartbeatResult {
    pub heartbeat_id: String,
    pub idempotency_key: String,
    pub duplicate: bool,
    pub action: HeartbeatAction,
    pub processed_at: DateTime<Utc>,
}

/// Manages exclusive `WorkLease` claims, stale lease recovery, and idempotent heartbeat wake-ups (§10.9).
#[derive(Debug)]
pub struct HeartbeatScheduler {
    pub lease_ttl: Duration,
    leases: BTreeMap<String, WorkLease>,
    active_work_leases: HashMap<String, String>,
    fencing_counters: HashMap<String, u64>,
    processed_heartbeats: HashMap<String, HeartbeatResult>,
}

impl HeartbeatScheduler {
    pub fn new(lease_ttl: Duration) -> Self {
        Self {
            lease_ttl,
            leases: BTreeMap::new(),
            active_work_leases: HashMap::new(),
            fencing_counters: HashMap::new(),
            processed_heartbeats: HashMap::new(),
        }
    }

    pub fn get_lease(&self, lease_id: &str) -> Option<&WorkLease> {
        self.leases.get(lease_id)
    }

    /// Exclusively claim a work item; rejects concurrent claim while an active non-expired lease exists.
    pub fn claim_work(
        &mut self,
        assignment_id: &str,
        work_item_id: &str,
        agent_id: &str,
        worker_id: &str,
        now: DateTime<Utc>,
    ) -> CrayonResult<WorkLease> {
        // Recover stale lease for this work item automatically if expired.
        if let Some(existing_id) = self.active_work_leases.get(work_item_id).cloned()
            && let Some(existing) = self.leases.get_mut(&existing_id)
        {
            if existing.status == LeaseStatus::Active && existing.expires_at > now {
                return Err(CrayonError::conflict(format!(
                    "work item '{}' is already exclusively leased by worker '{}' (lease '{}')",
                    work_item_id, existing.holder_worker_id, existing.lease_id
                )));
            }
            if existing.status == LeaseStatus::Active && existing.expires_at <= now {
                existing.status = LeaseStatus::Recovered;
                self.active_work_leases.remove(work_item_id);
            }
        }

        let next_token = {
            let entry = self
                .fencing_counters
                .entry(work_item_id.to_string())
                .or_insert(0);
            *entry += 1;
            *entry
        };

        let lease = WorkLease {
            lease_id: format!("lease_{}", Uuid::new_v4().simple()),
            assignment_id: assignment_id.to_string(),
            work_item_id: work_item_id.to_string(),
            holder_agent_id: agent_id.to_string(),
            holder_worker_id: worker_id.to_string(),
            fencing_token: next_token,
            acquired_at: now,
            expires_at: now + self.lease_ttl,
            last_heartbeat_at: now,
            status: LeaseStatus::Active,
        };
        self.active_work_leases
            .insert(work_item_id.to_string(), lease.lease_id.clone());
        self.leases.insert(lease.lease_id.clone(), lease.clone());
        Ok(lease)
    }

    pub fn renew_lease(
        &mut self,
        lease_id: &str,
        worker_id: &str,
        now: DateTime<Utc>,
    ) -> CrayonResult<WorkLease> {
        let lease = self
            .leases
            .get_mut(lease_id)
            .ok_or_else(|| CrayonError::not_found("work_lease", lease_id))?;
        if lease.status != LeaseStatus::Active {
            return Err(CrayonError::conflict(format!(
                "lease '{}' is not active (status={:?})",
                lease_id, lease.status
            )));
        }
        if lease.expires_at <= now {
            lease.status = LeaseStatus::Expired;
            self.active_work_leases.remove(&lease.work_item_id);
            return Err(CrayonError::conflict(format!(
                "lease '{}' expired at {}",
                lease_id, lease.expires_at
            )));
        }
        if lease.holder_worker_id != worker_id {
            return Err(CrayonError::authorization(
                "only lease holder worker may renew lease",
            ));
        }
        lease.last_heartbeat_at = now;
        lease.expires_at = now + self.lease_ttl;
        Ok(lease.clone())
    }

    pub fn release_lease(&mut self, lease_id: &str, worker_id: &str) -> CrayonResult<()> {
        let lease = self
            .leases
            .get_mut(lease_id)
            .ok_or_else(|| CrayonError::not_found("work_lease", lease_id))?;
        if lease.holder_worker_id != worker_id {
            return Err(CrayonError::authorization(
                "only lease holder worker may release lease",
            ));
        }
        if lease.status == LeaseStatus::Active {
            lease.status = LeaseStatus::Released;
            self.active_work_leases.remove(&lease.work_item_id);
        }
        Ok(())
    }

    /// Scan and recover all expired leases, returning recovered lease records & resetting queued assignments.
    pub fn recover_stale_leases(
        &mut self,
        org: &mut AgentOrganization,
        now: DateTime<Utc>,
    ) -> Vec<WorkLease> {
        let mut recovered = Vec::new();
        for lease in self.leases.values_mut() {
            if lease.status == LeaseStatus::Active && lease.expires_at <= now {
                lease.status = LeaseStatus::Recovered;
                self.active_work_leases.remove(&lease.work_item_id);
                if let Some(assign) = org.assignments.get_mut(&lease.assignment_id)
                    && matches!(
                        assign.status,
                        AssignmentStatus::Claimed | AssignmentStatus::InProgress
                    )
                {
                    assign.status = AssignmentStatus::Queued;
                }
                recovered.push(lease.clone());
            }
        }
        recovered
    }

    /// Process a wake-up/liveness heartbeat idempotently (§10.9, §10.12).
    pub fn process_heartbeat(
        &mut self,
        org: &mut AgentOrganization,
        event: HeartbeatEvent,
    ) -> CrayonResult<HeartbeatResult> {
        if event.idempotency_key.trim().is_empty() {
            return Err(CrayonError::validation_field(
                "idempotency_key",
                "heartbeat idempotency_key must not be empty",
            ));
        }

        // Idempotent replay check: return original outcome marked `duplicate: true`.
        if let Some(prior) = self.processed_heartbeats.get(&event.idempotency_key) {
            let mut replay = prior.clone();
            replay.duplicate = true;
            return Ok(replay);
        }

        let agent = org
            .agents
            .get(&event.agent_id)
            .ok_or_else(|| CrayonError::not_found("agent", &event.agent_id))?
            .clone();

        if agent.lifecycle_status != AgentLifecycleStatus::Active {
            let result = HeartbeatResult {
                heartbeat_id: format!("hb_{}", Uuid::new_v4().simple()),
                idempotency_key: event.idempotency_key.clone(),
                duplicate: false,
                action: HeartbeatAction::Dormant {
                    reason: format!("agent lifecycle status is {:?}", agent.lifecycle_status),
                },
                processed_at: event.occurred_at,
            };
            self.processed_heartbeats
                .insert(event.idempotency_key, result.clone());
            return Ok(result);
        }

        // Verify budget before claiming or continuing work.
        if let Some(budget) = org.budgets.get(&event.agent_id)
            && let BudgetCheckOutcome::Exhausted { reason, .. } = budget.can_start_run()
        {
            let result = HeartbeatResult {
                heartbeat_id: format!("hb_{}", Uuid::new_v4().simple()),
                idempotency_key: event.idempotency_key.clone(),
                duplicate: false,
                action: HeartbeatAction::BlockedBudget { reason },
                processed_at: event.occurred_at,
            };
            self.processed_heartbeats
                .insert(event.idempotency_key, result.clone());
            return Ok(result);
        }

        // If heartbeat carries an active lease_id, renew it.
        if let Some(lease_id) = &event.lease_id {
            let renewed = self.renew_lease(lease_id, &event.worker_id, event.occurred_at)?;
            let result = HeartbeatResult {
                heartbeat_id: format!("hb_{}", Uuid::new_v4().simple()),
                idempotency_key: event.idempotency_key.clone(),
                duplicate: false,
                action: HeartbeatAction::RenewedLease {
                    lease_id: renewed.lease_id,
                    fencing_token: renewed.fencing_token,
                    new_expires_at: renewed.expires_at,
                },
                processed_at: event.occurred_at,
            };
            self.processed_heartbeats
                .insert(event.idempotency_key, result.clone());
            return Ok(result);
        }

        // Otherwise try to claim the highest-priority queued assignment for this agent.
        let candidates: Vec<(String, String)> = org
            .queued_assignments_for_agent(&event.agent_id)
            .into_iter()
            .map(|a| (a.id.clone(), a.work_item_id.clone()))
            .collect();

        for (assign_id, work_item_id) in candidates {
            if let Ok(lease) = self.claim_work(
                &assign_id,
                &work_item_id,
                &event.agent_id,
                &event.worker_id,
                event.occurred_at,
            ) {
                if let Some(assign) = org.assignments.get_mut(&assign_id) {
                    assign.status = AssignmentStatus::Claimed;
                }
                let result = HeartbeatResult {
                    heartbeat_id: format!("hb_{}", Uuid::new_v4().simple()),
                    idempotency_key: event.idempotency_key.clone(),
                    duplicate: false,
                    action: HeartbeatAction::ClaimedAndRun {
                        assignment_id: assign_id,
                        work_item_id,
                        lease_id: lease.lease_id,
                        fencing_token: lease.fencing_token,
                    },
                    processed_at: event.occurred_at,
                };
                self.processed_heartbeats
                    .insert(event.idempotency_key, result.clone());
                return Ok(result);
            }
        }

        // No available work -> return to dormant state (§10.9).
        let result = HeartbeatResult {
            heartbeat_id: format!("hb_{}", Uuid::new_v4().simple()),
            idempotency_key: event.idempotency_key.clone(),
            duplicate: false,
            action: HeartbeatAction::Dormant {
                reason: "no assignable work available".to_string(),
            },
            processed_at: event.occurred_at,
        };
        self.processed_heartbeats
            .insert(event.idempotency_key, result.clone());
        Ok(result)
    }
}
