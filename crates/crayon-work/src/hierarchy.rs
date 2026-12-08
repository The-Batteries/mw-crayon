use std::collections::BTreeSet;

use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};

use crayon_core::CrayonError;

use crate::ids::{
    CycleId, GoalId, InitiativeId, KeyResultId, MilestoneId, OrganizationId, ProjectId, TeamId,
    WorkspaceId,
};

/// Reference to the `crayon-core` workspace that owns work-domain records.
/// Identity/lifecycle live in `crayon-core`; the work domain only stores the
/// binding so every record is tenant-scoped.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkspaceRef {
    pub organization_id: OrganizationId,
    pub workspace_id: WorkspaceId,
}

impl WorkspaceRef {
    pub fn new(organization_id: impl Into<OrganizationId>, workspace_id: impl Into<WorkspaceId>) -> Self {
        Self {
            organization_id: organization_id.into(),
            workspace_id: workspace_id.into(),
        }
    }

    pub fn validate(&self) -> Result<(), CrayonError> {
        self.organization_id.validate()?;
        self.workspace_id.validate()?;
        Ok(())
    }

    pub fn same_tenant(&self, other: &Self) -> bool {
        self.organization_id == other.organization_id && self.workspace_id == other.workspace_id
    }
}

/// Reference to a `crayon-core` team. Team queues are a valid assignment target.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TeamRef {
    pub workspace_id: WorkspaceId,
    pub team_id: TeamId,
}

