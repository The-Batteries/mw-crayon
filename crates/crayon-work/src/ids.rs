use std::fmt;

use serde::{Deserialize, Serialize};

use crayon_core::CrayonError;

macro_rules! string_id {
    ($name:ident, $prefix:literal, $doc:literal) => {
        #[doc = $doc]
        #[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
        #[serde(transparent)]
        pub struct $name(pub String);

        impl $name {
            pub const PREFIX: &'static str = $prefix;

            pub fn new(id: impl Into<String>) -> Self {
                Self(id.into())
            }

            pub fn generate() -> Self {
                Self(format!(
                    "{}_{}",
                    $prefix,
                    uuid::Uuid::new_v4().simple()
                ))
            }

            pub fn as_str(&self) -> &str {
                &self.0
            }

            /// Rejects empty/whitespace-only identifiers. Accepts any opaque
            /// string so externally supplied IDs round-trip unchanged.
            pub fn validate(&self) -> Result<(), CrayonError> {
                if self.0.trim().is_empty() {
                    return Err(crayon_core::CrayonError::validation_field(
                        stringify!($name),
                        "identifier must not be empty",
                    ));
                }
                Ok(())
            }

            pub fn into_inner(self) -> String {
                self.0
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(&self.0)
            }
        }

        impl From<String> for $name {
            fn from(value: String) -> Self {
                Self(value)
            }
        }

        impl From<&str> for $name {
            fn from(value: &str) -> Self {
                Self(value.to_string())
            }
        }

        impl AsRef<str> for $name {
            fn as_ref(&self) -> &str {
                &self.0
            }
        }

        impl PartialEq<str> for $name {
            fn eq(&self, other: &str) -> bool {
                self.0 == other
            }
        }

        impl PartialEq<&str> for $name {
            fn eq(&self, other: &&str) -> bool {
                self.0 == *other
            }
        }
    };
}

string_id!(WorkspaceId, "ws", "Workspace identifier (owned by crayon-core identity).");
string_id!(OrganizationId, "org", "Organization identifier (tenant boundary).");
string_id!(TeamId, "team", "Team identifier (owned by crayon-core identity).");
string_id!(GoalId, "goal", "Goal identifier.");
string_id!(KeyResultId, "kr", "Key result identifier.");
string_id!(InitiativeId, "init", "Initiative identifier.");
string_id!(ProjectId, "prj", "Project identifier.");
string_id!(MilestoneId, "ms", "Milestone identifier.");
string_id!(CycleId, "cyc", "Cycle (sprint) identifier.");
string_id!(WorkItemId, "wi", "Canonical work item identifier.");
string_id!(DependencyId, "dep", "Dependency edge identifier.");
string_id!(AssignmentId, "asg", "Assignment identifier.");
string_id!(LeaseId, "lease", "Work lease identifier.");
string_id!(ReviewId, "rev", "Review verdict identifier.");
string_id!(ApprovalId, "apr", "Approval record identifier.");
string_id!(LabelId, "lbl", "Label identifier.");
string_id!(RepositoryLinkId, "repo", "Repository link identifier.");
string_id!(PullRequestLinkId, "pr", "Pull request link identifier.");
string_id!(ExecutionLinkId, "exec", "Execution link identifier.");
string_id!(ActorId, "actor", "Acting identity (user, agent, service, worker).");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_generate_with_prefix_serialize_transparent_and_roundtrip() {
        let id = WorkItemId::generate();
        assert!(id.as_str().starts_with("wi_"));
        let json = serde_json::to_string(&id).unwrap();
        assert_eq!(json, format!("\"{}\"", id.as_str()));
        let back: WorkItemId = serde_json::from_str(&json).unwrap();
        assert_eq!(back, id);
        assert_eq!(id.to_string(), id.as_str());
        assert!(id.validate().is_ok());
        assert!(WorkItemId::new("   ").validate().is_err());
    }

    #[test]
    fn id_prefixes_are_unique_per_type() {
        let prefixes = [
            WorkspaceId::PREFIX,
            OrganizationId::PREFIX,
            TeamId::PREFIX,
            GoalId::PREFIX,
            KeyResultId::PREFIX,
            InitiativeId::PREFIX,
            ProjectId::PREFIX,
            MilestoneId::PREFIX,
            CycleId::PREFIX,
            WorkItemId::PREFIX,
            DependencyId::PREFIX,
            AssignmentId::PREFIX,
            LeaseId::PREFIX,
            ReviewId::PREFIX,
            ApprovalId::PREFIX,
            LabelId::PREFIX,
            RepositoryLinkId::PREFIX,
            PullRequestLinkId::PREFIX,
            ExecutionLinkId::PREFIX,
            ActorId::PREFIX,
        ];
        let mut sorted = prefixes.to_vec();
        sorted.sort();
        sorted.dedup();
        assert_eq!(sorted.len(), prefixes.len());
    }
}
