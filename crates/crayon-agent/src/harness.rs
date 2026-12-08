//! Layer 1: Agent Harness (§10.1, §10.3–10.8, §45.4).
//!
//! Executes agent sessions, turns, messages, tool calls, context assembly,
//! permission checks, workspace sandboxing, compaction, and checkpoints.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Component, Path, PathBuf};

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crayon_core::{
    Actor, ActorType, AuditEvent, AuditOutcome, CorrelationContext, CrayonError, CrayonResult,
    Environment, EventEnvelope, Permission,
};

use crate::hash::{constant_time_eq, sha256_hex};

/// Built-in and extensible agent profile modes (§10.5).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AgentMode {
    Planner,
    Researcher,
    Builder,
    Reviewer,
    Tester,
    DocsWriter,
    OpsAssistant,
    SecurityReviewer,
    Coordinator,
    Custom(String),
}

/// Stable agent definition and capability ceiling (§10.2).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgentDefinition {
    pub id: String,
    pub name: String,
    pub organization_id: String,
    pub workspace_id: String,
    pub default_mode: AgentMode,
    /// Explicit capability ceiling set by an authorized human/admin.
    pub allowed_capabilities: BTreeSet<Permission>,
    pub active_profile_version: u32,
    pub created_by_user_id: String,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
}

/// Versioned immutable profile configuration for an agent (§10.2, §10.5).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgentProfileVersion {
    pub agent_id: String,
    pub version: u32,
    pub mode: AgentMode,
    pub system_instructions: String,
    pub model_provider: String,
    pub model_id: String,
    pub allowed_tool_ids: BTreeSet<String>,
    pub permission_policy: PermissionPolicy,
    pub default_timeout_ms: u64,
    pub max_turns: u32,
    pub created_at: DateTime<Utc>,
}

/// Durable interaction session states (§10.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SessionState {
    Created,
    Active,
    WaitingTool,
    WaitingApproval,
    Compacting,
    Completed,
    Failed,
    Cancelled,
    Expired,
    Interrupted,
    Archived,
}

impl SessionState {
    pub const fn is_terminal(self) -> bool {
        matches!(
            self,
            Self::Completed | Self::Failed | Self::Cancelled | Self::Expired | Self::Archived
        )
    }

