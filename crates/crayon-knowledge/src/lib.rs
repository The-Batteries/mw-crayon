//! CRAYON Knowledge Workspace (M10):
//! Markdown vault with persistent doc UUIDs, frontmatter/wikilink parsing,
//! path traversal sandboxing, inverted lexical index, and budgeted retrieval.

pub mod index;
pub mod links;
pub mod markdown;
pub mod retrieval;
pub mod vault;

pub use index::InvertedIndex;
pub use links::{extract_wikilinks, BacklinkGraph};
pub use markdown::{extract_headings, parse_frontmatter, parse_markdown, Heading, ParsedMarkdown};
pub use retrieval::{estimate_tokens, AssembledContext, ContextAssembler, ContextItem};
pub use vault::{KnowledgeDocument, KnowledgeVault, SearchHit};

pub fn crate_name() -> &'static str {
    "crayon-knowledge"
}
