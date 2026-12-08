use std::collections::BTreeSet;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crayon_core::{CrayonError, RiskLevel};

use crate::hierarchy::WorkspaceRef;
use crate::ids::{
    ActorId, CycleId, MilestoneId, OrganizationId, ProjectId, WorkItemId, WorkspaceId,
};
use crate::status::{SideStateReason, WorkStatus};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WorkItemType {
    Epic,
    Story,
    Task,
    Bug,
    Subtask,
    Spike,
    Chore,
    Incident,
}

impl WorkItemType {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Epic => "epic",
            Self::Story => "story",
            Self::Task => "task",
            Self::Bug => "bug",
            Self::Subtask => "subtask",
            Self::Spike => "spike",
            Self::Chore => "chore",
            Self::Incident => "incident",
        }
    }

    /// Epics are containers: they are not directly executed, so they never take
    /// an execution lease.
    pub const fn is_container(self) -> bool {
        matches!(self, Self::Epic)
    }

    /// Types that conventionally must have a parent.
    pub const fn requires_parent(self) -> bool {
        matches!(self, Self::Subtask)
    }
}

impl std::fmt::Display for WorkItemType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Priority {
    None,
    Low,
    Medium,
    High,
    Urgent,
}

impl Priority {
    /// Higher sorts first.
    pub const fn rank(self) -> u8 {
        match self {
            Self::Urgent => 4,
            Self::High => 3,
            Self::Medium => 2,
            Self::Low => 1,
            Self::None => 0,
        }
    }
}

/// Size estimate. Story points and hours are kept as exact integers (hours are
/// whole; finer granularity belongs in time tracking, not estimates).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "unit", content = "value")]
pub enum Estimate {
    StoryPoints(u32),
    Hours(u32),
    TShirt(TShirtSize),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TShirtSize {
    Xs,
    S,
    M,
    L,
    Xl,
}

impl Estimate {
    /// Rough normalisation to hours for capacity roll-ups. Explicitly a
    /// heuristic, not an accounting figure.
    pub const fn approx_hours(self) -> u32 {
        match self {
            Self::StoryPoints(p) => p.saturating_mul(4),
            Self::Hours(h) => h,
            Self::TShirt(TShirtSize::Xs) => 2,
            Self::TShirt(TShirtSize::S) => 8,
            Self::TShirt(TShirtSize::M) => 24,
            Self::TShirt(TShirtSize::L) => 56,
            Self::TShirt(TShirtSize::Xl) => 120,
        }
    }
}

/// A single checkable statement of expected behaviour.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AcceptanceCriterion {
    pub id: String,
    pub statement: String,
    pub satisfied: bool,
    pub evidence: Option<String>,
}

/// Definition-of-done checklist item.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DodItem {
    pub id: String,
    pub statement: String,
    pub satisfied: bool,
}

/// Where the item came from (import, email, agent proposal, API, ...).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "kind")]
pub enum SourceReference {
    Manual,
    Import { system: String, external_id: String },
    Api { client_id: String },
    AgentProposal { agent_id: String, run_id: Option<String> },
    Workflow { workflow_id: String, run_id: Option<String> },
    ExternalEvent { event_id: String },
}

/// Canonical work-item model (BLUEPRINT §12.2-12.3). One model covers
/// epics/stories/tasks/bugs/subtasks; type-specific behaviour is expressed via
/// [`WorkItemType`] rather than duplicate tables.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkItem {
    pub id: WorkItemId,
    pub organization_id: OrganizationId,
    pub workspace_id: WorkspaceId,
    /// Monotonic per-project sequence number (human key `KEY-seq`).
    pub sequence: u64,
    pub project_id: Option<ProjectId>,
    pub parent_id: Option<WorkItemId>,
    pub item_type: WorkItemType,
    pub title: String,
    pub description: Option<String>,
    pub status: WorkStatus,
    pub side_state_reason: Option<SideStateReason>,
    pub priority: Priority,
    pub estimate: Option<Estimate>,
    pub labels: BTreeSet<String>,
    pub component: Option<String>,
    pub milestone_id: Option<MilestoneId>,
    pub cycle_id: Option<CycleId>,
    pub acceptance_criteria: Vec<AcceptanceCriterion>,
    pub definition_of_done: Vec<DodItem>,
    pub risk_level: RiskLevel,
    pub start_date: Option<DateTime<Utc>>,
    pub due_date: Option<DateTime<Utc>>,
    pub reporter_id: ActorId,
    pub source: SourceReference,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub completed_at: Option<DateTime<Utc>>,
    /// Optimistic concurrency token; incremented on every persisted mutation.
    pub version: u64,
}

