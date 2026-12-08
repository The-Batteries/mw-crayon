use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Estimates token count using standard heuristic (approx. 4 characters per token).
pub fn estimate_tokens(text: &str) -> usize {
    if text.is_empty() {
        return 0;
    }
    // 1 token ~= 4 characters in English text, at least 1 token if non-empty
    (text.len() + 3) / 4
}

/// An individual document or chunk included in the assembled context.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContextItem {
    pub doc_id: Uuid,
    pub rel_path: String,
    pub title: String,
    pub content: String,
    pub estimated_tokens: usize,
}

/// The result of assembling context within a token budget.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AssembledContext {
    pub items: Vec<ContextItem>,
    pub total_tokens: usize,
    pub budget_tokens: usize,
    pub truncated: bool,
}

impl AssembledContext {
    /// Renders the assembled context into a Markdown-formatted context block.
    pub fn render_markdown(&self) -> String {
        let mut out = String::new();
        for item in &self.items {
            out.push_str(&format!("### Document: {} ({})\n", item.title, item.rel_path));
            out.push_str(&item.content);
            out.push_str("\n\n");
        }
        out.trim_end().to_string()
    }
}

/// Assembler that selects and optionally truncates documents to fit a token budget.
#[derive(Debug, Clone)]
pub struct ContextAssembler {
    pub budget_tokens: usize,
}

impl ContextAssembler {
    pub fn new(budget_tokens: usize) -> Self {
        Self { budget_tokens }
    }

    /// Assembles context from an iterator of documents (doc_id, rel_path, title, body).
    /// Items are added in priority order until the budget is exhausted.
    pub fn assemble<'a, I>(&self, items: I) -> AssembledContext
    where
        I: IntoIterator<Item = (&'a Uuid, &'a str, &'a str, &'a str)>,
    {
        let mut assembled_items = Vec::new();
        let mut current_tokens = 0;
        let mut truncated = false;

        for (id, rel_path, title, body) in items {
            if current_tokens >= self.budget_tokens {
                truncated = true;
                break;
            }

            let item_tokens = estimate_tokens(body);
            if current_tokens + item_tokens <= self.budget_tokens {
                assembled_items.push(ContextItem {
                    doc_id: *id,
                    rel_path: rel_path.to_string(),
                    title: title.to_string(),
                    content: body.to_string(),
                    estimated_tokens: item_tokens,
                });
                current_tokens += item_tokens;
            } else {
                // Truncate to fit remaining budget
                let remaining_budget = self.budget_tokens - current_tokens;
                if remaining_budget > 10 {
                    let char_limit = remaining_budget * 4;
                    let truncated_content: String = body.chars().take(char_limit).collect();
                    let est = estimate_tokens(&truncated_content);
                    assembled_items.push(ContextItem {
                        doc_id: *id,
                        rel_path: rel_path.to_string(),
                        title: title.to_string(),
                        content: truncated_content,
                        estimated_tokens: est,
                    });
                    current_tokens += est;
                }
                truncated = true;
                break;
            }
        }

        AssembledContext {
            items: assembled_items,
            total_tokens: current_tokens,
            budget_tokens: self.budget_tokens,
            truncated,
        }
    }
}
