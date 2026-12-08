use anyhow::{bail, Result};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
enum EditOp {
    Insert { offset: usize, text: String },
    Delete { offset: usize, deleted: String },
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TextBuffer {
    content: String,
    undo_stack: Vec<EditOp>,
    redo_stack: Vec<EditOp>,
}

impl TextBuffer {
    pub fn new(initial: impl Into<String>) -> Self {
        Self {
            content: initial.into(),
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
        }
    }

    pub fn as_str(&self) -> &str {
        &self.content
    }

    pub fn len(&self) -> usize {
        self.content.len()
    }

    pub fn is_empty(&self) -> bool {
        self.content.is_empty()
    }

    pub fn line_count(&self) -> usize {
        if self.content.is_empty() {
            1
        } else {
            self.content.bytes().filter(|&b| b == b'\n').count() + 1
        }
    }

    pub fn line_offset(&self, line_idx: usize) -> Result<usize> {
        if line_idx == 0 {
            return Ok(0);
        }
        let mut current_line = 0usize;
        for (idx, b) in self.content.bytes().enumerate() {
            if b == b'\n' {
                current_line += 1;
                if current_line == line_idx {
                    return Ok(idx + 1);
                }
            }
        }
        bail!("line index {} out of bounds", line_idx)
    }

    pub fn offset_to_line_col(&self, offset: usize) -> Result<(usize, usize)> {
        if offset > self.content.len() || !self.content.is_char_boundary(offset) {
            bail!("invalid UTF-8 char boundary offset {}", offset);
        }
        let prefix = &self.content[..offset];
        let line = prefix.bytes().filter(|&b| b == b'\n').count();
        let line_start = prefix.rfind('\n').map(|i| i + 1).unwrap_or(0);
        let col = prefix[line_start..].chars().count();
        Ok((line, col))
    }

    pub fn insert(&mut self, offset: usize, text: &str) -> Result<()> {
        if offset > self.content.len() || !self.content.is_char_boundary(offset) {
            bail!("invalid UTF-8 insert offset {}", offset);
        }
        if text.is_empty() {
            return Ok(());
        }
        self.content.insert_str(offset, text);
        self.undo_stack.push(EditOp::Insert {
            offset,
            text: text.to_string(),
        });
        self.redo_stack.clear();
        Ok(())
    }

    pub fn delete(&mut self, offset: usize, len: usize) -> Result<String> {
        let end = offset.saturating_add(len);
        if offset > self.content.len()
            || end > self.content.len()
            || !self.content.is_char_boundary(offset)
            || !self.content.is_char_boundary(end)
        {
            bail!("invalid UTF-8 delete range {}..{}", offset, end);
        }
        if len == 0 {
            return Ok(String::new());
        }
        let deleted: String = self.content.drain(offset..end).collect();
        self.undo_stack.push(EditOp::Delete {
            offset,
            deleted: deleted.clone(),
        });
        self.redo_stack.clear();
        Ok(deleted)
    }

    pub fn undo(&mut self) -> bool {
        let Some(op) = self.undo_stack.pop() else {
            return false;
        };
        match &op {
            EditOp::Insert { offset, text } => {
                let end = offset + text.len();
                self.content.drain(*offset..end);
            }
            EditOp::Delete { offset, deleted } => {
                self.content.insert_str(*offset, deleted);
            }
        }
        self.redo_stack.push(op);
        true
    }

    pub fn redo(&mut self) -> bool {
        let Some(op) = self.redo_stack.pop() else {
            return false;
        };
        match &op {
            EditOp::Insert { offset, text } => {
                self.content.insert_str(*offset, text);
            }
            EditOp::Delete { offset, deleted } => {
                let end = offset + deleted.len();
                self.content.drain(*offset..end);
            }
        }
        self.undo_stack.push(op);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;

    #[test]
    fn utf8_insert_delete_undo_redo() {
        let mut buf = TextBuffer::new("hello 🌍\nworld");
        assert_eq!(buf.line_count(), 2);
        let second_line = buf.line_offset(1).unwrap();
        buf.insert(second_line, "🦀 ").unwrap();
        assert_eq!(buf.as_str(), "hello 🌍\n🦀 world");

        let deleted = buf.delete(second_line, "🦀 ".len()).unwrap();
        assert_eq!(deleted, "🦀 ");
        assert_eq!(buf.as_str(), "hello 🌍\nworld");

        assert!(buf.undo());
        assert_eq!(buf.as_str(), "hello 🌍\n🦀 world");
        assert!(buf.undo());
        assert_eq!(buf.as_str(), "hello 🌍\nworld");
        assert!(buf.redo());
        assert_eq!(buf.as_str(), "hello 🌍\n🦀 world");
    }

    #[test]
    fn ten_thousand_line_edit_latency() {
        let mut initial = String::with_capacity(10_000 * 32);
        for i in 0..10_000 {
            initial.push_str(&format!("line {:05}: crayon desktop buffer\n", i));
        }
        let mut buf = TextBuffer::new(initial);
        assert_eq!(buf.line_count(), 10_001);

        let start = Instant::now();
        let mid_offset = buf.line_offset(5_000).unwrap();
        buf.insert(mid_offset, "// inserted comment\n").unwrap();
        assert_eq!(buf.line_count(), 10_002);
        buf.delete(mid_offset, "// inserted comment\n".len()).unwrap();
        assert!(buf.undo());
        assert!(buf.redo());
        let elapsed = start.elapsed();

        assert!(
            elapsed.as_millis() < 250,
            "10,000-line edit latency too high: {:?}",
            elapsed
        );
    }
}
