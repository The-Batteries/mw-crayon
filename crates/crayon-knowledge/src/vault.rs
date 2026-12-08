use chrono::{DateTime, Utc};
use crayon_core::{CrayonError, CrayonResult};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::path::{Component, Path, PathBuf};
use uuid::Uuid;

use crate::index::InvertedIndex;
use crate::links::{extract_wikilinks, BacklinkGraph};
use crate::markdown::parse_markdown;
use crate::retrieval::{AssembledContext, ContextAssembler};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KnowledgeDocument {
    pub doc_id: Uuid,
    pub rel_path: String,
    pub title: String,
    pub body: String,
    pub tags: Vec<String>,
    pub wikilinks: Vec<String>,
    pub content_sha256: String,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SearchHit {
    pub doc_id: Uuid,
    pub rel_path: String,
    pub title: String,
    pub score: usize,
    pub excerpt: String,
}

#[derive(Debug, Clone, Default)]
pub struct KnowledgeVault {
    root: PathBuf,
    docs: BTreeMap<Uuid, KnowledgeDocument>,
    path_to_id: BTreeMap<String, Uuid>,
    index: InvertedIndex,
    backlinks: BacklinkGraph,
}

impl KnowledgeVault {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self {
            root: root.into(),
            docs: BTreeMap::new(),
            path_to_id: BTreeMap::new(),
            index: InvertedIndex::new(),
            backlinks: BacklinkGraph::new(),
        }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn docs(&self) -> &BTreeMap<Uuid, KnowledgeDocument> {
        &self.docs
    }

    pub fn get_document(&self, doc_id: &Uuid) -> Option<&KnowledgeDocument> {
        self.docs.get(doc_id)
    }

    pub fn get_document_by_path(&self, rel_path: &str) -> Option<&KnowledgeDocument> {
        let norm = rel_path.replace('\\', "/");
        self.path_to_id.get(&norm).and_then(|id| self.docs.get(id))
    }

    /// Resolves a vault-relative path strictly inside `root`, rejecting `..`, prefixes, and root escapes.
    pub fn safe_resolve(&self, rel_path: &str) -> CrayonResult<PathBuf> {
        if rel_path.trim().is_empty() {
            return Err(CrayonError::validation_field("rel_path", "path cannot be empty"));
        }
        let candidate = Path::new(rel_path);
        if candidate.is_absolute() {
            return Err(CrayonError::authorization("absolute paths are rejected in knowledge vault"));
        }
        for comp in candidate.components() {
            match comp {
                Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                    return Err(CrayonError::authorization(format!(
                        "path traversal or root escape rejected: `{rel_path}`"
                    )));
                }
                Component::CurDir | Component::Normal(_) => {}
            }
        }
        Ok(self.root.join(candidate))
    }

    pub fn upsert_markdown(
        &mut self,
        rel_path: &str,
        title: &str,
        body: &str,
        tags: Vec<String>,
    ) -> CrayonResult<KnowledgeDocument> {
        let _resolved = self.safe_resolve(rel_path)?;
        let normalized_path = rel_path.replace('\\', "/");
        let doc_id = self
            .path_to_id
            .get(&normalized_path)
            .copied()
            .unwrap_or_else(Uuid::new_v4);

        let wikilinks = extract_wikilinks(body);
        let mut hasher = Sha256::new();
        hasher.update(body.as_bytes());
        let content_sha256 = hex::encode(hasher.finalize());

        let doc = KnowledgeDocument {
            doc_id,
            rel_path: normalized_path.clone(),
            title: title.to_string(),
            body: body.to_string(),
            tags,
            wikilinks: wikilinks.clone(),
            content_sha256,
            updated_at: Utc::now(),
        };

        // Update inverted index
        let index_content = format!("{} {} {}", doc.title, doc.body, doc.tags.join(" "));
        self.index.index_document(doc_id, &index_content);

        // Update backlinks graph
        self.backlinks.update_document(doc_id, &wikilinks);

        self.path_to_id.insert(normalized_path, doc_id);
        self.docs.insert(doc_id, doc.clone());
        Ok(doc)
    }

    /// Upserts markdown content automatically extracting frontmatter and headings.
    pub fn upsert_raw_markdown(&mut self, rel_path: &str, content: &str) -> CrayonResult<KnowledgeDocument> {
        let parsed = parse_markdown(content);
        let title = parsed.title.unwrap_or_else(|| {
            Path::new(rel_path)
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("Untitled")
                .to_string()
        });
        self.upsert_markdown(rel_path, &title, &parsed.body, parsed.tags)
    }

    /// Renames a document while preserving its persistent `doc_id`.
    pub fn rename_document(&mut self, from_rel: &str, to_rel: &str) -> CrayonResult<Uuid> {
        let _ = self.safe_resolve(to_rel)?;
        let from_norm = from_rel.replace('\\', "/");
        let to_norm = to_rel.replace('\\', "/");
        let doc_id = self
            .path_to_id
            .remove(&from_norm)
            .ok_or_else(|| CrayonError::not_found("knowledge_document", from_rel))?;
        if let Some(doc) = self.docs.get_mut(&doc_id) {
            doc.rel_path = to_norm.clone();
            doc.updated_at = Utc::now();
        }
        self.path_to_id.insert(to_norm, doc_id);
        Ok(doc_id)
    }

    /// Searches documents using lexical matching, sorted by match frequency then path.
    pub fn search(&self, query: &str, limit: usize) -> Vec<SearchHit> {
        if limit == 0 {
            return Vec::new();
        }
        let scores = self.index.search_term_count(query);
        let mut hits: Vec<SearchHit> = scores
            .into_iter()
            .filter_map(|(id, score)| {
                self.docs.get(&id).map(|doc| {
                    let excerpt: String = doc.body.chars().take(160).collect();
                    SearchHit {
                        doc_id: doc.doc_id,
                        rel_path: doc.rel_path.clone(),
                        title: doc.title.clone(),
                        score,
                        excerpt,
                    }
                })
            })
            .collect();
        hits.sort_by(|a, b| b.score.cmp(&a.score).then_with(|| a.rel_path.cmp(&b.rel_path)));
        hits.truncate(limit);
        hits
    }

    /// Searches documents using BM25 ranking.
    pub fn search_bm25(&self, query: &str, limit: usize) -> Vec<SearchHit> {
        if limit == 0 {
            return Vec::new();
        }
        let scored = self.index.search_bm25(query, limit);
        scored
            .into_iter()
            .filter_map(|(id, score)| {
                self.docs.get(&id).map(|doc| {
                    let excerpt: String = doc.body.chars().take(160).collect();
                    SearchHit {
                        doc_id: doc.doc_id,
                        rel_path: doc.rel_path.clone(),
                        title: doc.title.clone(),
                        score: score.round() as usize,
                        excerpt,
                    }
                })
            })
            .collect()
    }

    /// Finds documents linking to `target_title_or_path`.
    pub fn backlinks(&self, target_title_or_path: &str) -> Vec<&KnowledgeDocument> {
        let matching_ids = self.backlinks.get_backlinks(target_title_or_path);
        matching_ids.into_iter().filter_map(|id| self.docs.get(&id)).collect()
    }

    /// Returns outgoing wikilinks from `doc_id`.
    pub fn outgoing_links(&self, doc_id: &Uuid) -> Vec<String> {
        self.backlinks.get_outgoing(doc_id)
    }

    /// Assembles context from search results within a token budget.
    pub fn assemble_context(&self, query: &str, budget_tokens: usize) -> AssembledContext {
        let hits = self.search(query, 50);
        let assembler = ContextAssembler::new(budget_tokens);
        let items = hits.iter().filter_map(|hit| {
            self.docs
                .get(&hit.doc_id)
                .map(|d| (&d.doc_id, d.rel_path.as_str(), d.title.as_str(), d.body.as_str()))
        });
        assembler.assemble(items)
    }
}
