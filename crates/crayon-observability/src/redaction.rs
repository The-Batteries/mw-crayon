//! Secret redaction: bearer tokens, API keys, private keys, and credential key-value pairs.

/// Sensitive key names recognized by the key-value scrubber (lowercased match).
const SENSITIVE_KEYS: &[&str] = &[
    "password",
    "passwd",
    "secret",
    "token",
    "api_key",
    "apikey",
    "access_key",
    "secret_key",
    "private_key",
    "authorization",
    "auth",
    "bearer",
    "credential",
    "credentials",
    "session",
    "session_id",
];

/// Prefixes that mark a whole token as a secret (lowercased match).
const SENSITIVE_PREFIXES: &[&str] = &["sk-", "ghp_", "gho_", "xoxb-", "xoxa-", "xoxp-", "github_pat_"];

fn is_sensitive_key(key: &str) -> bool {
    let k = key.trim().trim_matches(|c| c == '"' || c == '\'').to_ascii_lowercase();
    SENSITIVE_KEYS.iter().any(|s| *s == k) || k.contains("token") || k.contains("secret") || k.contains("password")
}

fn is_sensitive_token(lower: &str) -> bool {
    SENSITIVE_PREFIXES.iter().any(|p| lower.starts_with(p))
        || lower.contains("password=")
        || lower.contains("secret=")
        || lower.contains("token=")
        || lower.contains("api_key=")
        || lower.contains("apikey=")
        || lower.contains("bearer ")
}

/// Replaces the value of a sensitive key-value pair, leaving non-sensitive pairs intact.
///
/// Recognizes `key=value` and `key: value` forms (optionally quoted values).
pub fn redact_kv_pair(key: &str, value: &str) -> String {
    if is_sensitive_key(key) {
        "[REDACTED]".to_string()
    } else {
        value.to_string()
    }
}

/// Scrubs sensitive key-value pairs embedded in free-form text while preserving
/// non-sensitive pairs and overall wording.
pub fn scrub_kv_pairs(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let bytes: Vec<char> = input.chars().collect();
    let mut i = 0usize;
    while i < bytes.len() {
        // Attempt to parse `key (=|:) value` starting at `i`.
        let start = i;
        let mut j = i;
        // key: word chars until a separator
        while j < bytes.len() && (bytes[j].is_alphanumeric() || bytes[j] == '_' || bytes[j] == '-' || bytes[j] == '.') {
            j += 1;
        }
        if j > start && j < bytes.len() {
            let key: String = bytes[start..j].iter().collect();
            let sep_idx = j;
            let sep = bytes[sep_idx];
            let is_kv = sep == '=' || sep == ':';
            if is_kv && is_sensitive_key(&key) {
                // find value extent
                let mut v = sep_idx + 1;
                if v < bytes.len() && bytes[v] == ' ' {
                    v += 1;
                }
                let quote = if v < bytes.len() && (bytes[v] == '"' || bytes[v] == '\'') {
                    let q = bytes[v];
                    v += 1;
                    Some(q)
                } else {
                    None
                };
                let vstart = v;
                while v < bytes.len() {
                    let c = bytes[v];
                    if let Some(q) = quote {
                        if c == q {
                            v += 1;
                            break;
                        }
                    } else if c == ' ' || c == ',' || c == ';' || c == '\n' || c == '\t' {
                        break;
                    }
                    v += 1;
                }
                if v > vstart {
                    out.push_str(&key);
                    out.push(sep);
                    out.push_str("[REDACTED]");
                    i = v;
                    continue;
                }
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    out
}

/// Redacts bearer tokens, `sk-...` API keys, private keys, and credential pairs in log text.
pub fn redact_secrets(input: &str) -> String {
    let scrubbed = scrub_kv_pairs(input);
    let mut out = String::with_capacity(scrubbed.len());
    let tokens: Vec<&str> = scrubbed.split_whitespace().collect();
    for (i, tok) in tokens.iter().enumerate() {
        if i > 0 {
            out.push(' ');
        }
        let lower = tok.to_ascii_lowercase();
        if is_sensitive_token(&lower) || lower.starts_with("sk-[redacted]") {
            out.push_str("[REDACTED]");
        } else {
            out.push_str(tok);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kv_scrubber_redacts_sensitive_pairs_only() {
        let s = scrub_kv_pairs("user=alice password=hunter2 env=prod");
        assert!(!s.contains("hunter2"));
        assert!(s.contains("user=alice"));
        assert!(s.contains("env=prod"));
        assert!(s.contains("password=[REDACTED]"));
    }

    #[test]
    fn redact_secrets_masks_token_prefixes() {
        let s = redact_secrets("key sk-abc123 and ghp_xyz ok");
        assert!(!s.contains("sk-abc123"));
        assert!(!s.contains("ghp_xyz"));
    }
}