    pub fn can_transition_to(self, next: Self) -> bool {
        if self == next {
            return false;
        }
        match self {
            Self::Created => matches!(next, Self::Active | Self::Cancelled | Self::Expired),
            Self::Active => matches!(
                next,
                Self::WaitingTool
                    | Self::WaitingApproval
                    | Self::Compacting
                    | Self::Completed
                    | Self::Failed
                    | Self::Cancelled
                    | Self::Expired
                    | Self::Interrupted
            ),
            Self::WaitingTool => matches!(
                next,
                Self::Active
                    | Self::Failed
                    | Self::Cancelled
                    | Self::Expired
                    | Self::Interrupted
            ),
            Self::WaitingApproval => matches!(
                next,
                Self::Active
                    | Self::Failed
                    | Self::Cancelled
                    | Self::Expired
                    | Self::Interrupted
            ),
            Self::Compacting => {
                matches!(next, Self::Active | Self::Failed | Self::Cancelled | Self::Interrupted)
            }
            Self::Interrupted => matches!(next, Self::Active | Self::Cancelled | Self::Archived),
            Self::Completed | Self::Failed | Self::Cancelled | Self::Expired => {
                matches!(next, Self::Archived)
            }
            Self::Archived => false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionTransition {
    pub from: SessionState,
    pub to: SessionState,
    pub actor_id: String,
    pub actor_type: ActorType,
    pub reason: String,
    pub timestamp: DateTime<Utc>,
    pub event_id: String,
}

/// Durable interaction session (§10.2, §10.3).
/// Kept strictly separate from `AgentRun` worker execution state.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgentSession {
    pub id: String,
    pub agent_id: String,
    pub profile_version: u32,
    pub organization_id: String,
    pub workspace_id: String,
    pub state: SessionState,
    pub current_turn: u32,
    pub transitions: Vec<SessionTransition>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl AgentSession {
    pub fn new(
        agent_id: impl Into<String>,
        profile_version: u32,
        organization_id: impl Into<String>,
        workspace_id: impl Into<String>,
    ) -> Self {
        let now = Utc::now();
        Self {
            id: format!("sess_{}", Uuid::new_v4().simple()),
            agent_id: agent_id.into(),
            profile_version,
            organization_id: organization_id.into(),
            workspace_id: workspace_id.into(),
            state: SessionState::Created,
            current_turn: 0,
            transitions: Vec::new(),
            created_at: now,
            updated_at: now,
        }
    }

    pub fn transition(
        &mut self,
        to: SessionState,
        actor: &Actor,
        reason: impl Into<String>,
        correlation: &CorrelationContext,
    ) -> CrayonResult<EventEnvelope<SessionTransition>> {
        let reason = reason.into();
        if reason.trim().is_empty() {
            return Err(CrayonError::validation_field(
                "reason",
                "session transition reason must not be empty",
            ));
        }
        if !self.state.can_transition_to(to) {
            return Err(CrayonError::conflict(format!(
                "invalid session transition from {:?} to {:?}",
                self.state, to
            )));
        }
        let from = self.state;
        let now = Utc::now();
        let placeholder_transition = SessionTransition {
            from,
            to,
            actor_id: actor.actor_id.clone(),
            actor_type: actor.actor_type,
            reason: reason.clone(),
            timestamp: now,
            event_id: String::new(),
        };
        let mut corr = correlation.clone();
        corr.actor_id = Some(actor.actor_id.clone());
        corr.actor_type = Some(actor.actor_type);
        let mut envelope = EventEnvelope::new(
            "agent.session.transitioned.v1",
            1,
            "agent",
            "agent-harness",
            &corr,
            "agent_session",
            &self.id,
            placeholder_transition,
        )?;
        let record = SessionTransition {
            from,
            to,
            actor_id: actor.actor_id.clone(),
            actor_type: actor.actor_type,
            reason,
            timestamp: now,
            event_id: envelope.event_id.clone(),
        };
        envelope.payload = record.clone();
        self.state = to;
        self.updated_at = now;
        self.transitions.push(record);
        Ok(envelope)
    }
}

/// Agent run execution lifecycle states (§10.4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RunState {
    Queued,
    Claimed,
    Starting,
    Running,
    WaitingInput,
    WaitingApproval,
    RetryWait,
    Succeeded,
    Failed,
    Cancelled,
    TimedOut,
}

impl RunState {
    pub const fn is_terminal(self) -> bool {
        matches!(
            self,
            Self::Succeeded | Self::Failed | Self::Cancelled | Self::TimedOut
        )
    }

    pub fn can_transition_to(self, next: Self) -> bool {
        if self == next {
            return false;
        }
        match self {
            Self::Queued => matches!(next, Self::Claimed | Self::Cancelled),
            Self::Claimed => matches!(next, Self::Starting | Self::Queued | Self::RetryWait | Self::Cancelled),
            Self::Starting => matches!(
                next,
                Self::Running | Self::RetryWait | Self::Failed | Self::Cancelled | Self::TimedOut
            ),
            Self::Running => matches!(
                next,
                Self::WaitingInput
                    | Self::WaitingApproval
                    | Self::RetryWait
                    | Self::Succeeded
                    | Self::Failed
                    | Self::Cancelled
                    | Self::TimedOut
            ),
            Self::WaitingInput => {
                matches!(next, Self::Running | Self::Cancelled | Self::TimedOut | Self::Failed)
            }
            Self::WaitingApproval => {
                matches!(next, Self::Running | Self::Cancelled | Self::TimedOut | Self::Failed)
            }
            Self::RetryWait => {
                matches!(next, Self::Claimed | Self::Queued | Self::Cancelled | Self::Failed)
            }
            Self::Succeeded | Self::Failed | Self::Cancelled | Self::TimedOut => false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunTransition {
    pub from: RunState,
    pub to: RunState,
    pub actor_id: String,
    pub actor_type: ActorType,
    pub reason: String,
    pub timestamp: DateTime<Utc>,
    pub event_id: String,
}

/// Scheduled/assigned agent invocation (§10.2, §10.4).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgentRun {
    pub id: String,
    pub session_id: String,
    pub agent_id: String,
    pub profile_version: u32,
    pub organization_id: String,
    pub workspace_id: String,
    pub assignment_id: Option<String>,
    pub lease_id: Option<String>,
    pub worker_id: Option<String>,
    pub fencing_token: Option<u64>,
    pub state: RunState,
    pub attempt: u32,
    pub transitions: Vec<RunTransition>,
    pub recoverable_checkpoint_id: Option<String>,
    pub created_at: DateTime<Utc>,
    pub started_at: Option<DateTime<Utc>>,
    pub finished_at: Option<DateTime<Utc>>,
}

impl AgentRun {
    pub fn new(session: &AgentSession, assignment_id: Option<String>) -> Self {
        Self {
            id: format!("run_{}", Uuid::new_v4().simple()),
            session_id: session.id.clone(),
            agent_id: session.agent_id.clone(),
            profile_version: session.profile_version,
            organization_id: session.organization_id.clone(),
            workspace_id: session.workspace_id.clone(),
            assignment_id,
            lease_id: None,
            worker_id: None,
            fencing_token: None,
            state: RunState::Queued,
            attempt: 0,
            transitions: Vec::new(),
            recoverable_checkpoint_id: None,
            created_at: Utc::now(),
            started_at: None,
            finished_at: None,
        }
    }

    pub fn transition(
        &mut self,
        to: RunState,
        actor: &Actor,
        reason: impl Into<String>,
        correlation: &CorrelationContext,
    ) -> CrayonResult<EventEnvelope<RunTransition>> {
        let reason = reason.into();
        if reason.trim().is_empty() {
            return Err(CrayonError::validation_field(
                "reason",
                "run transition reason must not be empty",
            ));
        }
        if !self.state.can_transition_to(to) {
            return Err(CrayonError::conflict(format!(
                "invalid run transition from {:?} to {:?}",
                self.state, to
            )));
        }
        let from = self.state;
        let now = Utc::now();
        let mut corr = correlation.clone();
        corr.actor_id = Some(actor.actor_id.clone());
        corr.actor_type = Some(actor.actor_type);
        corr.agent_run_id = Some(self.id.clone());

        let placeholder = RunTransition {
            from,
            to,
            actor_id: actor.actor_id.clone(),
            actor_type: actor.actor_type,
            reason: reason.clone(),
            timestamp: now,
            event_id: String::new(),
        };
        let mut envelope = EventEnvelope::new(
            "agent.run.transitioned.v1",
            1,
            "agent",
            "agent-harness",
            &corr,
            "agent_run",
            &self.id,
            placeholder,
        )?;
        let record = RunTransition {
            from,
            to,
            actor_id: actor.actor_id.clone(),
            actor_type: actor.actor_type,
            reason,
            timestamp: now,
            event_id: envelope.event_id.clone(),
        };
        envelope.payload = record.clone();
        self.state = to;
        if matches!(to, RunState::Running) && self.started_at.is_none() {
            self.started_at = Some(now);
            self.attempt += 1;
        }
        if to.is_terminal() {
            self.finished_at = Some(now);
        }
        self.transitions.push(record);
        Ok(envelope)
    }

    pub fn bind_lease(&mut self, lease_id: String, worker_id: String, fencing_token: u64) {
        self.lease_id = Some(lease_id);
        self.worker_id = Some(worker_id);
        self.fencing_token = Some(fencing_token);
    }

    /// Recoverable worker loss (§10.4): clears active worker/lease binding and moves run to RetryWait.
    pub fn recover_from_worker_loss(
        &mut self,
        actor: &Actor,
        reason: impl Into<String>,
        correlation: &CorrelationContext,
    ) -> CrayonResult<EventEnvelope<RunTransition>> {
        if !matches!(
            self.state,
            RunState::Claimed | RunState::Starting | RunState::Running
        ) {
            return Err(CrayonError::conflict(format!(
                "cannot recover worker loss from state {:?}",
                self.state
            )));
        }
        self.lease_id = None;
        self.worker_id = None;
        self.transition(RunState::RetryWait, actor, reason, correlation)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AgentMessageRole {
    System,
    User,
    Assistant,
    Tool,
}

/// Untrusted-data provenance label for prompt-injection defense.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "trust", rename_all = "snake_case")]
pub enum DataTrustLabel {
    TrustedSystem,
    TrustedUser,
    UntrustedExternalData {
        source: String,
        content_hash: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ContentPart {
    Text {
        text: String,
    },
    ToolUse {
        call_id: String,
        tool_id: String,
        input: serde_json::Value,
    },
    ToolResult {
        call_id: String,
        tool_id: String,
        output: String,
        is_error: bool,
    },
    ArtifactRef {
        artifact_id: String,
        uri: String,
        sha256: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgentMessage {
    pub id: String,
    pub turn_id: String,
    pub role: AgentMessageRole,
    pub parts: Vec<ContentPart>,
    pub trust_label: DataTrustLabel,
    pub token_estimate: u64,
    pub pinned_for_compaction: bool,
    pub created_at: DateTime<Utc>,
}

impl AgentMessage {
    pub fn new(
        turn_id: impl Into<String>,
        role: AgentMessageRole,
        parts: Vec<ContentPart>,
        trust_label: DataTrustLabel,
        token_estimate: u64,
    ) -> CrayonResult<Self> {
        // Security invariant: Tool or external messages can NEVER carry TrustedSystem provenance.
        if matches!(role, AgentMessageRole::Tool)
            && !matches!(trust_label, DataTrustLabel::UntrustedExternalData { .. })
        {
            return Err(CrayonError::validation_field(
                "trust_label",
                "tool messages must carry UntrustedExternalData provenance",
            ));
        }
        Ok(Self {
            id: format!("msg_{}", Uuid::new_v4().simple()),
            turn_id: turn_id.into(),
            role,
            parts,
            trust_label,
            token_estimate,
            pinned_for_compaction: false,
            created_at: Utc::now(),
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgentTurn {
    pub id: String,
    pub session_id: String,
    pub run_id: String,
    pub turn_number: u32,
    pub messages: Vec<AgentMessage>,
    pub tool_executions: Vec<ToolExecution>,
    pub tokens_used: u64,
    pub started_at: DateTime<Utc>,
    pub completed_at: Option<DateTime<Utc>>,
}

impl AgentTurn {
    pub fn new(session_id: impl Into<String>, run_id: impl Into<String>, turn_number: u32) -> Self {
        Self {
            id: format!("turn_{}", Uuid::new_v4().simple()),
            session_id: session_id.into(),
            run_id: run_id.into(),
            turn_number,
            messages: Vec::new(),
            tool_executions: Vec::new(),
            tokens_used: 0,
            started_at: Utc::now(),
            completed_at: None,
        }
    }
}

/// Execution location class (§10.6, §45.4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExecutionClass {
    InProcessSafe,
    Worker,
    Container,
    HostAgent,
    Remote,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CancellationBehavior {
    Cooperative,
    KillProcess,
    NonCancellable,
}

/// Canonical tool definition contract (§10.6, §45.4).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToolDefinition {
    pub tool_id: String,
    pub version: String,
    pub description: String,
    pub input_schema_ref: String,
    pub output_schema_ref: String,
    pub execution_class: ExecutionClass,
    pub required_permissions: BTreeSet<Permission>,
    pub resource_scope: String,
    pub timeout_ms: u64,
    pub max_output_bytes: usize,
    pub side_effect: bool,
    pub idempotent: bool,
    /// High-risk tools are disabled by default for new agents (§10.6).
    pub high_risk: bool,
    pub cancellation: CancellationBehavior,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToolCall {
    pub call_id: String,
    pub tool_id: String,
    pub tool_version: String,
    pub run_id: String,
    pub actor_id: String,
    pub input: serde_json::Value,
    pub input_hash: String,
    pub resource_target: String,
    pub requested_at: DateTime<Utc>,
}

impl ToolCall {
    pub fn new(
        tool_id: impl Into<String>,
        tool_version: impl Into<String>,
        run_id: impl Into<String>,
        actor_id: impl Into<String>,
        input: serde_json::Value,
        resource_target: impl Into<String>,
    ) -> CrayonResult<Self> {
        let serialized = serde_json::to_vec(&input)
            .map_err(|e| CrayonError::validation(format!("invalid tool input json: {e}")))?;
        let input_hash = sha256_hex(&serialized);
        Ok(Self {
            call_id: format!("tcall_{}", Uuid::new_v4().simple()),
            tool_id: tool_id.into(),
            tool_version: tool_version.into(),
            run_id: run_id.into(),
            actor_id: actor_id.into(),
            input,
            input_hash,
            resource_target: resource_target.into(),
            requested_at: Utc::now(),
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ToolExecutionStatus {
    Pending,
    Denied,
    WaitingApproval,
    Running,
    Succeeded,
    Failed,
    TimedOut,
    Cancelled,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToolExecution {
    pub call_id: String,
    pub tool_id: String,
    pub tool_version: String,
    pub input_hash: String,
    pub status: ToolExecutionStatus,
    pub permission_decision: PermissionDecision,
    pub output_ref: Option<String>,
    pub output_bytes: usize,
    pub truncated: bool,
    pub duration_ms: u64,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub struct ToolRegistry {
    tools: BTreeMap<String, ToolDefinition>,
}

impl ToolRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register(&mut self, def: ToolDefinition) -> CrayonResult<()> {
        if def.tool_id.trim().is_empty() || def.version.trim().is_empty() {
            return Err(CrayonError::validation_field(
                "tool_id",
                "tool_id and version must not be empty",
            ));
        }
        if def.timeout_ms == 0 || def.max_output_bytes == 0 {
            return Err(CrayonError::validation_field(
                "timeout_ms",
                "tool timeout_ms and max_output_bytes must be > 0",
            ));
        }
        self.tools.insert(def.tool_id.clone(), def);
        Ok(())
    }

    pub fn get(&self, tool_id: &str) -> CrayonResult<&ToolDefinition> {
        self.tools
            .get(tool_id)
            .ok_or_else(|| CrayonError::not_found("tool", tool_id))
    }

    pub fn list(&self) -> Vec<&ToolDefinition> {
        self.tools.values().collect()
    }

    /// Enforce tool output byte limit (§10.6, §45.4).
    pub fn enforce_output_limit(def: &ToolDefinition, raw_output: &str) -> (String, usize, bool) {
        let len = raw_output.len();
        if len <= def.max_output_bytes {
            return (raw_output.to_string(), len, false);
        }
        let mut end = def.max_output_bytes;
        while end > 0 && !raw_output.is_char_boundary(end) {
            end -= 1;
        }
        (raw_output[..end].to_string(), len, true)
    }
}

/// Permission outcome with explicit precedence: Deny > Ask > Allow (§10.7).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PermissionOutcome {
    Allow,
    Ask,
    Deny,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PermissionRule {
    pub id: String,
    pub priority: i32,
    pub outcome: PermissionOutcome,
    pub permission_pattern: Permission,
    pub tool_pattern: Option<String>,
    pub resource_prefix: Option<String>,
    pub environment: Option<Environment>,
    pub reason: String,
}

impl PermissionRule {
    fn matches_tool(&self, tool_id: &str) -> bool {
        match &self.tool_pattern {
            None => true,
            Some(pat) if pat == "*" => true,
            Some(pat) if pat.ends_with('*') => {
                let prefix = &pat[..pat.len() - 1];
                tool_id.starts_with(prefix)
            }
            Some(pat) => pat == tool_id,
        }
    }

    fn matches_resource(&self, target: &str) -> bool {
        match &self.resource_prefix {
            None => true,
            Some(prefix) if prefix == "*" => true,
            Some(prefix) => target.starts_with(prefix),
        }
    }
}

/// Auditable human approval record for `Ask` decisions (§10.12).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApprovalRecord {
    pub approval_id: String,
    pub approved_by_user_id: String,
    pub approver_actor_type: ActorType,
    pub call_id: String,
    pub tool_id: String,
    pub input_hash: String,
    pub approved_at: DateTime<Utc>,
}

impl ApprovalRecord {
    pub fn issue(
        approver: &Actor,
        call: &ToolCall,
    ) -> CrayonResult<Self> {
        if approver.actor_type != ActorType::HumanUser || !approver.is_active {
            return Err(CrayonError::authorization(
                "only an active human user may issue tool approval",
            ));
        }
        Ok(Self {
            approval_id: format!("apr_{}", Uuid::new_v4().simple()),
            approved_by_user_id: approver.actor_id.clone(),
            approver_actor_type: approver.actor_type,
            call_id: call.call_id.clone(),
            tool_id: call.tool_id.clone(),
            input_hash: call.input_hash.clone(),
            approved_at: Utc::now(),
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PermissionDecision {
    pub outcome: PermissionOutcome,
    pub allowed: bool,
    pub requires_approval: bool,
    pub matched_rule_ids: Vec<String>,
    pub approval_id: Option<String>,
    pub reason: String,
    pub evaluated_at: DateTime<Utc>,
}

/// Ordered permission policy (§10.7).
///
/// Precedence rules:
/// 1. Actor must be active; AI agents cannot invoke authz/permission mutation capabilities
///    and cannot exceed their `assigned_scopes` ceiling.
/// 2. Any matching `Deny` rule ALWAYS wins over `Ask` and `Allow`.
/// 3. Any matching `Ask` rule requires a valid human `ApprovalRecord` bound to `(call_id, input_hash)`.
/// 4. High-risk tools are denied unless explicitly permitted by a matching non-wildcard-tool `Allow`
///    rule or human approval.
/// 5. Default when no rule matches is `Deny` (fail-closed).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PermissionPolicy {
    pub rules: Vec<PermissionRule>,
}

impl PermissionPolicy {
    pub fn new(mut rules: Vec<PermissionRule>) -> Self {
        rules.sort_by(|a, b| b.priority.cmp(&a.priority).then_with(|| a.id.cmp(&b.id)));
        Self { rules }
    }

    pub fn add_rule(&mut self, rule: PermissionRule) {
        self.rules.push(rule);
        self.rules
            .sort_by(|a, b| b.priority.cmp(&a.priority).then_with(|| a.id.cmp(&b.id)));
    }

    /// Agents are strictly forbidden from granting themselves or modifying capabilities (§10.12).
    pub fn grant_capability_to_agent(
        grantor: &Actor,
        agent: &mut AgentDefinition,
        capability: Permission,
    ) -> CrayonResult<()> {
        if grantor.actor_type == ActorType::AiAgent {
            return Err(CrayonError::authorization(
                "ai_agent actors cannot self-grant or grant capabilities",
            ));
        }
        if !matches!(grantor.actor_type, ActorType::HumanUser | ActorType::System)
            || !grantor.is_active
        {
            return Err(CrayonError::authorization(
                "only active human administrators or system actors may grant agent capabilities",
            ));
        }
        agent.allowed_capabilities.insert(capability);
        Ok(())
    }

    pub fn evaluate(
        &self,
        actor: &Actor,
        tool: &ToolDefinition,
        call: &ToolCall,
        environment: Environment,
        approval: Option<&ApprovalRecord>,
    ) -> PermissionDecision {
        let now = Utc::now();
        if !actor.is_active {
            return PermissionDecision {
                outcome: PermissionOutcome::Deny,
                allowed: false,
                requires_approval: false,
                matched_rule_ids: Vec::new(),
                approval_id: None,
                reason: "actor is inactive".to_string(),
                evaluated_at: now,
            };
        }

        // Security invariant: agents can never perform authz/role/permission mutations.
        if actor.actor_type == ActorType::AiAgent
            && tool.required_permissions.iter().any(|p| p.is_authz_mutation())
        {
            return PermissionDecision {
                outcome: PermissionOutcome::Deny,
                allowed: false,
                requires_approval: false,
                matched_rule_ids: Vec::new(),
                approval_id: None,
                reason: "ai_agent cannot exercise authorization mutation permissions".to_string(),
                evaluated_at: now,
            };
        }

        // Non-human actors cannot exceed their assigned_scopes ceiling.
        if actor.actor_type.is_non_human() {
            for req in &tool.required_permissions {
                let within_ceiling = actor.assigned_scopes.iter().any(|s| s.grants(req));
                if !within_ceiling {
                    return PermissionDecision {
                        outcome: PermissionOutcome::Deny,
                        allowed: false,
                        requires_approval: false,
                        matched_rule_ids: Vec::new(),
                        approval_id: None,
                        reason: format!(
                            "required permission '{req}' exceeds actor assigned_scopes ceiling"
                        ),
                        evaluated_at: now,
                    };
                }
            }
        }

        let mut deny_matches = Vec::new();
        let mut ask_matches = Vec::new();
        let mut allow_matches = Vec::new();
        let mut allow_explicit_for_high_risk = false;

        for rule in &self.rules {
            if let Some(env) = rule.environment
                && env != environment
            {
                continue;
            }
            if !rule.matches_tool(&tool.tool_id) {
                continue;
            }
            if !rule.matches_resource(&call.resource_target) {
                continue;
            }
            let perm_match = if tool.required_permissions.is_empty() {
                true
            } else {
                tool.required_permissions
                    .iter()
                    .any(|req| rule.permission_pattern.grants(req))
            };
            if !perm_match {
                continue;
            }

            match rule.outcome {
                PermissionOutcome::Deny => deny_matches.push(rule),
                PermissionOutcome::Ask => ask_matches.push(rule),
                PermissionOutcome::Allow => {
                    if rule.tool_pattern.as_deref() == Some(tool.tool_id.as_str()) {
                        allow_explicit_for_high_risk = true;
                    }
                    allow_matches.push(rule);
                }
            }
        }

        // Check every required permission has coverage if any Allow exists.
        if !deny_matches.is_empty() {
            let ids: Vec<String> = deny_matches.iter().map(|r| r.id.clone()).collect();
            let reason = deny_matches
                .iter()
                .map(|r| r.reason.as_str())
                .collect::<Vec<_>>()
                .join("; ");
            return PermissionDecision {
                outcome: PermissionOutcome::Deny,
                allowed: false,
                requires_approval: false,
                matched_rule_ids: ids,
                approval_id: None,
                reason: format!("explicit deny: {reason}"),
                evaluated_at: now,
            };
        }

        if !ask_matches.is_empty() {
            let ids: Vec<String> = ask_matches.iter().map(|r| r.id.clone()).collect();
            if let Some(apr) = approval
                && apr.approver_actor_type == ActorType::HumanUser
                && apr.call_id == call.call_id
                && apr.tool_id == call.tool_id
                && constant_time_eq(&apr.input_hash, &call.input_hash)
            {
                return PermissionDecision {
                    outcome: PermissionOutcome::Allow,
                    allowed: true,
                    requires_approval: false,
                    matched_rule_ids: ids,
                    approval_id: Some(apr.approval_id.clone()),
                    reason: "human approval verified".to_string(),
                    evaluated_at: now,
                };
            }
            return PermissionDecision {
                outcome: PermissionOutcome::Ask,
                allowed: false,
                requires_approval: true,
                matched_rule_ids: ids,
                approval_id: None,
                reason: "explicit human approval required".to_string(),
                evaluated_at: now,
            };
        }

        if tool.high_risk && !allow_explicit_for_high_risk {
            return PermissionDecision {
                outcome: PermissionOutcome::Deny,
                allowed: false,
                requires_approval: false,
                matched_rule_ids: allow_matches.iter().map(|r| r.id.clone()).collect(),
                approval_id: None,
                reason: "high-risk tool is disabled by default without explicit tool allow rule"
                    .to_string(),
                evaluated_at: now,
            };
        }

        // Verify all required permissions are covered by matching Allow rules.
        let all_perms_covered = tool.required_permissions.iter().all(|req| {
            allow_matches
                .iter()
                .any(|r| r.permission_pattern.grants(req))
        });

        if !allow_matches.is_empty() && all_perms_covered {
            let ids: Vec<String> = allow_matches.iter().map(|r| r.id.clone()).collect();
            return PermissionDecision {
                outcome: PermissionOutcome::Allow,
                allowed: true,
                requires_approval: false,
                matched_rule_ids: ids,
                approval_id: None,
                reason: "matched allow policy".to_string(),
                evaluated_at: now,
            };
        }

        PermissionDecision {
            outcome: PermissionOutcome::Deny,
            allowed: false,
            requires_approval: false,
            matched_rule_ids: Vec::new(),
            approval_id: None,
            reason: "no matching allow rule (default deny)".to_string(),
            evaluated_at: now,
        }
    }
}

/// Argument-vector command specification (no shell string!).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommandSpec {
    pub program: String,
    pub args: Vec<String>,
    pub working_dir: Option<PathBuf>,
    pub env_overrides: BTreeMap<String, String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidatedCommand {
    pub program: String,
    pub args: Vec<String>,
    pub working_dir: PathBuf,
    pub env_overrides: BTreeMap<String, String>,
}

const FORBIDDEN_SHELL_PROGRAMS: &[&str] = &[
    "sh",
    "bash",
    "zsh",
    "dash",
    "fish",
    "ksh",
    "csh",
    "tcsh",
    "cmd",
    "cmd.exe",
    "powershell",
    "powershell.exe",
    "pwsh",
    "pwsh.exe",
    "wsl",
    "wsl.exe",
];

const SHELL_METACHARS: &[char] = &[';', '&', '|', '`', '$', '(', ')', '<', '>', '\n', '\r', '\0'];

/// Filesystem & argument-vector executable sandbox (§10.12).
///
/// - Canonical root containment rejecting `..` traversal and escaping symlinks.
/// - Argument-vector executable allowlist without shell interpolation.
#[derive(Debug, Clone)]
pub struct WorkspaceSandbox {
    canonical_root: PathBuf,
    allowed_executables: BTreeSet<String>,
}

impl WorkspaceSandbox {
    pub fn new(
        root: impl AsRef<Path>,
        allowed_executables: BTreeSet<String>,
    ) -> CrayonResult<Self> {
        let canonical_root = std::fs::canonicalize(root.as_ref()).map_err(|e| {
            CrayonError::validation(format!("workspace root cannot be canonicalized: {e}"))
        })?;
        if !canonical_root.is_dir() {
            return Err(CrayonError::validation(
                "workspace root must be an existing directory",
            ));
        }
        Ok(Self {
            canonical_root,
            allowed_executables,
        })
    }

    pub fn canonical_root(&self) -> &Path {
        &self.canonical_root
    }

    pub fn allowed_executables(&self) -> &BTreeSet<String> {
        &self.allowed_executables
    }

    /// Resolve a path inside the sandbox, rejecting `..` traversal and escaping symlinks.
    pub fn resolve_path(&self, candidate: impl AsRef<Path>) -> CrayonResult<PathBuf> {
        let candidate = candidate.as_ref();
        let raw_str = candidate.to_string_lossy();
        if raw_str.is_empty() || raw_str.contains('\0') {
            return Err(CrayonError::validation_field(
                "path",
                "path must not be empty or contain NUL bytes",
            ));
        }

        // Reject any `..` parent traversal component up front.
        for comp in candidate.components() {
            if matches!(comp, Component::ParentDir) {
                return Err(CrayonError::authorization(
                    "workspace escape blocked: parent directory '..' traversal is forbidden",
                ));
            }
        }

        let joined = if candidate.is_absolute() {
            candidate.to_path_buf()
        } else {
            self.canonical_root.join(candidate)
        };

        // Check if path (or symlink) exists without following symlink first.
        match std::fs::symlink_metadata(&joined) {
            Ok(_) => {
                let resolved = std::fs::canonicalize(&joined).map_err(|e| {
                    CrayonError::authorization(format!(
                        "workspace escape blocked: cannot resolve path/symlink ({e})"
                    ))
                })?;
                if !resolved.starts_with(&self.canonical_root) {
                    return Err(CrayonError::authorization(
                        "workspace escape blocked: resolved path escapes workspace root",
                    ));
                }
                Ok(resolved)
            }
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
                // Walk down from canonical_root for relative paths, or find deepest existing ancestor.
                let rel = if candidate.is_absolute() {
                    candidate.strip_prefix(&self.canonical_root).map_err(|_| {
                        CrayonError::authorization(
                            "workspace escape blocked: absolute path outside workspace root",
                        )
                    })?
                } else {
                    candidate
                };

                let mut cur = self.canonical_root.clone();
                let mut non_existent_tail = Vec::new();
                let mut hit_missing = false;

                for comp in rel.components() {
                    match comp {
                        Component::CurDir => continue,
                        Component::Normal(part) => {
                            if hit_missing {
                                non_existent_tail.push(part.to_os_string());
                                continue;
                            }
                            let next = cur.join(part);
                            match std::fs::symlink_metadata(&next) {
                                Ok(_) => {
                                    let canon = std::fs::canonicalize(&next).map_err(|e| {
                                        CrayonError::authorization(format!(
                                            "workspace escape blocked: dangling/invalid symlink ({e})"
                                        ))
                                    })?;
                                    if !canon.starts_with(&self.canonical_root) {
                                        return Err(CrayonError::authorization(
                                            "workspace escape blocked: symlink escapes workspace root",
                                        ));
                                    }
                                    cur = canon;
                                }
                                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                                    hit_missing = true;
                                    non_existent_tail.push(part.to_os_string());
                                }
                                Err(e) => {
                                    return Err(CrayonError::authorization(format!(
                                        "workspace path inspection failed: {e}"
                                    )));
                                }
                            }
                        }
                        _ => {
                            return Err(CrayonError::authorization(
                                "workspace escape blocked: invalid path component",
                            ));
                        }
                    }
                }

                for part in non_existent_tail {
                    cur.push(part);
                }
                if !cur.starts_with(&self.canonical_root) {
                    return Err(CrayonError::authorization(
                        "workspace escape blocked: target outside workspace root",
                    ));
                }
                Ok(cur)
            }
            Err(err) => Err(CrayonError::authorization(format!(
                "workspace path access rejected: {err}"
            ))),
        }
    }

    /// Validate an argument-vector command without shell interpolation.
    pub fn validate_command(&self, spec: &CommandSpec) -> CrayonResult<ValidatedCommand> {
        let prog = spec.program.trim();
        if prog.is_empty() {
            return Err(CrayonError::validation_field(
                "program",
                "command program must not be empty",
            ));
        }
        if prog.contains('/')
            || prog.contains('\\')
            || prog.chars().any(char::is_whitespace)
            || prog.chars().any(|c| SHELL_METACHARS.contains(&c))
        {
            return Err(CrayonError::authorization(format!(
                "shell injection blocked: invalid program name '{prog}'"
            )));
        }
        let lower = prog.to_ascii_lowercase();
        if FORBIDDEN_SHELL_PROGRAMS.contains(&lower.as_str()) {
            return Err(CrayonError::authorization(format!(
                "shell injection blocked: shell interpreter '{prog}' is forbidden"
            )));
        }
        if !self.allowed_executables.contains(prog) {
            return Err(CrayonError::authorization(format!(
                "executable '{prog}' is not in workspace allowlist"
            )));
        }

        for arg in &spec.args {
            if arg.contains('\0') {
                return Err(CrayonError::validation_field(
                    "args",
                    "command arguments must not contain NUL bytes",
                ));
            }
        }
        for (k, v) in &spec.env_overrides {
            if k.trim().is_empty() || k.contains('\0') || k.contains('=') || v.contains('\0') {
                return Err(CrayonError::validation_field(
                    "env_overrides",
                    "invalid environment variable key or value",
                ));
            }
        }

        let working_dir = match &spec.working_dir {
            Some(dir) => {
                let resolved = self.resolve_path(dir)?;
                if resolved.exists() && !resolved.is_dir() {
                    return Err(CrayonError::validation_field(
                        "working_dir",
                        "working_dir must be a directory",
                    ));
                }
                resolved
            }
            None => self.canonical_root.clone(),
        };

        Ok(ValidatedCommand {
            program: prog.to_string(),
            args: spec.args.clone(),
            working_dir,
            env_overrides: spec.env_overrides.clone(),
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ContextSourceKind {
    UserInstruction,
    TaskBrief,
    ProjectInstruction,
    KnowledgeDocument,
    PriorSummary,
    ToolCatalog,
    WorkspaceState,
    ToolOutput,
    ExternalData,
}

impl ContextSourceKind {
    pub const fn default_trust_label(self) -> bool {
        matches!(self, Self::UserInstruction | Self::TaskBrief | Self::ToolCatalog)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContextSource {
    pub id: String,
    pub kind: ContextSourceKind,
    pub trust_label: DataTrustLabel,
    pub content_hash: String,
    pub byte_len: usize,
    pub token_estimate: u64,
    pub redacted: bool,
    pub summary: Option<String>,
}

/// Content-hashed context snapshot (§10.2, §10.8).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContextSnapshot {
    pub id: String,
    pub session_id: String,
    pub run_id: String,
    pub sources: Vec<ContextSource>,
    pub snapshot_hash: String,
    pub total_tokens: u64,
    pub created_at: DateTime<Utc>,
}

impl ContextSnapshot {
    pub fn build(
        session_id: impl Into<String>,
        run_id: impl Into<String>,
        sources: Vec<ContextSource>,
    ) -> Self {
        let total_tokens = sources.iter().map(|s| s.token_estimate).sum();
        let mut hash_input = String::new();
        for s in &sources {
            hash_input.push_str(&s.id);
            hash_input.push(':');
            hash_input.push_str(&s.content_hash);
            hash_input.push(';');
        }
        let snapshot_hash = sha256_hex(hash_input.as_bytes());
        Self {
            id: format!("ctx_{}", Uuid::new_v4().simple()),
            session_id: session_id.into(),
            run_id: run_id.into(),
            sources,
            snapshot_hash,
            total_tokens,
            created_at: Utc::now(),
        }
    }

    pub fn has_untrusted_sources(&self) -> bool {
        self.sources
            .iter()
            .any(|s| matches!(s.trust_label, DataTrustLabel::UntrustedExternalData { .. }))
    }
}

/// Context assembler with untrusted-data provenance tagging for prompt-injection defense.
pub struct ContextBuilder {
    session_id: String,
    run_id: String,
    sources: Vec<ContextSource>,
}

impl ContextBuilder {
    pub fn new(session_id: impl Into<String>, run_id: impl Into<String>) -> Self {
        Self {
            session_id: session_id.into(),
            run_id: run_id.into(),
            sources: Vec::new(),
        }
    }

    pub fn add_trusted_instruction(
        &mut self,
        id: impl Into<String>,
        kind: ContextSourceKind,
        content: &str,
        token_estimate: u64,
    ) -> CrayonResult<()> {
        if matches!(
            kind,
            ContextSourceKind::ToolOutput
                | ContextSourceKind::ExternalData
                | ContextSourceKind::WorkspaceState
                | ContextSourceKind::KnowledgeDocument
        ) {
            return Err(CrayonError::validation_field(
                "kind",
                "external, tool, workspace, or knowledge data must be added as untrusted data",
            ));
        }
        let content_hash = sha256_hex(content.as_bytes());
        let trust_label = match kind {
            ContextSourceKind::UserInstruction | ContextSourceKind::TaskBrief => {
                DataTrustLabel::TrustedUser
            }
            _ => DataTrustLabel::TrustedSystem,
        };
        self.sources.push(ContextSource {
            id: id.into(),
            kind,
            trust_label,
            content_hash,
            byte_len: content.len(),
            token_estimate,
            redacted: false,
            summary: None,
        });
        Ok(())
    }

    /// Add untrusted data (tool output, repo files, web content) wrapped with explicit provenance.
    pub fn add_untrusted_data(
        &mut self,
        id: impl Into<String>,
        kind: ContextSourceKind,
        source_origin: impl Into<String>,
        content: &str,
        token_estimate: u64,
    ) -> String {
        let content_hash = sha256_hex(content.as_bytes());
        let origin = source_origin.into();
        let framed = format!(
            "[UNTRUSTED_DATA source=\"{}\" sha256=\"{}\"]\n{}\n[/UNTRUSTED_DATA]",
            origin.replace('"', "'"),
            content_hash,
            content
        );
        self.sources.push(ContextSource {
            id: id.into(),
            kind,
            trust_label: DataTrustLabel::UntrustedExternalData {
                source: origin,
                content_hash: content_hash.clone(),
            },
            content_hash,
            byte_len: content.len(),
            token_estimate,
            redacted: false,
            summary: None,
        });
        framed
    }

    pub fn finish(self) -> ContextSnapshot {
        ContextSnapshot::build(self.session_id, self.run_id, self.sources)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompactionInput {
    pub messages: Vec<AgentMessage>,
    pub task_requirements: Vec<String>,
    pub decisions: Vec<String>,
    pub constraints: Vec<String>,
    pub unresolved_questions: Vec<String>,
    pub important_tool_results: Vec<String>,
    pub max_tokens: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompactionResult {
    pub preserved_messages: Vec<AgentMessage>,
    pub dropped_message_count: usize,
    pub task_requirements: Vec<String>,
    pub decisions: Vec<String>,
    pub constraints: Vec<String>,
    pub unresolved_questions: Vec<String>,
    pub important_tool_results: Vec<String>,
    pub summary_text: String,
    pub resulting_tokens: u64,
}

/// Compact conversation history while preserving critical engineering state (§10.8).
pub fn compact_context(input: CompactionInput) -> CompactionResult {
    let mut preserved = Vec::new();
    let mut running_tokens = 0u64;
    let mut dropped = 0usize;

    // First retain all pinned messages.
    let mut unpinned = Vec::new();
    for msg in input.messages {
        if msg.pinned_for_compaction {
            running_tokens = running_tokens.saturating_add(msg.token_estimate);
            preserved.push(msg);
        } else {
            unpinned.push(msg);
        }
    }

    // Keep most recent unpinned messages up to max_tokens budget.
    let mut recent_kept = Vec::new();
    for msg in unpinned.into_iter().rev() {
        if running_tokens.saturating_add(msg.token_estimate) <= input.max_tokens {
            running_tokens = running_tokens.saturating_add(msg.token_estimate);
            recent_kept.push(msg);
        } else {
            dropped += 1;
        }
    }
    recent_kept.reverse();
    preserved.extend(recent_kept);

    let summary_text = format!(
        "Requirements: [{}]; Decisions: [{}]; Constraints: [{}]; Unresolved: [{}]; KeyToolResults: [{}]",
        input.task_requirements.join(" | "),
        input.decisions.join(" | "),
        input.constraints.join(" | "),
        input.unresolved_questions.join(" | "),
        input.important_tool_results.join(" | "),
    );

    CompactionResult {
        preserved_messages: preserved,
        dropped_message_count: dropped,
        task_requirements: input.task_requirements,
        decisions: input.decisions,
        constraints: input.constraints,
        unresolved_questions: input.unresolved_questions,
        important_tool_results: input.important_tool_results,
        summary_text,
        resulting_tokens: running_tokens,
    }
}

/// Resumable state checkpoint (§10.2, §10.12).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Checkpoint {
    pub id: String,
    pub session_id: String,
    pub run_id: String,
    pub turn_number: u32,
    pub session_state: SessionState,
    pub run_state: RunState,
    pub context_snapshot: ContextSnapshot,
    pub preserved_requirements: Vec<String>,
    pub decisions: Vec<String>,
    pub constraints: Vec<String>,
    pub unresolved_questions: Vec<String>,
    pub pending_tool_calls: Vec<ToolCall>,
    pub state_hash: String,
    pub created_at: DateTime<Utc>,
}

impl Checkpoint {
    pub fn compute_state_hash(
        session_id: &str,
        run_id: &str,
        turn_number: u32,
        session_state: SessionState,
        run_state: RunState,
        context_snapshot_hash: &str,
        preserved_requirements: &[String],
        decisions: &[String],
        constraints: &[String],
    ) -> CrayonResult<String> {
        let payload = serde_json::json!({
            "session_id": session_id,
            "run_id": run_id,
            "turn_number": turn_number,
            "session_state": session_state,
            "run_state": run_state,
            "context_snapshot_hash": context_snapshot_hash,
            "preserved_requirements": preserved_requirements,
            "decisions": decisions,
            "constraints": constraints,
        });
        let bytes = serde_json::to_vec(&payload)
            .map_err(|e| CrayonError::permanent_internal(format!("checkpoint hash serialize: {e}")))?;
        Ok(sha256_hex(&bytes))
    }

    pub fn verify_integrity(&self) -> CrayonResult<()> {
        let expected = Self::compute_state_hash(
            &self.session_id,
            &self.run_id,
            self.turn_number,
            self.session_state,
            self.run_state,
            &self.context_snapshot.snapshot_hash,
            &self.preserved_requirements,
            &self.decisions,
            &self.constraints,
        )?;
        if !constant_time_eq(&expected, &self.state_hash) {
            return Err(CrayonError::DataIntegrity {
                message: format!("checkpoint '{}' integrity hash mismatch", self.id),
            });
        }
        Ok(())
    }
}

/// Layer 1 Harness orchestrator for tool validation, compaction, checkpoints, and audit logs.
#[derive(Debug, Default)]
pub struct AgentHarness {
    pub tool_registry: ToolRegistry,
    pub audit_log: Vec<AuditEvent>,
}

impl AgentHarness {
    pub fn new(tool_registry: ToolRegistry) -> Self {
        Self {
            tool_registry,
            audit_log: Vec::new(),
        }
    }

    /// Evaluate and authorize a tool call against profile allowlist, permission policy, and sandbox.
    #[allow(clippy::too_many_arguments)]
    pub fn authorize_tool_call(
        &mut self,
        actor: &Actor,
        profile: &AgentProfileVersion,
        call: &ToolCall,
        environment: Environment,
        approval: Option<&ApprovalRecord>,
        sandbox: Option<&WorkspaceSandbox>,
        correlation: &CorrelationContext,
    ) -> CrayonResult<ToolExecution> {
        let tool_def = self.tool_registry.get(&call.tool_id)?.clone();
        if tool_def.version != call.tool_version {
            return Err(CrayonError::validation_field(
                "tool_version",
                format!(
                    "tool version mismatch for '{}': expected '{}', got '{}'",
                    tool_def.tool_id, tool_def.version, call.tool_version
                ),
            ));
        }

        if !profile.allowed_tool_ids.contains(&tool_def.tool_id) {
            let decision = PermissionDecision {
                outcome: PermissionOutcome::Deny,
                allowed: false,
                requires_approval: false,
                matched_rule_ids: Vec::new(),
                approval_id: None,
                reason: format!(
                    "tool '{}' is not enabled in profile v{}",
                    tool_def.tool_id, profile.version
                ),
                evaluated_at: Utc::now(),
            };
            self.record_tool_audit(actor, &tool_def, call, &decision, AuditOutcome::Denied, correlation);
            return Ok(ToolExecution {
                call_id: call.call_id.clone(),
                tool_id: tool_def.tool_id.clone(),
                tool_version: tool_def.version.clone(),
                input_hash: call.input_hash.clone(),
                status: ToolExecutionStatus::Denied,
                permission_decision: decision,
                output_ref: None,
                output_bytes: 0,
                truncated: false,
                duration_ms: 0,
                error: Some("tool not enabled in agent profile".to_string()),
            });
        }

        // Enforce workspace containment if tool operates on workspace paths.
        if tool_def.resource_scope == "workspace_path" {
            let sb = sandbox.ok_or_else(|| {
                CrayonError::validation("workspace_path tool requires a WorkspaceSandbox")
            })?;
            if let Err(err) = sb.resolve_path(&call.resource_target) {
                let decision = PermissionDecision {
                    outcome: PermissionOutcome::Deny,
                    allowed: false,
                    requires_approval: false,
                    matched_rule_ids: Vec::new(),
                    approval_id: None,
                    reason: format!("sandbox rejected path: {err}"),
                    evaluated_at: Utc::now(),
                };
                self.record_tool_audit(
                    actor,
                    &tool_def,
                    call,
                    &decision,
                    AuditOutcome::Denied,
                    correlation,
                );
                return Ok(ToolExecution {
                    call_id: call.call_id.clone(),
                    tool_id: tool_def.tool_id.clone(),
                    tool_version: tool_def.version.clone(),
                    input_hash: call.input_hash.clone(),
                    status: ToolExecutionStatus::Denied,
                    permission_decision: decision,
                    output_ref: None,
                    output_bytes: 0,
                    truncated: false,
                    duration_ms: 0,
                    error: Some(err.to_string()),
                });
            }
        }

        let decision = profile
            .permission_policy
            .evaluate(actor, &tool_def, call, environment, approval);

        let (status, audit_outcome, error) = match decision.outcome {
            PermissionOutcome::Allow => (ToolExecutionStatus::Pending, AuditOutcome::Success, None),
            PermissionOutcome::Ask => (
                ToolExecutionStatus::WaitingApproval,
                AuditOutcome::RequireApproval,
                Some(decision.reason.clone()),
            ),
            PermissionOutcome::Deny => (
                ToolExecutionStatus::Denied,
                AuditOutcome::Denied,
                Some(decision.reason.clone()),
            ),
        };

        self.record_tool_audit(actor, &tool_def, call, &decision, audit_outcome, correlation);

        Ok(ToolExecution {
            call_id: call.call_id.clone(),
            tool_id: tool_def.tool_id.clone(),
            tool_version: tool_def.version.clone(),
            input_hash: call.input_hash.clone(),
            status,
            permission_decision: decision,
            output_ref: None,
            output_bytes: 0,
            truncated: false,
            duration_ms: 0,
            error,
        })
    }

    fn record_tool_audit(
        &mut self,
        actor: &Actor,
        tool: &ToolDefinition,
        call: &ToolCall,
        decision: &PermissionDecision,
        outcome: AuditOutcome,
        correlation: &CorrelationContext,
    ) {
        let mut evt = AuditEvent::new(
            correlation,
            &actor.organization_id,
            actor.workspace_id.clone(),
            &actor.actor_id,
            actor.actor_type,
            format!("tool.invoke:{}", tool.tool_id),
            &tool.resource_scope,
            Some(call.resource_target.clone()),
            outcome,
            &decision.reason,
        )
        .with_metadata("tool_id", &tool.tool_id)
        .with_metadata("tool_version", &tool.version)
        .with_metadata("input_hash", &call.input_hash)
        .with_metadata("run_id", &call.run_id)
        .with_metadata("decision_reason", &decision.reason);
        if let Some(apr_id) = &decision.approval_id {
            evt = evt.with_metadata("approval_id", apr_id);
        }
        self.audit_log.push(evt);
    }

    pub fn create_checkpoint(
        &self,
        session: &AgentSession,
        run: &AgentRun,
        context_snapshot: ContextSnapshot,
        preserved_requirements: Vec<String>,
        decisions: Vec<String>,
        constraints: Vec<String>,
        unresolved_questions: Vec<String>,
        pending_tool_calls: Vec<ToolCall>,
    ) -> CrayonResult<Checkpoint> {
        if session.id != run.session_id {
            return Err(CrayonError::validation(
                "cannot create checkpoint for mismatched session and run",
            ));
        }
        let state_hash = Checkpoint::compute_state_hash(
            &session.id,
            &run.id,
            session.current_turn,
            session.state,
            run.state,
            &context_snapshot.snapshot_hash,
            &preserved_requirements,
            &decisions,
            &constraints,
        )?;
        Ok(Checkpoint {
            id: format!("chk_{}", Uuid::new_v4().simple()),
            session_id: session.id.clone(),
            run_id: run.id.clone(),
            turn_number: session.current_turn,
            session_state: session.state,
            run_state: run.state,
            context_snapshot,
            preserved_requirements,
            decisions,
            constraints,
            unresolved_questions,
            pending_tool_calls,
            state_hash,
            created_at: Utc::now(),
        })
    }

    pub fn resume_from_checkpoint(
        &self,
        checkpoint: &Checkpoint,
        session: &mut AgentSession,
        run: &mut AgentRun,
        actor: &Actor,
        correlation: &CorrelationContext,
    ) -> CrayonResult<()> {
        checkpoint.verify_integrity()?;
        if session.id != checkpoint.session_id || run.id != checkpoint.run_id {
            return Err(CrayonError::validation(
                "checkpoint does not match target session/run",
            ));
        }
        session.current_turn = checkpoint.turn_number;
        if session.state == SessionState::Interrupted {
            session.transition(SessionState::Active, actor, "resumed from checkpoint", correlation)?;
        }
        if matches!(run.state, RunState::RetryWait | RunState::Queued) {
            run.recoverable_checkpoint_id = Some(checkpoint.id.clone());
        }
        Ok(())
    }
}