impl TeamRef {
    pub fn new(workspace_id: impl Into<WorkspaceId>, team_id: impl Into<TeamId>) -> Self {
        Self {
            workspace_id: workspace_id.into(),
            team_id: team_id.into(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GoalStatus {
    Draft,
    Active,
    OnTrack,
    AtRisk,
    OffTrack,
    Achieved,
    Abandoned,
}

impl GoalStatus {
    pub const fn is_open(self) -> bool {
        !matches!(self, Self::Achieved | Self::Abandoned)
    }
}

/// Measurable outcome owned by a goal. Progress is a fixed-point percentage in
/// basis points (0..=10_000) so no floating point is used.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeyResult {
    pub id: KeyResultId,
    pub goal_id: GoalId,
    pub title: String,
    pub description: Option<String>,
    pub target_value: Option<String>,
    pub current_value: Option<String>,
    pub unit: Option<String>,
    pub progress_bp: u32,
    pub owner_id: Option<String>,
    pub due_date: Option<NaiveDate>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl KeyResult {
    pub fn validate(&self) -> Result<(), CrayonError> {
        self.id.validate()?;
        self.goal_id.validate()?;
        if self.title.trim().is_empty() {
            return Err(CrayonError::validation_field("title", "key result title must not be empty"));
        }
        if self.progress_bp > 10_000 {
            return Err(CrayonError::validation_field(
                "progress_bp",
                "progress must be <= 10000 basis points",
            ));
        }
        Ok(())
    }

    pub fn set_progress_bp(&mut self, progress_bp: u32, now: DateTime<Utc>) -> Result<(), CrayonError> {
        if progress_bp > 10_000 {
            return Err(CrayonError::validation_field(
                "progress_bp",
                "progress must be <= 10000 basis points",
            ));
        }
        self.progress_bp = progress_bp;
        self.updated_at = now;
        Ok(())
    }

    pub fn is_achieved(&self) -> bool {
        self.progress_bp >= 10_000
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Goal {
    pub id: GoalId,
    pub organization_id: OrganizationId,
    pub workspace_id: WorkspaceId,
    pub team_id: Option<TeamId>,
    pub title: String,
    pub description: Option<String>,
    pub status: GoalStatus,
    pub owner_id: Option<String>,
    pub period_start: Option<NaiveDate>,
    pub period_end: Option<NaiveDate>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Goal {
    pub fn validate(&self) -> Result<(), CrayonError> {
        self.id.validate()?;
        self.organization_id.validate()?;
        self.workspace_id.validate()?;
        if self.title.trim().is_empty() {
            return Err(CrayonError::validation_field("title", "goal title must not be empty"));
        }
        if let (Some(start), Some(end)) = (self.period_start, self.period_end)
            && end < start
        {
            return Err(CrayonError::validation_field(
                "period_end",
                "goal period_end must not precede period_start",
            ));
        }
        Ok(())
    }

    /// Goal progress is the mean of its key results (0 when it has none).
    pub fn progress_bp<'a>(&self, key_results: impl IntoIterator<Item = &'a KeyResult>) -> u32 {
        let mut sum: u64 = 0;
        let mut count: u64 = 0;
        for kr in key_results {
            if kr.goal_id == self.id {
                sum += u64::from(kr.progress_bp);
                count += 1;
            }
        }
        if count == 0 {
            return 0;
        }
        u32::try_from(sum / count).unwrap_or(u32::MAX)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InitiativeStatus {
    Proposed,
    Active,
    OnHold,
    Completed,
    Cancelled,
}

/// Cross-project body of work that advances one or more goals.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Initiative {
    pub id: InitiativeId,
    pub organization_id: OrganizationId,
    pub workspace_id: WorkspaceId,
    pub title: String,
    pub description: Option<String>,
    pub status: InitiativeStatus,
    pub goal_ids: BTreeSet<GoalId>,
    pub owner_id: Option<String>,
    pub target_date: Option<NaiveDate>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Initiative {
    pub fn validate(&self) -> Result<(), CrayonError> {
        self.id.validate()?;
        self.organization_id.validate()?;
        self.workspace_id.validate()?;
        if self.title.trim().is_empty() {
            return Err(CrayonError::validation_field(
                "title",
                "initiative title must not be empty",
            ));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProjectStatus {
    Draft,
    Active,
    OnHold,
    Completed,
    Archived,
    Cancelled,
}

impl ProjectStatus {
    pub const fn accepts_new_work(self) -> bool {
        matches!(self, Self::Draft | Self::Active)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Project {
    pub id: ProjectId,
    pub organization_id: OrganizationId,
    pub workspace_id: WorkspaceId,
    pub team_id: Option<TeamId>,
    pub initiative_id: Option<InitiativeId>,
    pub goal_ids: BTreeSet<GoalId>,
    /// Short uppercase key used for human-readable item keys (e.g. `CRAY-12`).
    pub key: String,
    pub name: String,
    pub description: Option<String>,
    pub status: ProjectStatus,
    pub lead_id: Option<String>,
    pub member_ids: BTreeSet<String>,
    pub start_date: Option<NaiveDate>,
    pub target_date: Option<NaiveDate>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Project {
    pub fn validate(&self) -> Result<(), CrayonError> {
        self.id.validate()?;
        self.organization_id.validate()?;
        self.workspace_id.validate()?;
        if self.name.trim().is_empty() {
            return Err(CrayonError::validation_field("name", "project name must not be empty"));
        }
        let key_ok = (2..=10).contains(&self.key.len())
            && self.key.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
            && self.key.starts_with(|c: char| c.is_ascii_uppercase());
        if !key_ok {
            return Err(CrayonError::validation_field(
                "key",
                "project key must be 2-10 uppercase ASCII letters/digits starting with a letter",
            ));
        }
        if let (Some(start), Some(end)) = (self.start_date, self.target_date)
            && end < start
        {
            return Err(CrayonError::validation_field(
                "target_date",
                "project target_date must not precede start_date",
            ));
        }
        Ok(())
    }

    pub fn is_member(&self, actor_id: &str) -> bool {
        self.lead_id.as_deref() == Some(actor_id) || self.member_ids.contains(actor_id)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MilestoneStatus {
    Planned,
    InProgress,
    Completed,
    Missed,
    Cancelled,
}

/// Dated delivery checkpoint inside a project.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Milestone {
    pub id: MilestoneId,
    pub organization_id: OrganizationId,
    pub workspace_id: WorkspaceId,
    pub project_id: ProjectId,
    pub name: String,
    pub description: Option<String>,
    pub status: MilestoneStatus,
    pub target_date: Option<NaiveDate>,
    pub completed_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Milestone {
    pub fn validate(&self) -> Result<(), CrayonError> {
        self.id.validate()?;
        self.organization_id.validate()?;
        self.workspace_id.validate()?;
        self.project_id.validate()?;
        if self.name.trim().is_empty() {
            return Err(CrayonError::validation_field("name", "milestone name must not be empty"));
        }
        if self.status == MilestoneStatus::Completed && self.completed_at.is_none() {
            return Err(CrayonError::validation_field(
                "completed_at",
                "completed milestone must record completed_at",
            ));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CycleStatus {
    Upcoming,
    Active,
    Completed,
    Closed,
}

/// Time-boxed iteration (sprint) inside a project.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cycle {
    pub id: CycleId,
    pub organization_id: OrganizationId,
    pub workspace_id: WorkspaceId,
    pub project_id: ProjectId,
    pub name: String,
    pub status: CycleStatus,
    pub start_date: NaiveDate,
    pub end_date: NaiveDate,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Cycle {
    pub fn validate(&self) -> Result<(), CrayonError> {
        self.id.validate()?;
        self.project_id.validate()?;
        self.workspace_id.validate()?;
        if self.name.trim().is_empty() {
            return Err(CrayonError::validation_field("name", "cycle name must not be empty"));
        }
        if self.end_date < self.start_date {
            return Err(CrayonError::validation_field(
                "end_date",
                "cycle end_date must not precede start_date",
            ));
        }
        Ok(())
    }

    pub fn contains(&self, date: NaiveDate) -> bool {
        self.start_date <= date && date <= self.end_date
    }

    /// Two cycles of the same project must not overlap in time.
    pub fn overlaps(&self, other: &Cycle) -> bool {
        self.project_id == other.project_id
            && self.id != other.id
            && self.start_date <= other.end_date
            && other.start_date <= self.end_date
    }

    pub fn duration_days(&self) -> i64 {
        (self.end_date - self.start_date).num_days() + 1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn now() -> DateTime<Utc> {
        Utc::now()
    }

    fn project(key: &str) -> Project {
        let ts = now();
        Project {
            id: ProjectId::new("prj_1"),
            organization_id: OrganizationId::new("org_1"),
            workspace_id: WorkspaceId::new("ws_1"),
            team_id: None,
            initiative_id: None,
            goal_ids: BTreeSet::new(),
            key: key.to_string(),
            name: "Kernel".to_string(),
            description: None,
            status: ProjectStatus::Active,
            lead_id: None,
            member_ids: BTreeSet::new(),
            start_date: None,
            target_date: None,
            created_at: ts,
            updated_at: ts,
        }
    }

    #[test]
    fn project_key_validation() {
        assert!(project("CRAY").validate().is_ok());
        assert!(project("M9X").validate().is_ok());
        assert!(project("9CRAY").validate().is_err());
        assert!(project("c").validate().is_err());
        assert!(project("cray").validate().is_err());
        assert!(project("WAY-TOO-LONG-KEY").validate().is_err());
    }

    #[test]
    fn cycle_overlap_only_within_same_project() {
        let d = |y, m, day| NaiveDate::from_ymd_opt(y, m, day).unwrap();
        let ts = now();
        let a = Cycle {
            id: CycleId::new("cyc_a"),
            organization_id: OrganizationId::new("org_1"),
            workspace_id: WorkspaceId::new("ws_1"),
            project_id: ProjectId::new("prj_1"),
            name: "S1".to_string(),
            status: CycleStatus::Active,
            start_date: d(2026, 1, 1),
            end_date: d(2026, 1, 14),
            created_at: ts,
            updated_at: ts,
        };
        let mut b = a.clone();
        b.id = CycleId::new("cyc_b");
        b.start_date = d(2026, 1, 14);
        b.end_date = d(2026, 1, 28);
        assert!(a.overlaps(&b), "touching boundary days overlap");

        b.project_id = ProjectId::new("prj_2");
        assert!(!a.overlaps(&b), "different project never overlaps");

        b.project_id = ProjectId::new("prj_1");
        b.start_date = d(2026, 1, 15);
        assert!(!a.overlaps(&b));
        assert_eq!(a.duration_days(), 14);
        assert!(a.validate().is_ok());
        b.end_date = d(2026, 1, 1);
        assert!(b.validate().is_err());
    }

    #[test]
    fn goal_progress_is_mean_of_key_results_in_basis_points() {
        let ts = now();
        let goal = Goal {
            id: GoalId::new("goal_1"),
            organization_id: OrganizationId::new("org_1"),
            workspace_id: WorkspaceId::new("ws_1"),
            team_id: None,
            title: "Ship M09".to_string(),
            description: None,
            status: GoalStatus::Active,
            owner_id: None,
            period_start: None,
            period_end: None,
            created_at: ts,
            updated_at: ts,
        };
        let kr = |id: &str, bp: u32| KeyResult {
            id: KeyResultId::new(id),
            goal_id: GoalId::new("goal_1"),
            title: id.to_string(),
            description: None,
            target_value: None,
            current_value: None,
            unit: None,
            progress_bp: bp,
            owner_id: None,
            due_date: None,
            created_at: ts,
            updated_at: ts,
        };
        assert_eq!(goal.progress_bp([]), 0);
        assert_eq!(goal.progress_bp([&kr("kr_1", 10_000), &kr("kr_2", 5_000)]), 7_500);
        // Key results of other goals are ignored.
        let mut foreign = kr("kr_3", 0);
        foreign.goal_id = GoalId::new("goal_other");
        assert_eq!(goal.progress_bp([&foreign]), 0);
        let mut over = kr("kr_4", 0);
        assert!(over.set_progress_bp(10_001, ts).is_err());
        over.progress_bp = 10_001;
        assert!(over.validate().is_err());
    }
}
