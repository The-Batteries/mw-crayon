use std::collections::{BTreeMap, BTreeSet};
use uuid::Uuid;

/// Splits text into lowercase alphanumeric tokens of length >= 2.
pub fn tokenize(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_alphanumeric() && c != '_')
        .map(|t| t.trim().to_ascii_lowercase())
        .filter(|t| t.len() >= 2)
        .collect()
}

/// Lexical index supporting term frequency matching and BM25 ranking.
#[derive(Debug, Clone, Default)]
pub struct InvertedIndex {
    /// Postings lists: term -> set of doc_ids containing the term
    inverted: BTreeMap<String, BTreeSet<Uuid>>,
    /// Per-document term frequencies: doc_id -> (term -> count)
    doc_term_freqs: BTreeMap<Uuid, BTreeMap<String, usize>>,
    /// Document lengths (total token count)
    doc_lengths: BTreeMap<Uuid, usize>,
}

impl InvertedIndex {
    pub fn new() -> Self {
        Self::default()
    }

    /// Indexes a document's textual content under `doc_id`.
    pub fn index_document(&mut self, doc_id: Uuid, text: &str) {
        self.remove_document(&doc_id);

        let tokens = tokenize(text);
        let doc_len = tokens.len();
        self.doc_lengths.insert(doc_id, doc_len);

        let mut term_counts: BTreeMap<String, usize> = BTreeMap::new();
        for token in tokens {
            *term_counts.entry(token.clone()).or_default() += 1;
            self.inverted.entry(token).or_default().insert(doc_id);
        }
        self.doc_term_freqs.insert(doc_id, term_counts);
    }

    /// Removes a document from the index.
    pub fn remove_document(&mut self, doc_id: &Uuid) {
        self.doc_lengths.remove(doc_id);
        if let Some(terms) = self.doc_term_freqs.remove(doc_id) {
            for term in terms.keys() {
                if let Some(postings) = self.inverted.get_mut(term) {
                    postings.remove(doc_id);
                    if postings.is_empty() {
                        self.inverted.remove(term);
                    }
                }
            }
        }
    }

    /// Performs integer-count keyword matching (number of matching query terms).
    pub fn search_term_count(&self, query: &str) -> BTreeMap<Uuid, usize> {
        let terms = tokenize(query);
        let mut scores: BTreeMap<Uuid, usize> = BTreeMap::new();
        for term in terms {
            if let Some(ids) = self.inverted.get(&term) {
                for id in ids {
                    *scores.entry(*id).or_default() += 1;
                }
            }
        }
        scores
    }

    /// Performs Okapi BM25 ranking for a query.
    /// Returns ranked `(doc_id, bm25_score)`.
    pub fn search_bm25(&self, query: &str, limit: usize) -> Vec<(Uuid, f64)> {
        let terms = tokenize(query);
        if terms.is_empty() || self.doc_lengths.is_empty() || limit == 0 {
            return Vec::new();
        }

        let n = self.doc_lengths.len() as f64;
        let total_tokens: usize = self.doc_lengths.values().sum();
        let avg_dl = (total_tokens as f64) / n.max(1.0);

        let k1 = 1.2_f64;
        let b = 0.75_f64;

        let mut doc_scores: BTreeMap<Uuid, f64> = BTreeMap::new();

        for term in &terms {
            if let Some(postings) = self.inverted.get(term) {
                let df = postings.len() as f64;
                // Standard BM25 IDF with smoothing
                let idf = ((n - df + 0.5) / (df + 0.5) + 1.0).ln();

                for &doc_id in postings {
                    let tf = self
                        .doc_term_freqs
                        .get(&doc_id)
                        .and_then(|m| m.get(term))
                        .copied()
                        .unwrap_or(0) as f64;
                    let dl = *self.doc_lengths.get(&doc_id).unwrap_or(&0) as f64;

                    let numerator = tf * (k1 + 1.0);
                    let denominator = tf + k1 * (1.0 - b + b * (dl / avg_dl.max(1.0)));
                    let term_score = idf * (numerator / denominator);

                    *doc_scores.entry(doc_id).or_default() += term_score;
                }
            }
        }

        let mut results: Vec<(Uuid, f64)> = doc_scores.into_iter().collect();
        results.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
        results.truncate(limit);
        results
    }

    /// Access the underlying postings set for a given term.
    pub fn postings(&self, term: &str) -> Option<&BTreeSet<Uuid>> {
        self.inverted.get(term)
    }

    /// Returns the number of indexed documents.
    pub fn doc_count(&self) -> usize {
        self.doc_lengths.len()
    }
}
