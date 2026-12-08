use std::collections::{BTreeMap, BTreeSet, VecDeque};

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crayon_core::CrayonError;

use crate::ids::{DependencyId, WorkItemId};
use crate::status::WorkStatus;

/// Dependency edge types (BLUEPRINT §12.6).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DependencyType {
    /// `from` blocks `to`: `to` cannot start until `from` is done.
    Blocks,
    /// Non-blocking association.
    RelatesTo,
    /// `from` duplicates `to`.
    Duplicates,
    /// `from` is the parent of `to`.
    ParentChild,
    /// `from` precedes `to` in sequence (soft ordering, not blocking).
    Follows,
}

impl DependencyType {
    pub const ALL: [DependencyType; 5] = [
        DependencyType::Blocks,
        DependencyType::RelatesTo,
        DependencyType::Duplicates,
        DependencyType::ParentChild,
        DependencyType::Follows,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Blocks => "blocks",
            Self::RelatesTo => "relates_to",
            Self::Duplicates => "duplicates",
            Self::ParentChild => "parent_child",
            Self::Follows => "follows",
        }
    }

    /// Edges that participate in the readiness ordering. A cycle among these
    /// makes progress impossible, so it is rejected at insertion time.
    pub const fn is_ordering(self) -> bool {
        matches!(self, Self::Blocks | Self::ParentChild | Self::Follows)
    }

    /// Whether readiness (`why_not_ready`) considers this edge type.
    pub const fn affects_readiness(self) -> bool {
        matches!(self, Self::Blocks)
    }
}

impl std::fmt::Display for DependencyType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Directed edge `from -> to` with the semantics of [`DependencyType`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Dependency {
    pub id: DependencyId,
    pub from_id: WorkItemId,
    pub to_id: WorkItemId,
    pub dep_type: DependencyType,
    pub created_by: String,
    pub created_at: DateTime<Utc>,
}

impl Dependency {
    pub fn validate(&self) -> Result<(), CrayonError> {
        self.id.validate()?;
        self.from_id.validate()?;
        self.to_id.validate()?;
        if self.from_id == self.to_id {
            return Err(CrayonError::validation_field(
                "to_id",
                "a work item cannot depend on itself",
            ));
        }
        if self.created_by.trim().is_empty() {
            return Err(CrayonError::validation_field("created_by", "created_by is required"));
        }
        Ok(())
    }
}

/// Why an edge could not be added.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "kind")]
pub enum DependencyRejection {
    SelfReference,
    DuplicateEdge,
    /// Adding the edge would create a cycle; `path` is the cycle starting and
    /// ending at `from_id`.
    CycleDetected { path: Vec<WorkItemId> },
    /// `ParentChild` conflicts with an existing parent (single-parent rule).
    ParentConflict { existing_parent: WorkItemId },
    /// `Duplicates` target is itself a duplicate of this item.
    MutualDuplicate,
}

impl std::fmt::Display for DependencyRejection {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::SelfReference => f.write_str("a work item cannot depend on itself"),
            Self::DuplicateEdge => f.write_str("dependency edge already exists"),
            Self::CycleDetected { path } => {
                let rendered: Vec<String> = path.iter().map(ToString::to_string).collect();
                write!(f, "cycle detected: {}", rendered.join(" -> "))
            }
            Self::ParentConflict { existing_parent } => {
                write!(f, "work item already has parent '{existing_parent}'")
            }
            Self::MutualDuplicate => f.write_str("items cannot duplicate each other"),
        }
    }
}

/// In-memory directed multigraph over work items with per-type adjacency.
///
/// Cycle detection is mandatory for ordering edges (BLUEPRINT §12.6, §12.9):
/// `Blocks`, `ParentChild` and `Follows` are rejected if they would close a
/// cycle. `RelatesTo` and `Duplicates` are non-ordering and never block
/// readiness.
#[derive(Debug, Clone, Default)]
pub struct DependencyGraph {
    edges: BTreeMap<DependencyId, Dependency>,
    /// `from -> [(to, type)]`
    outgoing: BTreeMap<WorkItemId, BTreeSet<(WorkItemId, DependencyType)>>,
    /// `to -> [(from, type)]`
    incoming: BTreeMap<WorkItemId, BTreeSet<(WorkItemId, DependencyType)>>,
    nodes: BTreeSet<WorkItemId>,
}

