//! Immutable workflow DAG shape: node/edge types and Kahn topological validation.

use crayon_core::{CrayonError, CrayonResult};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

use crate::ssrf::validate_outbound_url;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NodeKind {
    Trigger,
    HttpRequest { url: String },
    Transform,
    AgentStep,
    ApprovalGate,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkflowNode {
    pub id: String,
    pub kind: NodeKind,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkflowEdge {
    pub from: String,
    pub to: String,
}

/// Validates node ids (unique, SSRF-safe HTTP URLs) and edge endpoints (no self-loops,
/// no dangling references), then runs Kahn's algorithm to reject cyclic DAGs.
///
/// Returns the validated node id set on success.
pub(crate) fn validate_dag(
    nodes: &[WorkflowNode],
    edges: &[WorkflowEdge],
) -> CrayonResult<BTreeSet<String>> {
    if nodes.is_empty() {
        return Err(CrayonError::validation_field("nodes", "workflow must have >= 1 node"));
    }
    let mut ids = BTreeSet::new();
    for node in nodes {
        if !ids.insert(node.id.clone()) {
            return Err(CrayonError::conflict(format!("duplicate node id `{}`", node.id)));
        }
        if let NodeKind::HttpRequest { url } = &node.kind {
            validate_outbound_url(url)?;
        }
    }

    let mut in_deg: BTreeMap<String, usize> = ids.iter().map(|id| (id.clone(), 0)).collect();
    let mut adj: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for edge in edges {
        if !ids.contains(&edge.from) || !ids.contains(&edge.to) {
            return Err(CrayonError::validation_field(
                "edges",
                format!("edge references unknown node `{}` -> `{}`", edge.from, edge.to),
            ));
        }
        if edge.from == edge.to {
            return Err(CrayonError::conflict("self-loop edge rejected"));
        }
        adj.entry(edge.from.clone()).or_default().push(edge.to.clone());
        if let Some(d) = in_deg.get_mut(&edge.to) {
            *d += 1;
        }
    }

    let mut q: VecDeque<String> = in_deg
        .iter()
        .filter_map(|(k, &v)| if v == 0 { Some(k.clone()) } else { None })
        .collect();
    let mut visited = 0usize;
    while let Some(cur) = q.pop_front() {
        visited += 1;
        if let Some(nexts) = adj.get(&cur) {
            for nxt in nexts {
                if let Some(d) = in_deg.get_mut(nxt) {
                    *d -= 1;
                    if *d == 0 {
                        q.push_back(nxt.clone());
                    }
                }
            }
        }
    }
    if visited != ids.len() {
        return Err(CrayonError::conflict("cyclic workflow DAG rejected"));
    }
    Ok(ids)
}
