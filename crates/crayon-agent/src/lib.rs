//! CRAYON Agent Harness, Organization & Remote Execution (M07 + M08).
//!
//! Strictly separated into 3 layers per BLUEPRINT §10.1:
//! 1. `harness` (`AgentHarness`): sessions, runs, turns, messages, tool registry,
//!    permission policy, workspace sandbox, context snapshots, compaction, checkpoints.
//! 2. `organization` (`AgentOrganization`): teams, roles, reporting hierarchy, goals,
//!    budgets, work leases, and idempotent heartbeat scheduler.
//! 3. `runtime` (`RuntimeAdapter`, `LocalRuntimeAdapter`, `RemoteHostTrust`):
//!    isolated process execution, cancellation, and SSH remote host trust.

pub mod harness;
pub mod hash;
pub mod organization;
pub mod runtime;

pub use harness::{
    AgentDefinition, AgentHarness, AgentMessage, AgentMessageRole, AgentMode, AgentProfileVersion,
    AgentRun, AgentSession, AgentTurn, ApprovalRecord, CancellationBehavior, Checkpoint,
    CommandSpec, CompactionInput, CompactionResult, ContentPart, ContextBuilder, ContextSnapshot,
    ContextSource, ContextSourceKind, DataTrustLabel, ExecutionClass, PermissionDecision,
    PermissionOutcome, PermissionPolicy, PermissionRule, RunState, RunTransition, SessionState,
    SessionTransition, ToolCall, ToolDefinition, ToolExecution, ToolExecutionStatus, ToolRegistry,
    ValidatedCommand, WorkspaceSandbox, compact_context,
};
pub use organization::{
    AgentAssignment, AgentBudget, AgentGoal, AgentLifecycleStatus, AgentOrgRecord,
    AgentOrganization, AgentRole, AssignmentStatus, BudgetCheckOutcome, BudgetLimitKind,
    BudgetPeriod, GoalStatus, HeartbeatAction, HeartbeatEvent, HeartbeatResult,
    HeartbeatScheduler, HeartbeatTrigger, KeyResult, LeaseStatus, OrgTeam, RunUsage, WorkLease,
};
pub use runtime::{
    EnrollHostRequest, HostTrustStatus, LocalRuntimeAdapter, RemoteHostTrust, ResourceLimits,
    RuntimeAdapter, RuntimeArtifact, RuntimeExecutionHandle, RuntimeExecutionRequest,
    RuntimeExecutionResult, RuntimeExecutionStatus, RuntimeTarget, TrustedHostRecord,
};

pub fn crate_name() -> &'static str {
    "crayon-agent"
}