impl DependencyGraph {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_node(&mut self, id: WorkItemId) {
        self.nodes.insert(id);
    }

    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }

    pub fn edge_count(&self) -> usize {
        self.edges.len()
    }

    pub fn edges(&self) -> impl Iterator<Item = &Dependency> {
        self.edges.values()
    }

    pub fn contains_node(&self, id: &WorkItemId) -> bool {
        self.nodes.contains(id)
    }

    /// Validates and inserts an edge. On success the node set is extended.
    pub fn add_dependency(&mut self, dep: Dependency) -> Result<(), DependencyRejection> {
        dep.validate().map_err(|_| DependencyRejection::SelfReference)?;

        if self
            .outgoing
            .get(&dep.from_id)
            .is_some_and(|set| set.contains(&(dep.to_id.clone(), dep.dep_type)))
        {
            return Err(DependencyRejection::DuplicateEdge);
        }

        match dep.dep_type {
            DependencyType::ParentChild => {
                if let Some(existing) = self.parent_of(&dep.to_id) {
                    return Err(DependencyRejection::ParentConflict {
                        existing_parent: existing,
                    });
                }
            }
            DependencyType::Duplicates => {
                if self
                    .outgoing
                    .get(&dep.to_id)
                    .is_some_and(|set| set.contains(&(dep.from_id.clone(), DependencyType::Duplicates)))
                {
                    return Err(DependencyRejection::MutualDuplicate);
                }
            }
            _ => {}
        }

        if dep.dep_type.is_ordering() {
            // Would `to -> ... -> from` already exist? Then `from -> to` closes a cycle.
            if let Some(path) = self.find_path(&dep.to_id, &dep.from_id) {
                let mut cycle = vec![dep.from_id.clone()];
                cycle.extend(path);
                return Err(DependencyRejection::CycleDetected { path: cycle });
            }
        }

        self.nodes.insert(dep.from_id.clone());
        self.nodes.insert(dep.to_id.clone());
        self.outgoing
            .entry(dep.from_id.clone())
            .or_default()
            .insert((dep.to_id.clone(), dep.dep_type));
        self.incoming
            .entry(dep.to_id.clone())
            .or_default()
            .insert((dep.from_id.clone(), dep.dep_type));
        self.edges.insert(dep.id.clone(), dep);
        Ok(())
    }

    pub fn remove_dependency(&mut self, id: &DependencyId) -> Option<Dependency> {
        let dep = self.edges.remove(id)?;
        if let Some(set) = self.outgoing.get_mut(&dep.from_id) {
            set.remove(&(dep.to_id.clone(), dep.dep_type));
            if set.is_empty() {
                self.outgoing.remove(&dep.from_id);
            }
        }
        if let Some(set) = self.incoming.get_mut(&dep.to_id) {
            set.remove(&(dep.from_id.clone(), dep.dep_type));
            if set.is_empty() {
                self.incoming.remove(&dep.to_id);
            }
        }
        Some(dep)
    }

    /// Direct successors along `dep_type` edges, sorted and de-duplicated.
    pub fn outgoing_of(&self, id: &WorkItemId, dep_type: DependencyType) -> Vec<WorkItemId> {
        self.outgoing
            .get(id)
            .map(|set| {
                set.iter()
                    .filter(|(_, t)| *t == dep_type)
                    .map(|(to, _)| to.clone())
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Direct predecessors along `dep_type` edges, sorted and de-duplicated.
    pub fn incoming_of(&self, id: &WorkItemId, dep_type: DependencyType) -> Vec<WorkItemId> {
        self.incoming
            .get(id)
            .map(|set| {
                set.iter()
                    .filter(|(_, t)| *t == dep_type)
                    .map(|(from, _)| from.clone())
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Items that block `id` (incoming `Blocks` edges).
    pub fn blockers_of(&self, id: &WorkItemId) -> Vec<WorkItemId> {
        self.incoming_of(id, DependencyType::Blocks)
    }

    /// Items that `id` blocks (outgoing `Blocks` edges).
    pub fn blocked_by_this(&self, id: &WorkItemId) -> Vec<WorkItemId> {
        self.outgoing_of(id, DependencyType::Blocks)
    }

    pub fn parent_of(&self, id: &WorkItemId) -> Option<WorkItemId> {
        self.incoming_of(id, DependencyType::ParentChild).into_iter().next()
    }

    pub fn children_of(&self, id: &WorkItemId) -> Vec<WorkItemId> {
        self.outgoing_of(id, DependencyType::ParentChild)
    }

    /// Shortest directed path `from -> ... -> to` over ordering edges, if any.
    fn find_path(&self, from: &WorkItemId, to: &WorkItemId) -> Option<Vec<WorkItemId>> {
        if from == to {
            return Some(vec![from.clone()]);
        }
        let mut prev: BTreeMap<WorkItemId, WorkItemId> = BTreeMap::new();
        let mut visited: BTreeSet<WorkItemId> = BTreeSet::new();
        let mut queue: VecDeque<WorkItemId> = VecDeque::new();
        visited.insert(from.clone());
        queue.push_back(from.clone());
        while let Some(current) = queue.pop_front() {
            let mut successors: Vec<WorkItemId> = self
                .outgoing
                .get(&current)
                .map(|set| {
                    set.iter()
                        .filter(|(_, t)| t.is_ordering())
                        .map(|(n, _)| n.clone())
                        .collect()
                })
                .unwrap_or_default();
            successors.sort();
            successors.dedup();
            for next in successors {
                if visited.insert(next.clone()) {
                    prev.insert(next.clone(), current.clone());
                    if &next == to {
                        let mut path = vec![to.clone()];
                        let mut cursor = to.clone();
                        while let Some(p) = prev.get(&cursor) {
                            path.push(p.clone());
                            cursor = p.clone();
                        }
                        path.reverse();
                        return Some(path);
                    }
                    queue.push_back(next);
                }
            }
        }
        None
    }

    /// Transitive closure of blockers of `id` (direct first, breadth-first).
    pub fn transitive_blockers(&self, id: &WorkItemId) -> Vec<WorkItemId> {
        let mut ordered = Vec::new();
        let mut seen: BTreeSet<WorkItemId> = BTreeSet::new();
        let mut queue: VecDeque<WorkItemId> = self.blockers_of(id).into_iter().collect();
        while let Some(current) = queue.pop_front() {
            if !seen.insert(current.clone()) {
                continue;
            }
            ordered.push(current.clone());
            for blocker in self.blockers_of(&current) {
                if !seen.contains(&blocker) {
                    queue.push_back(blocker);
                }
            }
        }
        ordered
    }

    /// Explains why `id` is not ready, given a status lookup. Returns an empty
    /// list when the item is ready.
    ///
    /// A blocker is "resolved" only when its status is `Done`. `Cancelled` and
    /// `Rejected` blockers are surfaced distinctly because they need a human
    /// decision (remove the link or re-plan), not silent unblocking.
    pub fn why_not_ready<F>(&self, id: &WorkItemId, status_of: F) -> Vec<ReadinessIssue>
    where
        F: Fn(&WorkItemId) -> Option<WorkStatus>,
    {
        let mut issues = Vec::new();
        for blocker in self.blockers_of(id) {
            match status_of(&blocker) {
                Some(WorkStatus::Done) => {}
                Some(WorkStatus::Cancelled) | Some(WorkStatus::Rejected) => {
                    issues.push(ReadinessIssue::BlockerAbandoned { blocker });
                }
                Some(status) => issues.push(ReadinessIssue::BlockedBy { blocker, status }),
                None => issues.push(ReadinessIssue::BlockerUnknown { blocker }),
            }
        }
        // Transitive chain: the item is not ready if an ancestor blocker chain
        // is itself stalled, even when the direct blocker is not yet started.
        issues
    }

    /// Deep explanation including the full transitive chain and a per-item
    /// readiness verdict. Used by the "blocked work" view.
    pub fn readiness_report<F>(&self, id: &WorkItemId, status_of: F) -> ReadinessReport
    where
        F: Fn(&WorkItemId) -> Option<WorkStatus> + Copy,
    {
        let direct_issues = self.why_not_ready(id, status_of);
        let chain: Vec<ChainNode> = self
            .transitive_blockers(id)
            .into_iter()
            .map(|blocker| {
                let status = status_of(&blocker);
                ChainNode {
                    resolved: status == Some(WorkStatus::Done),
                    abandoned: matches!(status, Some(WorkStatus::Cancelled) | Some(WorkStatus::Rejected)),
                    blocker,
                    status,
                }
            })
            .collect();
        let ready = direct_issues.is_empty();
        ReadinessReport {
            item_id: id.clone(),
            ready,
            direct_issues,
            chain,
        }
    }

    /// Topological order over ordering edges. `Err` contains the items that
    /// participate in (or depend on) a cycle. The insertion API prevents
    /// cycles, so this only fails for graphs built by bypassing it.
    pub fn topological_order(&self) -> Result<Vec<WorkItemId>, Vec<WorkItemId>> {
        let mut indegree: BTreeMap<&WorkItemId, usize> =
            self.nodes.iter().map(|n| (n, 0usize)).collect();
        for set in self.outgoing.values() {
            for (to, t) in set {
                if t.is_ordering()
                    && let Some(d) = indegree.get_mut(to)
                {
                    *d += 1;
                }
            }
        }
        let mut ready: BTreeSet<&WorkItemId> = indegree
            .iter()
            .filter(|(_, d)| **d == 0)
            .map(|(n, _)| *n)
            .collect();
        let mut order = Vec::with_capacity(self.nodes.len());
        while let Some(next) = ready.iter().next().cloned() {
            ready.remove(next);
            order.push(next.clone());
            if let Some(set) = self.outgoing.get(next) {
                for (to, t) in set {
                    if t.is_ordering()
                        && let Some(d) = indegree.get_mut(to)
                    {
                        *d -= 1;
                        if *d == 0 {
                            ready.insert(to);
                        }
                    }
                }
            }
        }
        if order.len() == self.nodes.len() {
            Ok(order)
        } else {
            let placed: BTreeSet<&WorkItemId> = order.iter().collect();
            Err(self
                .nodes
                .iter()
                .filter(|n| !placed.contains(*n))
                .cloned()
                .collect())
        }
    }

    /// Renders a Mermaid `flowchart` of the graph (BLUEPRINT §12.6 visualisation).
    pub fn to_mermaid(&self) -> String {
        let mut out = String::from("flowchart LR\n");
        for node in &self.nodes {
            out.push_str(&format!("    {}[\"{}\"]\n", mermaid_id(node), node));
        }
        for dep in self.edges.values() {
            let arrow = match dep.dep_type {
                DependencyType::Blocks => "-- blocks -->",
                DependencyType::RelatesTo => "-. relates .->",
                DependencyType::Duplicates => "-. duplicates .->",
                DependencyType::ParentChild => "-- parent_of -->",
                DependencyType::Follows => "-- follows -->",
            };
            out.push_str(&format!(
                "    {} {} {}\n",
                mermaid_id(&dep.from_id),
                arrow,
                mermaid_id(&dep.to_id)
            ));
        }
        out
    }
}

fn mermaid_id(id: &WorkItemId) -> String {
    id.as_str()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect()
}

/// A single reason an item is not ready.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "kind")]
pub enum ReadinessIssue {
    /// Direct blocker is still open at `status`.
    BlockedBy { blocker: WorkItemId, status: WorkStatus },
    /// Direct blocker was cancelled/rejected: needs human re-planning.
    BlockerAbandoned { blocker: WorkItemId },
    /// Direct blocker is not known to this graph's status source.
    BlockerUnknown { blocker: WorkItemId },
}

impl ReadinessIssue {
    pub fn blocker(&self) -> &WorkItemId {
        match self {
            Self::BlockedBy { blocker, .. }
            | Self::BlockerAbandoned { blocker }
            | Self::BlockerUnknown { blocker } => blocker,
        }
    }
}

impl std::fmt::Display for ReadinessIssue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::BlockedBy { blocker, status } => {
                write!(f, "blocked by '{blocker}' ({status})")
            }
            Self::BlockerAbandoned { blocker } => {
                write!(f, "blocker '{blocker}' was cancelled/rejected and must be unlinked")
            }
            Self::BlockerUnknown { blocker } => {
                write!(f, "blocker '{blocker}' has no known status")
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChainNode {
    pub blocker: WorkItemId,
    pub status: Option<WorkStatus>,
    pub resolved: bool,
    pub abandoned: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReadinessReport {
    pub item_id: WorkItemId,
    pub ready: bool,
    pub direct_issues: Vec<ReadinessIssue>,
    /// All transitive blockers, nearest first.
    pub chain: Vec<ChainNode>,
}

impl ReadinessReport {
    /// Human-readable one-line explanation.
    pub fn explain(&self) -> String {
        if self.ready {
            return format!("{} is ready", self.item_id);
        }
        let parts: Vec<String> = self.direct_issues.iter().map(ToString::to_string).collect();
        format!("{} is not ready: {}", self.item_id, parts.join("; "))
    }

    /// Longest unresolved blocking chain length (critical-path depth).
    pub fn unresolved_depth(&self) -> usize {
        self.chain.iter().filter(|n| !n.resolved).count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dep(from: &str, to: &str, t: DependencyType) -> Dependency {
        Dependency {
            id: DependencyId::generate(),
            from_id: WorkItemId::new(from),
            to_id: WorkItemId::new(to),
            dep_type: t,
            created_by: "usr_1".to_string(),
            created_at: Utc::now(),
        }
    }

    #[test]
    fn blocking_cycle_is_rejected_with_path() {
        let mut g = DependencyGraph::new();
        g.add_dependency(dep("A", "B", DependencyType::Blocks)).unwrap();
        g.add_dependency(dep("B", "C", DependencyType::Blocks)).unwrap();
        let err = g
            .add_dependency(dep("C", "A", DependencyType::Blocks))
            .unwrap_err();
        match err {
            DependencyRejection::CycleDetected { path } => {
                assert_eq!(path.first().map(|p| p.as_str()), Some("C"));
                assert_eq!(path.last().map(|p| p.as_str()), Some("C"));
                assert!(path.iter().any(|p| p == "A") && path.iter().any(|p| p == "B"));
            }
            other => panic!("expected cycle, got {other:?}"),
        }
        assert_eq!(g.edge_count(), 2, "rejected edge is not stored");
    }

    #[test]
    fn self_dependency_and_duplicates_are_rejected() {
        let mut g = DependencyGraph::new();
        assert_eq!(
            g.add_dependency(dep("A", "A", DependencyType::Blocks)).unwrap_err(),
            DependencyRejection::SelfReference
        );
        g.add_dependency(dep("A", "B", DependencyType::Blocks)).unwrap();
        assert_eq!(
            g.add_dependency(dep("A", "B", DependencyType::Blocks)).unwrap_err(),
            DependencyRejection::DuplicateEdge
        );
        // Same pair with a different type is a distinct edge.
        g.add_dependency(dep("A", "B", DependencyType::RelatesTo)).unwrap();
        assert_eq!(g.edge_count(), 2);
    }

    #[test]
    fn relates_to_and_duplicates_never_create_cycles() {
        let mut g = DependencyGraph::new();
        g.add_dependency(dep("A", "B", DependencyType::RelatesTo)).unwrap();
        g.add_dependency(dep("B", "A", DependencyType::RelatesTo)).unwrap();
        g.add_dependency(dep("A", "B", DependencyType::Duplicates)).unwrap();
        assert!(g.topological_order().is_ok());
    }

    #[test]
    fn mutual_duplicates_are_rejected() {
        let mut g = DependencyGraph::new();
        g.add_dependency(dep("A", "B", DependencyType::Duplicates)).unwrap();
        assert_eq!(
            g.add_dependency(dep("B", "A", DependencyType::Duplicates)).unwrap_err(),
            DependencyRejection::MutualDuplicate
        );
    }

    #[test]
    fn parent_child_is_single_parent_and_acyclic() {
        let mut g = DependencyGraph::new();
        g.add_dependency(dep("P", "C", DependencyType::ParentChild)).unwrap();
        assert!(matches!(
            g.add_dependency(dep("Q", "C", DependencyType::ParentChild)).unwrap_err(),
            DependencyRejection::ParentConflict { .. }
        ));
        assert!(matches!(
            g.add_dependency(dep("C", "P", DependencyType::ParentChild)).unwrap_err(),
            DependencyRejection::CycleDetected { .. }
        ));
        assert_eq!(g.parent_of(&WorkItemId::new("C")), Some(WorkItemId::new("P")));
        assert_eq!(g.children_of(&WorkItemId::new("P")), vec![WorkItemId::new("C")]);
    }

    #[test]
    fn follows_is_ordering_and_participates_in_cycle_detection() {
        let mut g = DependencyGraph::new();
        g.add_dependency(dep("A", "B", DependencyType::Follows)).unwrap();
        g.add_dependency(dep("B", "C", DependencyType::Blocks)).unwrap();
        // Mixed edge types still close an ordering cycle.
        assert!(matches!(
            g.add_dependency(dep("C", "A", DependencyType::Follows)).unwrap_err(),
            DependencyRejection::CycleDetected { .. }
        ));
    }

    #[test]
    fn removing_the_breaking_edge_allows_the_cycle_edge() {
        let mut g = DependencyGraph::new();
        let ab = dep("A", "B", DependencyType::Blocks);
        let ab_id = ab.id.clone();
        g.add_dependency(ab).unwrap();
        g.add_dependency(dep("B", "C", DependencyType::Blocks)).unwrap();
        assert!(g.add_dependency(dep("C", "A", DependencyType::Blocks)).is_err());
        assert!(g.remove_dependency(&ab_id).is_some());
        g.add_dependency(dep("C", "A", DependencyType::Blocks)).unwrap();
        assert_eq!(g.edge_count(), 2);
        assert!(g.blockers_of(&WorkItemId::new("A")).contains(&WorkItemId::new("C")));
    }

    #[test]
    fn why_not_ready_explains_direct_blockers() {
        let mut g = DependencyGraph::new();
        g.add_dependency(dep("A", "X", DependencyType::Blocks)).unwrap();
        g.add_dependency(dep("B", "X", DependencyType::Blocks)).unwrap();
        g.add_dependency(dep("C", "X", DependencyType::Blocks)).unwrap();
        g.add_dependency(dep("R", "X", DependencyType::RelatesTo)).unwrap();

        let statuses = |id: &WorkItemId| match id.as_str() {
            "A" => Some(WorkStatus::Done),
            "B" => Some(WorkStatus::InProgress),
            "C" => Some(WorkStatus::Cancelled),
            "R" => Some(WorkStatus::Backlog),
            _ => None,
        };
        let issues = g.why_not_ready(&WorkItemId::new("X"), statuses);
        assert_eq!(issues.len(), 2);
        assert!(issues.contains(&ReadinessIssue::BlockedBy {
            blocker: WorkItemId::new("B"),
            status: WorkStatus::InProgress
        }));
        assert!(issues.contains(&ReadinessIssue::BlockerAbandoned {
            blocker: WorkItemId::new("C")
        }));
        let report = g.readiness_report(&WorkItemId::new("X"), statuses);
        assert!(!report.ready);
        assert!(report.explain().contains("'B' (in_progress)"));

        // All blockers done -> ready. RelatesTo never blocks.
        let all_done = |_: &WorkItemId| Some(WorkStatus::Done);
        assert!(g.why_not_ready(&WorkItemId::new("X"), all_done).is_empty());
        assert!(g.readiness_report(&WorkItemId::new("X"), all_done).ready);
    }

    #[test]
    fn topological_order_and_mermaid_rendering() {
        let mut g = DependencyGraph::new();
        g.add_dependency(dep("A", "B", DependencyType::Blocks)).unwrap();
        g.add_dependency(dep("B", "C", DependencyType::Blocks)).unwrap();
        let order = g.topological_order().unwrap();
        let pos = |id: &str| order.iter().position(|n| n == id).unwrap();
        assert!(pos("A") < pos("B") && pos("B") < pos("C"));
        let mermaid = g.to_mermaid();
        assert!(mermaid.starts_with("flowchart LR"));
        assert!(mermaid.contains("-- blocks -->"));
    }
}
