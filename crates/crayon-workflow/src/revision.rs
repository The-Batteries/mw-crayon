//! Frozen (immutable) workflow revisions, content-addressed by SHA-256.

use chrono::{DateTime, Utc};
use crayon_core::{CrayonError, CrayonResult};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::graph::{validate_dag, WorkflowEdge, WorkflowNode};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkflowRevision {
    pub workflow_id: String,
    pub revision: u32,
    pub nodes: Vec<WorkflowNode>,
    pub edges: Vec<WorkflowEdge>,
    pub published_sha256: String,
    #[serde(default)]
    pub published_at: Option<DateTime<Utc>>,
}

/// Validates and freezes an immutable workflow DAG revision.
pub fn freeze_revision(
    workflow_id: &str,
    revision: u32,
    nodes: Vec<WorkflowNode>,
    edges: Vec<WorkflowEdge>,
) -> CrayonResult<WorkflowRevision> {
    validate_dag(&nodes, &edges)?;

    let payload = serde_json::to_vec(&(&nodes, &edges))
        .map_err(|e| CrayonError::TransientInternal { message: e.to_string() })?;
    let mut hasher = Sha256::new();
    hasher.update(payload);

    Ok(WorkflowRevision {
        workflow_id: workflow_id.to_string(),
        revision,
        nodes,
        edges,
        published_sha256: hex::encode(hasher.finalize()),
        published_at: Some(Utc::now()),
    })
}
