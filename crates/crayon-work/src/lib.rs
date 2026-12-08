//! CRAYON project, task, ticket, and collaboration domain.

pub mod dependency;
pub mod hierarchy;
pub mod ids;
pub mod state_machine;
pub mod status;
pub mod work_item;

pub use dependency::{
    ChainNode, Dependency, DependencyGraph, DependencyRejection, DependencyType, ReadinessIssue,
    ReadinessReport,
};
pub use hierarchy::{
    Cycle, CycleStatus, Goal, GoalStatus, Initiative, InitiativeStatus, KeyResult, Milestone,
    MilestoneStatus, Project, ProjectStatus, TeamRef, WorkspaceRef,
};
pub use state_machine::{
    ActorGrants, Guard, TransitionContext, TransitionOutcome, TransitionRequest,
    TransitionRequestBuilder, TransitionRule, WORK_AGGREGATE_TYPE, WORK_EVENT_VERSION,
    WORK_SOURCE_COMPONENT, WORK_SOURCE_DOMAIN, WorkRole, WorkStateMachine,
    default_role_permissions, default_transition_table,
};
pub use status::{SideStateReason, WorkStatus};
pub use work_item::{
    AcceptanceCriterion, DodItem, Estimate, Priority, SourceReference, TShirtSize, WorkItem,
    WorkItemType,
};

pub fn crate_name() -> &'static str {
    "crayon-work"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_transition_table_non_empty() {
        assert!(!default_transition_table().is_empty());
    }
}
