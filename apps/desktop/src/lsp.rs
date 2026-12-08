use anyhow::{anyhow, bail, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LspDiagnostic {
    pub uri: String,
    pub line: u32,
    pub character: u32,
    pub severity: u8,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JsonRpcMessage {
    pub jsonrpc: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub method: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<Value>,
}

pub fn encode_lsp_frame<T: Serialize>(payload: &T) -> Result<Vec<u8>> {
    let body = serde_json::to_vec(payload)?;
    let header = format!("Content-Length: {}\r\n\r\n", body.len());
    let mut frame = Vec::with_capacity(header.len() + body.len());
    frame.extend_from_slice(header.as_bytes());
    frame.extend_from_slice(&body);
    Ok(frame)
}

pub fn decode_lsp_frame(input: &[u8]) -> Result<(Value, usize)> {
    let header_end = input
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .ok_or_else(|| anyhow!("incomplete LSP frame header"))?;
    let header_str = std::str::from_utf8(&input[..header_end])?;
    let mut content_length: Option<usize> = None;
    for line in header_str.split("\r\n") {
        if let Some((name, val)) = line.split_once(':') {
            if name.trim().eq_ignore_ascii_case("Content-Length") {
                content_length = Some(val.trim().parse::<usize>()?);
            }
        }
    }
    let len = content_length.ok_or_else(|| anyhow!("missing Content-Length header"))?;
    let body_start = header_end + 4;
    let body_end = body_start.saturating_add(len);
    if input.len() < body_end {
        bail!(
            "incomplete LSP frame body: expected {} bytes, got {}",
            len,
            input.len().saturating_sub(body_start)
        );
    }
    let value: Value = serde_json::from_slice(&input[body_start..body_end])?;
    Ok((value, body_end))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lsp_frame_roundtrip_and_diagnostic_serde() {
        let diag = LspDiagnostic {
            uri: "file:///workspace/src/main.rs".to_string(),
            line: 42,
            character: 7,
            severity: 1,
            message: "unused variable `x`".to_string(),
        };
        let frame = encode_lsp_frame(&diag).unwrap();
        let (decoded_val, consumed) = decode_lsp_frame(&frame).unwrap();
        assert_eq!(consumed, frame.len());
        let decoded: LspDiagnostic = serde_json::from_value(decoded_val).unwrap();
        assert_eq!(decoded, diag);
    }
}
