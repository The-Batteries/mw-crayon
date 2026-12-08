//! CRAYON Workflow Studio & Durable Runtime (M11):
//! Immutable DAG workflow revisions, Kahn cycle validation,
//! SSRF-hardened outbound URL policy, and resumable per-node step checkpoints.
//!
//! The crate is split into focused modules, with the public surface kept stable for
//! `apps/worker` compatibility:
//! - [`graph`] — DAG node/edge types and cycle validation
//! - [`revision`] — immutable, content-addressed revisions ([`freeze_revision`])
//! - [`ssrf`] — outbound URL policy ([`validate_outbound_url`], [`is_private_or_reserved_ip`])
//! - [`executor`] — durable runs, idempotent checkpoints, retry budget ([`DurableRun`], [`StepStatus`])
//! - [`approval`] — human approval gate with signed, single-use resume tokens

pub mod approval;
pub mod executor;
pub mod graph;
pub mod revision;
pub mod ssrf;

// --- graph: DAG shape -----------------------------------------------------
pub use graph::{NodeKind, WorkflowEdge, WorkflowNode};

// --- revision: frozen revisions -------------------------------------------
pub use revision::{freeze_revision, WorkflowRevision};

// --- ssrf: outbound URL policy ---------------------------------------------
pub use ssrf::{is_private_or_reserved_ip, validate_outbound_url};

// --- executor: durable execution ------------------------------------------
pub use executor::{DurableRun, StepStatus, DEFAULT_STEP_RETRY_BUDGET};

// --- approval: human gates + resume tokens ---------------------------------
pub use approval::{
    issue_resume_token, redeem_resume_token, ApprovalDecision, ApprovalRecord, ApprovalResumeToken,
};

/// Name of this crate, used by `apps/worker` for registry/report labels.
pub fn crate_name() -> &'static str {
    "crayon-workflow"
}