impl WorkItem {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        tenant: &WorkspaceRef,
        sequence: u64,
        item_type: WorkItemType,
        title: impl Into<String>,
        reporter_id: impl Into<ActorId>,
        source: SourceReference,
        now: DateTime<Utc>,
    ) -> Self {
        Self {
            id: WorkItemId::generate(),
            organization_id: tenant.organization_id.clone(),
            workspace_id: tenant.workspace_id.clone(),
            sequence,
            project_id: None,
            parent_id: None,
            item_type,
            title: title.into(),
            description: None,
            status: WorkStatus::Inbox,
            side_state_reason: None,
            priority: Priority::None,
            estimate: None,
            labels: BTreeSet::new(),
            component: None,
            milestone_id: None,
            cycle_id: None,
            acceptance_criteria: Vec::new(),
            definition_of_done: Vec::new(),
            risk_level: RiskLevel::Low,
            start_date: None,
            due_date: None,
            reporter_id: reporter_id.into(),
            source,
            created_at: now,
            updated_at: now,
            completed_at: None,
            version: 1,
        }
    }

    pub fn tenant(&self) -> WorkspaceRef {
        WorkspaceRef {
            organization_id: self.organization_id.clone(),
            workspace_id: self.workspace_id.clone(),
        }
    }

    pub fn human_key(&self, project_key: &str) -> String {
        format!("{project_key}-{}", self.sequence)
    }

    pub fn validate(&self) -> Result<(), CrayonError> {
        self.id.validate()?;
        self.organization_id.validate()?;
        self.workspace_id.validate()?;
        self.reporter_id.validate()?;
        if let Some(project_id) = &self.project_id {
            project_id.validate()?;
        }
        if let Some(parent_id) = &self.parent_id {
            parent_id.validate()?;
            if parent_id == &self.id {
                return Err(CrayonError::validation_field(
                    "parent_id",
                    "work item cannot be its own parent",
                ));
            }
        }
        if self.item_type.requires_parent() && self.parent_id.is_none() {
            return Err(CrayonError::validation_field(
                "parent_id",
                format!("{} requires a parent work item", self.item_type),
            ));
        }
        if self.title.trim().is_empty() {
            return Err(CrayonError::validation_field("title", "work item title must not be empty"));
        }
        if self.title.chars().count() > 512 {
            return Err(CrayonError::validation_field("title", "work item title exceeds 512 chars"));
        }
        if self.sequence == 0 {
            return Err(CrayonError::validation_field("sequence", "sequence must be >= 1"));
        }
        if self.version == 0 {
            return Err(CrayonError::validation_field("version", "version must be >= 1"));
        }
        if let (Some(start), Some(due)) = (self.start_date, self.due_date)
            && due < start
        {
            return Err(CrayonError::validation_field(
                "due_date",
                "due_date must not precede start_date",
            ));
        }
        if self.status.is_side_state() {
            match &self.side_state_reason {
                Some(reason) => reason.validate_for(self.status)?,
                None => {
                    return Err(CrayonError::validation_field(
                        "side_state_reason",
                        format!("status '{}' requires a side-state reason", self.status),
                    ));
                }
            }
        } else if self.side_state_reason.is_some() {
            return Err(CrayonError::validation_field(
                "side_state_reason",
                "side_state_reason is only valid with a side-state status",
            ));
        }
        if self.status == WorkStatus::Done && self.completed_at.is_none() {
            return Err(CrayonError::validation_field(
                "completed_at",
                "done work item must record completed_at",
            ));
        }
        if self.status != WorkStatus::Done && self.completed_at.is_some() {
            return Err(CrayonError::validation_field(
                "completed_at",
                "completed_at is only valid when status is done",
            ));
        }
        let mut criteria_ids = BTreeSet::new();
        for criterion in &self.acceptance_criteria {
            if criterion.statement.trim().is_empty() {
                return Err(CrayonError::validation_field(
                    "acceptance_criteria",
                    "acceptance criterion statement must not be empty",
                ));
            }
            if !criteria_ids.insert(criterion.id.as_str()) {
                return Err(CrayonError::validation_field(
                    "acceptance_criteria",
                    format!("duplicate acceptance criterion id '{}'", criterion.id),
                ));
            }
        }
        let mut dod_ids = BTreeSet::new();
        for item in &self.definition_of_done {
            if item.statement.trim().is_empty() {
                return Err(CrayonError::validation_field(
                    "definition_of_done",
                    "definition-of-done statement must not be empty",
                ));
            }
            if !dod_ids.insert(item.id.as_str()) {
                return Err(CrayonError::validation_field(
                    "definition_of_done",
                    format!("duplicate definition-of-done id '{}'", item.id),
                ));
            }
        }
        for label in &self.labels {
            if label.trim().is_empty() {
                return Err(CrayonError::validation_field("labels", "label must not be empty"));
            }
        }
        Ok(())
    }

    /// Optimistic concurrency check (ETag-style). Returns `Conflict` on mismatch.
    pub fn check_version(&self, expected: u64) -> Result<(), CrayonError> {
        if self.version != expected {
            return Err(CrayonError::conflict(format!(
                "work item '{}' version mismatch: expected {expected}, actual {}",
                self.id, self.version
            )));
        }
        Ok(())
    }

    /// Bumps `version` and `updated_at` after a successful mutation.
    pub fn touch(&mut self, now: DateTime<Utc>) {
        self.version += 1;
        self.updated_at = now;
    }

    pub fn is_overdue(&self, now: DateTime<Utc>) -> bool {
        self.status.is_open() && self.due_date.is_some_and(|due| due < now)
    }

    pub fn acceptance_satisfied(&self) -> bool {
        !self.acceptance_criteria.is_empty()
            && self.acceptance_criteria.iter().all(|c| c.satisfied)
    }

    pub fn dod_satisfied(&self) -> bool {
        self.definition_of_done.iter().all(|d| d.satisfied)
    }

    /// Direct children must live in the same tenant as their parent.
    pub fn can_parent(&self, child: &WorkItem) -> Result<(), CrayonError> {
        if child.id == self.id {
            return Err(CrayonError::validation_field(
                "parent_id",
                "work item cannot be its own parent",
            ));
        }
        if !self.tenant().same_tenant(&child.tenant()) {
            return Err(CrayonError::authorization(
                "parent and child work items must belong to the same workspace",
            ));
        }
        if self.item_type == WorkItemType::Subtask {
            return Err(CrayonError::validation_field(
                "parent_id",
                "a subtask cannot have children",
            ));
        }
        if self.status.is_terminal() {
            return Err(CrayonError::conflict(format!(
                "cannot add a child to a '{}' work item",
                self.status
            )));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tenant() -> WorkspaceRef {
        WorkspaceRef::new("org_1", "ws_1")
    }

    fn item(title: &str) -> WorkItem {
        WorkItem::new(
            &tenant(),
            1,
            WorkItemType::Task,
            title,
            "usr_1",
            SourceReference::Manual,
            Utc::now(),
        )
    }

    #[test]
    fn new_item_starts_in_inbox_at_version_one_and_validates() {
        let wi = item("Write state machine");
        assert_eq!(wi.status, WorkStatus::Inbox);
        assert_eq!(wi.version, 1);
        assert_eq!(wi.priority, Priority::None);
        wi.validate().unwrap();
        assert_eq!(wi.human_key("CRAY"), "CRAY-1");
    }

    #[test]
    fn version_check_detects_stale_writes() {
        let mut wi = item("x");
        wi.check_version(1).unwrap();
        wi.touch(Utc::now());
        assert_eq!(wi.version, 2);
        let err = wi.check_version(1).unwrap_err();
        assert_eq!(err.error_class(), crayon_core::ErrorClass::Conflict);
    }

    #[test]
    fn subtask_requires_parent_and_cannot_parent_itself() {
        let mut sub = item("sub");
        sub.item_type = WorkItemType::Subtask;
        assert!(sub.validate().is_err());
        sub.parent_id = Some(sub.id.clone());
        assert!(sub.validate().is_err());
        sub.parent_id = Some(WorkItemId::new("wi_parent"));
        sub.validate().unwrap();
    }

    #[test]
    fn done_status_requires_completed_at_and_vice_versa() {
        let mut wi = item("x");
        wi.status = WorkStatus::Done;
        assert!(wi.validate().is_err());
        wi.completed_at = Some(Utc::now());
        wi.validate().unwrap();
        wi.status = WorkStatus::InProgress;
        assert!(wi.validate().is_err());
    }

    #[test]
    fn side_state_requires_matching_reason() {
        let mut wi = item("x");
        wi.status = WorkStatus::Blocked;
        assert!(wi.validate().is_err());
        wi.side_state_reason = Some(SideStateReason::Blocked {
            blocker_ids: vec![WorkItemId::new("wi_2").to_string()],
            note: "waiting on API".to_string(),
        });
        wi.validate().unwrap();
        // Mismatched reason kind is rejected.
        wi.status = WorkStatus::Waiting;
        assert!(wi.validate().is_err());
        // Reason on a main-line status is rejected.
        wi.status = WorkStatus::InProgress;
        assert!(wi.validate().is_err());
    }

    #[test]
    fn roundtrips_through_json_with_snake_case_enums() {
        let mut wi = item("json");
        wi.priority = Priority::Urgent;
        wi.estimate = Some(Estimate::TShirt(TShirtSize::L));
        wi.labels.insert("backend".to_string());
        let json = serde_json::to_string(&wi).unwrap();
        assert!(json.contains("\"item_type\":\"task\""));
        assert!(json.contains("\"priority\":\"urgent\""));
        assert!(json.contains("\"status\":\"inbox\""));
        assert!(json.contains("\"id\":\"wi_"), "id serializes transparently");
        let back: WorkItem = serde_json::from_str(&json).unwrap();
        assert_eq!(back, wi);
    }
}
