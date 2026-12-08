use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

use crayon_core::CrayonError;

/// Canonical work-item state machine (BLUEPRINT §12.4).
///
/// Main line: `Inbox -> Backlog -> Planned -> Ready -> Assigned -> InProgress ->
/// Review -> ApprovalRequired -> Done`. Side states: `Blocked`, `Waiting`,
/// `Cancelled`, `Rejected`, `Deferred`.
///
/// This is *work* status only. It is deliberately separate from any linked
/// `AgentRun`/`WorkflowRun` execution status (see [`crate::execution`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WorkStatus {
    Inbox,
    Backlog,
    Planned,
    Ready,
    Assigned,
    InProgress,
    Review,
    ApprovalRequired,
    Done,
    Blocked,
    Waiting,
    Cancelled,
    Rejected,
    Deferred,
}

impl WorkStatus {
    pub const ALL: [WorkStatus; 14] = [
        WorkStatus::Inbox,
        WorkStatus::Backlog,
        WorkStatus::Planned,
        WorkStatus::Ready,
        WorkStatus::Assigned,
        WorkStatus::InProgress,
        WorkStatus::Review,
        WorkStatus::ApprovalRequired,
        WorkStatus::Done,
        WorkStatus::Blocked,
        WorkStatus::Waiting,
        WorkStatus::Cancelled,
        WorkStatus::Rejected,
        WorkStatus::Deferred,
    ];

    /// Main-line states in flow order.
    pub const MAIN_LINE: [WorkStatus; 9] = [
        WorkStatus::Inbox,
        WorkStatus::Backlog,
        WorkStatus::Planned,
        WorkStatus::Ready,
        WorkStatus::Assigned,
        WorkStatus::InProgress,
        WorkStatus::Review,
        WorkStatus::ApprovalRequired,
        WorkStatus::Done,
    ];

    pub const SIDE_STATES: [WorkStatus; 5] = [
        WorkStatus::Blocked,
        WorkStatus::Waiting,
        WorkStatus::Cancelled,
        WorkStatus::Rejected,
        WorkStatus::Deferred,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Inbox => "inbox",
            Self::Backlog => "backlog",
            Self::Planned => "planned",
            Self::Ready => "ready",
            Self::Assigned => "assigned",
            Self::InProgress => "in_progress",
            Self::Review => "review",
            Self::ApprovalRequired => "approval_required",
            Self::Done => "done",
            Self::Blocked => "blocked",
            Self::Waiting => "waiting",
            Self::Cancelled => "cancelled",
            Self::Rejected => "rejected",
            Self::Deferred => "deferred",
        }
    }

    /// Terminal states: no transition leaves them (except documented reopen paths
    /// defined in [`crate::state_machine`]).
    pub const fn is_terminal(self) -> bool {
        matches!(self, Self::Done | Self::Cancelled | Self::Rejected)
    }

    /// States in which somebody is expected to be actively executing the work.
    pub const fn is_active_execution(self) -> bool {
        matches!(self, Self::InProgress | Self::Review)
    }

    /// States that count as "open" (not finished, not abandoned).
    pub const fn is_open(self) -> bool {
        !matches!(self, Self::Done | Self::Cancelled | Self::Rejected)
    }

    pub const fn is_side_state(self) -> bool {
        matches!(
            self,
            Self::Blocked | Self::Waiting | Self::Cancelled | Self::Rejected | Self::Deferred
        )
    }
}

impl fmt::Display for WorkStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for WorkStatus {
    type Err = CrayonError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim() {
            "inbox" => Ok(Self::Inbox),
            "backlog" => Ok(Self::Backlog),
            "planned" => Ok(Self::Planned),
            "ready" => Ok(Self::Ready),
            "assigned" => Ok(Self::Assigned),
            "in_progress" => Ok(Self::InProgress),
            "review" => Ok(Self::Review),
            "approval_required" => Ok(Self::ApprovalRequired),
            "done" => Ok(Self::Done),
            "blocked" => Ok(Self::Blocked),
            "waiting" => Ok(Self::Waiting),
            "cancelled" => Ok(Self::Cancelled),
            "rejected" => Ok(Self::Rejected),
            "deferred" => Ok(Self::Deferred),
            other => Err(CrayonError::validation_field(
                "status",
                format!("unknown work status '{other}'"),
            )),
        }
    }
}

/// Why a work item sits in a side state. Cleared when the item resumes to a
/// main-line state.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "kind")]
pub enum SideStateReason {
    Blocked { blocker_ids: Vec<String>, note: String },
    Waiting { on: String, note: String },
    Cancelled { reason: String },
    Rejected { reason: String },
    Deferred { until: Option<chrono::DateTime<chrono::Utc>>, reason: String },
}

impl SideStateReason {
    pub fn validate_for(&self, status: WorkStatus) -> Result<(), CrayonError> {
        let ok = matches!(
            (self, status),
            (Self::Blocked { .. }, WorkStatus::Blocked)
                | (Self::Waiting { .. }, WorkStatus::Waiting)
                | (Self::Cancelled { .. }, WorkStatus::Cancelled)
                | (Self::Rejected { .. }, WorkStatus::Rejected)
                | (Self::Deferred { .. }, WorkStatus::Deferred)
        );
        if ok {
            Ok(())
        } else {
            Err(CrayonError::validation_field(
                "side_state_reason",
                format!("reason kind does not match side state '{status}'"),
            ))
        }
    }
}
