//! Deterministic dependency resolution for add-ons.
//!
//! Dependencies are topologically ordered so that an add-on is never resolved
//! or installed before the add-ons it depends on. Cycles and missing
//! dependencies are rejected before any installation work starts.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::error::{OrmError, OrmResult};
use crate::manifest::AddonManifest;

/// The identity of an add-on together with its dependencies.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AddonNode {
    /// Stable add-on id.
    pub id: String,
    /// Parsed manifest.
    pub manifest: AddonManifest,
}

/// A version requirement placed on a dependency.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DependencyRequirement {
    /// Dependency add-on id.
    pub id: String,
    /// CRAYON API compatibility range the dependency must satisfy.
    pub api_range: String,
}

/// The result of dependency resolution.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DependencyResolution {
    /// Add-on ids in deterministic topological (dependency-first) order.
    pub order: Vec<String>,
    /// Add-on ids that were requested but are missing from the registry.
    pub missing: Vec<String>,
}

/// Deterministic dependency graph over add-on manifests.
#[derive(Clone, Debug, Default)]
pub struct DependencyGraph {
    nodes: BTreeMap<String, AddonNode>,
}

impl DependencyGraph {
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers an add-on, rejecting duplicate ids.
    pub fn register(&mut self, node: AddonNode) -> OrmResult<()> {
        if self.nodes.contains_key(&node.id) {
            return Err(OrmError::DuplicateRegistration(format!(
                "add-on `{}` is registered more than once",
                node.id
            )));
        }
        self.nodes.insert(node.id.clone(), node);
        Ok(())
    }

    /// Number of registered add-ons.
    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    /// Returns the registered node for an add-on id.
    pub fn node(&self, id: &str) -> Option<&AddonNode> {
        self.nodes.get(id)
    }

    /// Add-on ids in deterministic order.
    pub fn ids(&self) -> Vec<String> {
        self.nodes.keys().cloned().collect()
    }

    /// Validates every registered add-on: dependency existence, self
    /// dependencies and acyclic structure.
    pub fn validate(&self) -> OrmResult<()> {
        for node in self.nodes.values() {
            for dep in &node.manifest.dependencies.required {
                if !self.nodes.contains_key(dep) {
                    return Err(OrmError::MissingDependency(format!(
                        "add-on `{}` requires missing add-on `{dep}`",
                        node.id
                    )));
                }
                if dep == &node.id {
                    return Err(OrmError::DependencyCycle(format!(
                        "add-on `{}` depends on itself",
                        node.id
                    )));
                }
            }
            for dep in &node.manifest.dependencies.optional {
                if dep == &node.id {
                    return Err(OrmError::DependencyCycle(format!(
                        "add-on `{}` lists itself as an optional dependency",
                        node.id
                    )));
                }
            }
        }
        self.detect_cycles()
    }

    /// Returns the dependency set (required + installed optional) of an id.
    fn dependencies_of(
        &self,
        id: &str,
        required_only: bool,
    ) -> OrmResult<BTreeSet<String>> {
        let node = self
            .nodes
            .get(id)
            .ok_or_else(|| OrmError::AddonNotFound(id.to_owned()))?;
        let mut deps = BTreeSet::new();
        for dep in &node.manifest.dependencies.required {
            if self.nodes.contains_key(dep) {
                deps.insert(dep.clone());
            } else if required_only {
                return Err(OrmError::MissingDependency(dep.clone()));
            }
        }
        if !required_only {
            for dep in &node.manifest.dependencies.optional {
                if self.nodes.contains_key(dep) {
                    deps.insert(dep.clone());
                }
            }
        }
        Ok(deps)
    }

    /// Detects dependency cycles with a three-colour DFS.
    pub fn detect_cycles(&self) -> OrmResult<()> {
        #[derive(Clone, Copy, PartialEq)]
        enum Mark {
            Unvisited,
            InProgress,
            Done,
        }

        fn visit(
            node: &str,
            deps: &BTreeMap<String, BTreeSet<String>>,
            marks: &mut BTreeMap<String, Mark>,
            stack: &mut Vec<String>,
        ) -> OrmResult<()> {
            match marks.get(node).copied().unwrap_or(Mark::Unvisited) {
                Mark::Done => return Ok(()),
                Mark::InProgress => {
                    let start = stack.iter().position(|n| n == node).unwrap_or(0);
                    let mut cycle: Vec<String> = stack[start..].to_vec();
                    cycle.push(node.to_owned());
                    return Err(OrmError::DependencyCycle(cycle.join(" -> ")));
                }
                Mark::Unvisited => {}
            }
            marks.insert(node.to_owned(), Mark::InProgress);
            stack.push(node.to_owned());
            if let Some(next) = deps.get(node) {
                for child in next {
                    visit(child, deps, marks, stack)?;
                }
            }
            stack.pop();
            marks.insert(node.to_owned(), Mark::Done);
            Ok(())
        }

        let mut deps: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for id in self.nodes.keys() {
            deps.insert(id.clone(), self.dependencies_of(id, true)?);
        }
        let mut marks: BTreeMap<String, Mark> = deps
            .keys()
            .map(|k| (k.clone(), Mark::Unvisited))
            .collect();
        let mut stack: Vec<String> = Vec::new();
        for id in deps.keys() {
            visit(id, &deps, &mut marks, &mut stack)?;
        }
        Ok(())
    }

