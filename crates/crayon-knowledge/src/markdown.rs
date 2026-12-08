use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Heading {
    pub level: usize,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ParsedMarkdown {
    pub frontmatter: BTreeMap<String, String>,
    pub title: Option<String>,
    pub tags: Vec<String>,
    pub headings: Vec<Heading>,
    pub body: String,
}

/// Parses frontmatter delimited by `---` at the beginning of content.
/// Returns parsed key-value pairs and the remaining body slice.
pub fn parse_frontmatter(content: &str) -> (BTreeMap<String, String>, &str) {
    let trimmed = content.trim_start();
    if !trimmed.starts_with("---") {
        return (BTreeMap::new(), content);
    }

    // Must be on its own line
    let rest_after_fence = &trimmed[3..];
    let Some(first_newline) = rest_after_fence.find('\n') else {
        return (BTreeMap::new(), content);
    };

    let fence_trailer = rest_after_fence[..first_newline].trim();
    if !fence_trailer.is_empty() {
        return (BTreeMap::new(), content);
    }

    let yaml_content = &rest_after_fence[first_newline + 1..];
    let Some(closing_idx) = yaml_content.find("\n---") else {
        return (BTreeMap::new(), content);
    };

    let fm_text = &yaml_content[..closing_idx];
    let after_closing = &yaml_content[closing_idx + 4..];
    let body = after_closing.strip_prefix("\r\n").unwrap_or_else(|| {
        after_closing.strip_prefix('\n').unwrap_or(after_closing)
    });

    let mut frontmatter = BTreeMap::new();
    for line in fm_text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some((key, val)) = line.split_once(':') {
            let key = key.trim().to_string();
            let val = val.trim().trim_matches(|c| c == '\'' || c == '"').to_string();
            frontmatter.insert(key, val);
        }
    }

    (frontmatter, body)
}

/// Extracts headings (`# H1` through `###### H6`) from Markdown text.
pub fn extract_headings(content: &str) -> Vec<Heading> {
    let mut headings = Vec::new();
    for line in content.lines() {
        let trimmed = line.trim();
        if !trimmed.starts_with('#') {
            continue;
        }
        let hashes = trimmed.chars().take_while(|&c| c == '#').count();
        if (1..=6).contains(&hashes) {
            let rest = trimmed[hashes..].trim();
            if !rest.is_empty() {
                headings.push(Heading {
                    level: hashes,
                    text: rest.to_string(),
                });
            }
        }
    }
    headings
}

/// Parses a markdown document, extracting frontmatter, headings, title, and tags.
pub fn parse_markdown(content: &str) -> ParsedMarkdown {
    let (frontmatter, body) = parse_frontmatter(content);
    let headings = extract_headings(body);

    let title = frontmatter
        .get("title")
        .cloned()
        .or_else(|| headings.iter().find(|h| h.level == 1).map(|h| h.text.clone()));

    let tags = frontmatter
        .get("tags")
        .map(|raw| {
            let inner = raw.trim().trim_matches(|c| c == '[' || c == ']');
            inner
                .split(',')
                .map(|s| s.trim().trim_matches(|c| c == '\'' || c == '"').to_string())
                .filter(|s| !s.is_empty())
                .collect()
        })
        .unwrap_or_default();

    ParsedMarkdown {
        frontmatter,
        title,
        tags,
        headings,
        body: body.to_string(),
    }
}
