use crayon_knowledge::{
    estimate_tokens, extract_headings, extract_wikilinks, parse_frontmatter, parse_markdown,
    BacklinkGraph, ContextAssembler, InvertedIndex, KnowledgeVault,
};
use uuid::Uuid;

#[test]
fn traversal_rejected_and_rename_preserves_doc_id() {
    let mut vault = KnowledgeVault::new("/tmp/crayon-vault");
    assert!(vault.safe_resolve("../etc/passwd").is_err());
    assert!(vault.safe_resolve("/etc/passwd").is_err());
    assert!(vault.safe_resolve("").is_err());
    assert!(vault.safe_resolve("valid/sub/path.md").is_ok());

    let doc = vault
        .upsert_markdown(
            "architecture/core.md",
            "Core Architecture",
            "Connects [[ADR-002]] and [[MoonWitness]].",
            vec!["arch".into()],
        )
        .unwrap();
    let original_id = doc.doc_id;
    assert_eq!(doc.wikilinks, vec!["ADR-002", "MoonWitness"]);

    let same_id = vault
        .rename_document("architecture/core.md", "architecture/core-v2.md")
        .unwrap();
    assert_eq!(original_id, same_id);

    let hits = vault.search("MoonWitness architecture", 5);
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].rel_path, "architecture/core-v2.md");
    assert_eq!(vault.backlinks("ADR-002").len(), 1);
}

#[test]
fn markdown_frontmatter_and_headings_parsing() {
    let raw = r#"---
title: "System Architecture"
tags: [knowledge, crate, rust]
author: crayon
---
# Main Title
Here is some introductory text.

## Section One
Content under section one with [[InternalLink]].

### Subsection
Detailed notes.
"#;

    let (fm, body_text) = parse_frontmatter(raw);
    assert_eq!(fm.get("title").map(|s| s.as_str()), Some("System Architecture"));
    assert_eq!(fm.get("author").map(|s| s.as_str()), Some("crayon"));

    let headings = extract_headings(body_text);
    assert_eq!(headings.len(), 3);
    assert_eq!(headings[0].text, "Main Title");

    let parsed = parse_markdown(raw);
    assert_eq!(parsed.title.as_deref(), Some("System Architecture"));
    assert_eq!(parsed.tags, vec!["knowledge", "crate", "rust"]);
    assert_eq!(parsed.headings.len(), 3);
    assert_eq!(parsed.headings[0].level, 1);
    assert_eq!(parsed.headings[0].text, "Main Title");
    assert_eq!(parsed.headings[1].level, 2);
    assert_eq!(parsed.headings[1].text, "Section One");
    assert_eq!(parsed.headings[2].level, 3);
    assert_eq!(parsed.headings[2].text, "Subsection");
    assert!(parsed.body.contains("Content under section one"));

    // Test upsert_raw_markdown
    let mut vault = KnowledgeVault::new("/tmp/vault");
    let doc = vault.upsert_raw_markdown("notes/arch.md", raw).unwrap();
    assert_eq!(doc.title, "System Architecture");
    assert_eq!(doc.tags, vec!["knowledge", "crate", "rust"]);
    assert_eq!(doc.wikilinks, vec!["InternalLink"]);
}

#[test]
fn wikilinks_and_backlink_graph() {
    let text = "See [[Architecture Overview]] and [[Architecture Overview]] or [[Design|System Design]].";
    let links = extract_wikilinks(text);
    assert_eq!(links, vec!["Architecture Overview", "Design"]);

    let mut graph = BacklinkGraph::new();
    let doc1 = Uuid::new_v4();
    let doc2 = Uuid::new_v4();

    graph.update_document(doc1, &["PageA".into(), "PageB".into()]);
    graph.update_document(doc2, &["PageB".into(), "PageC".into()]);

    let backlinks_b = graph.get_backlinks("PageB");
    assert_eq!(backlinks_b.len(), 2);
    assert!(backlinks_b.contains(&doc1));
    assert!(backlinks_b.contains(&doc2));

    let backlinks_a = graph.get_backlinks("PageA");
    assert_eq!(backlinks_a.len(), 1);
    assert_eq!(backlinks_a[0], doc1);

    // After removing doc1
    graph.remove_document(&doc1);
    assert_eq!(graph.get_backlinks("PageA").len(), 0);
    assert_eq!(graph.get_backlinks("PageB").len(), 1);
}

#[test]
fn inverted_index_bm25_and_counts() {
    let mut index = InvertedIndex::new();
    let doc1 = Uuid::new_v4();
    let doc2 = Uuid::new_v4();

    index.index_document(doc1, "rust distributed systems storage engine");
    index.index_document(doc2, "rust consensus distributed algorithms");

    let counts = index.search_term_count("distributed storage");
    assert_eq!(counts.get(&doc1), Some(&2));
    assert_eq!(counts.get(&doc2), Some(&1));

    let bm25_hits = index.search_bm25("storage engine", 5);
    assert!(!bm25_hits.is_empty());
    assert_eq!(bm25_hits[0].0, doc1);

    // Verify postings
    assert_eq!(index.postings("distributed").unwrap().len(), 2);
    assert_eq!(index.postings("storage").unwrap().len(), 1);
}

#[test]
fn retrieval_context_assembler_budget() {
    let doc1 = Uuid::new_v4();
    let doc2 = Uuid::new_v4();

    let docs = vec![
        (&doc1, "doc1.md", "Doc One", "Short content for document one."),
        (
            &doc2,
            "doc2.md",
            "Doc Two",
            "Longer content for document two that contains many more words to test the truncation limit of our context budget assembler.",
        ),
    ];

    assert!(estimate_tokens("hello world") > 0);
    let assembler = ContextAssembler::new(50);
    let ctx = assembler.assemble(docs);
    assert!(!ctx.items.is_empty());
    assert!(ctx.total_tokens <= 50);

    let rendered = ctx.render_markdown();
    assert!(rendered.contains("### Document: Doc One (doc1.md)"));
}

#[test]
fn crate_metadata() {
    assert_eq!(crayon_knowledge::crate_name(), "crayon-knowledge");
}