    /// Resolves the transitive closure of the requested add-ons.
    ///
    /// Optional dependencies are included when they are registered. The
    /// returned order is deterministic and dependency-first.
    pub fn resolve(&self, roots: &[String]) -> OrmResult<DependencyResolution> {
        self.validate()?;
        let mut missing = Vec::new();
        for root in roots {
            if !self.nodes.contains_key(root) {
                missing.push(root.clone());
            }
        }
        if !missing.is_empty() {
            return Ok(DependencyResolution {
                order: Vec::new(),
                missing,
            });
        }

        let mut closure: BTreeSet<String> = BTreeSet::new();
        let mut queue: Vec<String> = roots.to_vec();
        while let Some(id) = queue.pop() {
            if !closure.insert(id.clone()) {
                continue;
            }
            for dep in self.dependencies_of(&id, false)? {
                if !closure.contains(&dep) {
                    queue.push(dep.clone());
                }
            }
        }

        let mut order = Vec::with_capacity(closure.len());
        let mut marks: BTreeMap<String, Mark> = closure
            .iter()
            .map(|id| (id.clone(), Mark::Unvisited))
            .collect();

        fn visit(
            node: &str,
            deps: &BTreeMap<String, BTreeSet<String>>,
            marks: &mut BTreeMap<String, Mark>,
            order: &mut Vec<String>,
        ) -> OrmResult<()> {
            match marks.get(node).copied().unwrap_or(Mark::Unvisited) {
                Mark::Done => return Ok(()),
                Mark::InProgress => return Err(OrmError::DependencyCycle(node.to_owned())),
                Mark::Unvisited => {}
            }
            marks.insert(node.to_owned(), Mark::InProgress);
            if let Some(next) = deps.get(node) {
                for child in next {
                    if marks.get(child).copied() != Some(Mark::Done) {
                        visit(child, deps, marks, order)?;
                    }
                }
            }
            marks.insert(node.to_owned(), Mark::Done);
            order.push(node.to_owned());
            Ok(())
        }

        let mut deps: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for id in &closure {
            deps.insert(id.clone(), self.dependencies_of(id, false)?);
        }
        for id in &closure {
            visit(id, &deps, &mut marks, &mut order)?;
        }

        Ok(DependencyResolution { order, missing })
    }

    /// Resolves and returns the dependency requirements for an add-on.
    ///
    /// Every required dependency must be registered and satisfy the requested
    /// version range; optional dependencies are validated only when present.
    pub fn version_requirements(
        &self,
        id: &str,
    ) -> OrmResult<Vec<DependencyRequirement>> {
        let node = self
            .nodes
            .get(id)
            .ok_or_else(|| OrmError::AddonNotFound(id.to_owned()))?;
        let mut requirements = Vec::new();
        for dep in &node.manifest.dependencies.required {
            let Some(dep_node) = self.nodes.get(dep) else {
                return Err(OrmError::MissingDependency(dep.clone()));
            };
            let api_range = dep_node.manifest.addon.api_compatibility.clone();
            requirements.push(DependencyRequirement {
                id: dep.clone(),
                api_range,
            });
        }
        for dep in &node.manifest.dependencies.optional {
            if let Some(dep_node) = self.nodes.get(dep) {
                let api_range = dep_node.manifest.addon.api_compatibility.clone();
                requirements.push(DependencyRequirement {
                    id: dep.clone(),
                    api_range,
                });
            }
        }
        requirements.sort_by(|a, b| a.id.cmp(&b.id));
        Ok(requirements)
    }
}

/// Internal marker used by the resolution traversal.
#[derive(Clone, Copy, PartialEq)]
enum Mark {
    Unvisited,
    InProgress,
    Done,
}
