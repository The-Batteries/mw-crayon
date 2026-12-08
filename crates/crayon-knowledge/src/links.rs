use regex::Regex;
use std::collections::{BTreeMap, BTreeSet};
use uuid::Uuid;

/// Extracts unique wikilinks formatted as `[[target]]` or `[[target|display_text]]`.
pub fn extract_wikilinks(body: &str) -> Vec<String> {
    let Ok(re) = Regex::new(r"\[\[([^\[\]|]+)(?:\|[^\[\]]+)?\]\]") else {
        return Vec::new();
    };
    let mut links = Vec::new();
    let mut seen = BTreeSet::new();
    for cap in re.captures_iter(body) {
        if let Some(m) = cap.get(1) {
            let link = m.as_str().trim().to_string();
            if seen.insert(link.clone()) {
                links.push(link);
            }
        }
    }
    links
}

/// Bidirectional link graph tracking outgoing wikilinks and incoming backlinks.
#[derive(Debug, Clone, Default)]
pub struct BacklinkGraph {
    /// Maps doc_id -> set of target targets (rel_path or title or identifier)
    forward: BTreeMap<Uuid, BTreeSet<String>>,
    /// Maps target -> set of doc_ids that link to it
    reverse: BTreeMap<String, BTreeSet<Uuid>>,
}

impl BacklinkGraph {
    pub fn new() -> Self {
        Self::default()
    }

    /// Updates the links originating from `doc_id`.
    pub fn update_document(&mut self, doc_id: Uuid, wikilinks: &[String]) {
        self.remove_document(&doc_id);

        let mut outgoing = BTreeSet::new();
        for link in wikilinks {
            outgoing.insert(link.clone());
            self.reverse.entry(link.clone()).or_default().insert(doc_id);
        }
        self.forward.insert(doc_id, outgoing);
    }

    /// Removes all forward and backlink entries for `doc_id`.
    pub fn remove_document(&mut self, doc_id: &Uuid) {
        if let Some(old_links) = self.forward.remove(doc_id) {
            for link in old_links {
                if let Some(rev_set) = self.reverse.get_mut(&link) {
                    rev_set.remove(doc_id);
                    if rev_set.is_empty() {
                        self.reverse.remove(&link);
                    }
                }
            }
        }
    }

    /// Returns the set of doc UUIDs that link to `target_title_or_path`.
    pub fn get_backlinks(&self, target_title_or_path: &str) -> Vec<Uuid> {
        self.reverse
            .get(target_title_or_path)
            .map(|set| set.iter().copied().collect())
            .unwrap_or_default()
    }

    /// Returns outgoing wikilinks for `doc_id`.
    pub fn get_outgoing(&self, doc_id: &Uuid) -> Vec<String> {
        self.forward
            .get(doc_id)
            .map(|set| set.iter().cloned().collect())
            .unwrap_or_default()
    }

    /// Clears the graph.
    pub fn clear(&mut self) {
        self.forward.clear();
        self.reverse.clear();
    }
}
