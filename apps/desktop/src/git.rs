use anyhow::{bail, Result};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiffHunk {
    pub old_start: usize,
    pub old_lines: usize,
    pub new_start: usize,
    pub new_lines: usize,
    pub added: usize,
    pub removed: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileDiffStat {
    pub old_path: String,
    pub new_path: String,
    pub added_lines: usize,
    pub removed_lines: usize,
    pub hunks: Vec<DiffHunk>,
}

impl FileDiffStat {
    pub fn path(&self) -> &str {
        if self.new_path != "/dev/null" && !self.new_path.is_empty() {
            &self.new_path
        } else {
            &self.old_path
        }
    }
}

fn clean_diff_path(raw: &str) -> String {
    let token = raw.split('\t').next().unwrap_or(raw).trim();
    if let Some(stripped) = token.strip_prefix("a/").or_else(|| token.strip_prefix("b/")) {
        stripped.to_string()
    } else {
        token.to_string()
    }
}

fn parse_range(spec: &str) -> Result<(usize, usize)> {
    let trimmed = spec
        .trim()
        .strip_prefix('-')
        .or_else(|| spec.trim().strip_prefix('+'))
        .unwrap_or(spec.trim());
    if let Some((start_s, count_s)) = trimmed.split_once(',') {
        Ok((start_s.parse()?, count_s.parse()?))
    } else {
        Ok((trimmed.parse()?, 1))
    }
}

fn parse_hunk_header(line: &str) -> Result<DiffHunk> {
    let rest = line
        .strip_prefix("@@ ")
        .ok_or_else(|| anyhow::anyhow!("invalid hunk header: {}", line))?;
    let end_idx = rest
        .find(" @@")
        .ok_or_else(|| anyhow::anyhow!("unterminated hunk header: {}", line))?;
    let ranges = &rest[..end_idx];
    let mut parts = ranges.split_whitespace();
    let old_part = parts
        .next()
        .ok_or_else(|| anyhow::anyhow!("missing old range in hunk"))?;
    let new_part = parts
        .next()
        .ok_or_else(|| anyhow::anyhow!("missing new range in hunk"))?;
    let (old_start, old_lines) = parse_range(old_part)?;
    let (new_start, new_lines) = parse_range(new_part)?;
    Ok(DiffHunk {
        old_start,
        old_lines,
        new_start,
        new_lines,
        added: 0,
        removed: 0,
    })
}

pub fn parse_unified_diff(diff_text: &str) -> Result<Vec<FileDiffStat>> {
    let mut files: Vec<FileDiffStat> = Vec::new();
    let mut pending_old_path: Option<String> = None;
    let mut in_hunk = false;

    for line in diff_text.lines() {
        if let Some(old_raw) = line.strip_prefix("--- ") {
            pending_old_path = Some(clean_diff_path(old_raw));
            in_hunk = false;
            continue;
        }
        if let Some(new_raw) = line.strip_prefix("+++ ") {
            let old_path = pending_old_path
                .take()
                .unwrap_or_else(|| clean_diff_path(new_raw));
            let new_path = clean_diff_path(new_raw);
            files.push(FileDiffStat {
                old_path,
                new_path,
                added_lines: 0,
                removed_lines: 0,
                hunks: Vec::new(),
            });
            in_hunk = false;
            continue;
        }
        if line.starts_with("@@ ") {
            let hunk = parse_hunk_header(line)?;
            let Some(current_file) = files.last_mut() else {
                bail!("encountered hunk header before file header");
            };
            current_file.hunks.push(hunk);
            in_hunk = true;
            continue;
        }
        if in_hunk {
            if let Some(current_file) = files.last_mut() {
                if line.starts_with('+') && !line.starts_with("+++") {
                    current_file.added_lines += 1;
                    if let Some(hunk) = current_file.hunks.last_mut() {
                        hunk.added += 1;
                    }
                } else if line.starts_with('-') && !line.starts_with("---") {
                    current_file.removed_lines += 1;
                    if let Some(hunk) = current_file.hunks.last_mut() {
                        hunk.removed += 1;
                    }
                }
            }
        }
    }

    Ok(files)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_multi_file_unified_diff() {
        let sample = "\
diff --git a/src/main.rs b/src/main.rs
--- a/src/main.rs
+++ b/src/main.rs
@@ -1,3 +1,4 @@
 fn main() {
-    println!(\"old\");
+    println!(\"new\");
+    println!(\"extra\");
 }
diff --git a/README.md b/README.md
--- a/README.md
+++ b/README.md
@@ -5 +5,2 @@
+# Title
+Body
";
        let stats = parse_unified_diff(sample).unwrap();
        assert_eq!(stats.len(), 2);
        assert_eq!(stats[0].path(), "src/main.rs");
        assert_eq!(stats[0].added_lines, 2);
        assert_eq!(stats[0].removed_lines, 1);
        assert_eq!(stats[1].path(), "README.md");
        assert_eq!(stats[1].added_lines, 2);
        assert_eq!(stats[1].removed_lines, 0);
    }
}
