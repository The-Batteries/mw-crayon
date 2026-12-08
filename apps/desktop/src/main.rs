//! CRAYON Desktop Shell & IDE Workspace Entrypoint (`apps/desktop`, M04/M12).

pub mod buffer;
pub mod git;
pub mod lsp;

use crayon_knowledge::KnowledgeVault;
use crayon_work::default_transition_table;

pub fn initialize_desktop_workspace() -> anyhow::Result<(usize, usize)> {
    let transitions = default_transition_table().len();
    let mut vault = KnowledgeVault::new(".");
    vault.upsert_markdown(
        "welcome.md",
        "MoonWitness Desktop Shell",
        "Connected [[CRAYON]] desktop session.",
        vec!["desktop".into()],
    )?;
    let hits = vault.search("MoonWitness", 5);
    Ok((transitions, hits.len()))
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let (transitions, docs) = initialize_desktop_workspace()?;
    tracing::info!(transitions, docs, "crayon-desktop workspace initialized");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn desktop_initializes_work_and_knowledge_state() {
        let (transitions, hits) = initialize_desktop_workspace().unwrap();
        assert!(transitions > 0);
        assert_eq!(hits, 1);
    }

    #[test]
    fn test_buffer_line_col_conversion() {
        let buf = buffer::TextBuffer::new("line1\nline2\nline3");
        assert_eq!(buf.offset_to_line_col(0).unwrap(), (0, 0));
        assert_eq!(buf.offset_to_line_col(6).unwrap(), (1, 0));
    }

    #[test]
    fn test_lsp_missing_content_length() {
        let bad_frame = b"Invalid-Header: foo\r\n\r\n{}";
        let res = lsp::decode_lsp_frame(bad_frame);
        assert!(res.is_err());
    }

    #[test]
    fn test_git_empty_diff() {
        let stats = git::parse_unified_diff("").unwrap();
        assert!(stats.is_empty());
    }
}
