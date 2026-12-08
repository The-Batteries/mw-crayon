//! Durable workflow execution: idempotent per-node checkpoints, resume-from-crash,
//! and a bounded per-step retry budget.

use chrono::{DateTime, Utc};
use crayon_core::{CrayonError, CrayonResult};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use uuid::Uuid;

use crate::revision::WorkflowRevision;

/// Default number of attempts a single step gets before the run is marked Failed.
pub const DEFAULT_STEP_RETRY_BUDGET: u32 = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StepStatus {
    Pending,
    Completed,
    Failed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DurableRun {
    pub run_id: Uuid,
    pub workflow_id: String,
    pub revision: u32,
    pub completed_outputs: BTreeMap<String, serde_json::Value>,
    pub step_statuses: BTreeMap<String, StepStatus>,
    pub started_at: DateTime<Utc>,
    /// Remaining retry attempts per step (defaults to [`DEFAULT_STEP_RETRY_BUDGET`]).
    #[serde(default)]
    pub retry_budget: BTreeMap<String, u32>,
    #[serde(default)]
    pub updated_at: Option<DateTime<Utc>>,
}

impl DurableRun {
    pub fn start(rev: &WorkflowRevision) -> Self {
        let step_statuses = rev
            .nodes
            .iter()
            .map(|n| (n.id.clone(), StepStatus::Pending))
            .collect();
        let retry_budget = rev
            .nodes
            .iter()
            .map(|n| (n.id.clone(), DEFAULT_STEP_RETRY_BUDGET))
            .collect();
        Self {
            run_id: Uuid::new_v4(),
            workflow_id: rev.workflow_id.clone(),
            revision: rev.revision,
            completed_outputs: BTreeMap::new(),
            step_statuses,
            started_at: Utc::now(),
            retry_budget,
            updated_at: None,
        }
    }

    /// Rebuilds a run from a previously persisted checkpoint. The restored run continues
    /// exactly where it left off: completed steps are not re-executed and their outputs
    /// are preserved. Unknown/missing step entries are rejected or back-filled safely.
    pub fn resume(persisted: DurableRun) -> CrayonResult<Self> {
        if persisted.workflow_id.is_empty() || persisted.step_statuses.is_empty() {
            return Err(CrayonError::validation_field("run", "persisted run is missing state"));
        }
        let mut run = persisted;
        for node_id in run.step_statuses.keys() {
            run.retry_budget
                .entry(node_id.clone())
                .or_insert(DEFAULT_STEP_RETRY_BUDGET);
        }
        run.updated_at = Some(Utc::now());
        Ok(run)
    }

    /// Convenience: deserialize a JSON checkpoint and resume it (idempotent).
    pub fn resume_from_slice(bytes: &[u8]) -> CrayonResult<Self> {
        let run: DurableRun = serde_json::from_slice(bytes)
            .map_err(|e| CrayonError::validation_field("checkpoint", e.to_string()))?;
        Self::resume(run)
    }

    /// Idempotent checkpoint: recording an output for an already-completed step is a no-op
    /// (returns `false`) instead of corrupting the recorded result.
    pub fn checkpoint_node(&mut self, node_id: &str, output: serde_json::Value) -> CrayonResult<bool> {
        if !self.step_statuses.contains_key(node_id) {
            return Err(CrayonError::not_found("workflow_node", node_id));
        }
        if self.step_statuses.get(node_id) == Some(&StepStatus::Completed) {
            return Ok(false);
        }
        self.completed_outputs.insert(node_id.to_string(), output);
        self.step_statuses.insert(node_id.to_string(), StepStatus::Completed);
        self.updated_at = Some(Utc::now());
        Ok(true)
    }

    /// Records a failed attempt. Consumes one unit of the step's retry budget; when the
    /// budget is exhausted the step is permanently `Failed`.
    pub fn record_failure(&mut self, node_id: &str) -> CrayonResult<StepStatus> {
        if !self.step_statuses.contains_key(node_id) {
            return Err(CrayonError::not_found("workflow_node", node_id));
        }
        let left = self
            .retry_budget
            .entry(node_id.to_string())
            .or_insert(DEFAULT_STEP_RETRY_BUDGET);
        let status = if *left <= 1 {
            *left = 0;
            StepStatus::Failed
        } else {
            *left -= 1;
            StepStatus::Pending
        };
        self.step_statuses.insert(node_id.to_string(), status);
        self.updated_at = Some(Utc::now());
        Ok(status)
    }

    /// Remaining attempts for a step (0 when exhausted).
    pub fn remaining_retries(&self, node_id: &str) -> u32 {
        self.retry_budget.get(node_id).copied().unwrap_or(0)
    }

    pub fn is_failed(&self) -> bool {
        self.step_statuses.values().any(|st| *st == StepStatus::Failed)
    }

    pub fn is_complete(&self) -> bool {
        !self.step_statuses.is_empty()
            && self.step_statuses.values().all(|st| *st == StepStatus::Completed)
    }

    pub fn pending_nodes(&self) -> Vec<&str> {
        self.step_statuses
            .iter()
            .filter_map(|(k, &st)| if st == StepStatus::Pending { Some(k.as_str()) } else { None })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retry_budget_exhaustion_marks_failed() {
        let rev = WorkflowRevision {
            workflow_id: "wf".into(),
            revision: 1,
            nodes: vec![crate::graph::WorkflowNode {
                id: "a".into(),
                kind: crate::graph::NodeKind::Trigger,
            }],
            edges: vec![],
            published_sha256: "x".into(),
            published_at: None,
        };
        let mut run = DurableRun::start(&rev);
        assert_eq!(run.remaining_retries("a"), DEFAULT_STEP_RETRY_BUDGET);
        assert_eq!(run.record_failure("a").unwrap(), StepStatus::Pending);
        assert_eq!(run.record_failure("a").unwrap(), StepStatus::Pending);
        assert_eq!(run.record_failure("a").unwrap(), StepStatus::Failed);
        assert!(run.is_failed());
        assert_eq!(run.remaining_retries("a"), 0);
    }
}
