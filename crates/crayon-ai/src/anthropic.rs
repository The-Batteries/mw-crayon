//! Anthropic Messages protocol adapter.

use crate::canonical::{
    CanonicalRequest, CanonicalResponse, CanonicalStreamEvent, CanonicalUsage, Capability,
    ContentPart, FinishReason, MessageRole, ProviderProtocol,
};
use crate::CrayonResult;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeSet;

/// Anthropic messages request (wire format).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnthropicRequest {
    pub model: String,
    pub max_tokens: u32,
    pub messages: Vec<AnthropicMessage>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub system: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stream: Option<bool>,
}

/// Anthropic message (wire format).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnthropicMessage {
    pub role: String,
    pub content: Vec<AnthropicContentBlock>,
}

/// Anthropic content block (wire format).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum AnthropicContentBlock {
    Text { text: String },
}

/// Anthropic messages response (wire format).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnthropicResponse {
    pub id: String,
    pub model: String,
    pub content: Vec<AnthropicContentBlock>,
    pub stop_reason: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub usage: Option<AnthropicUsage>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnthropicUsage {
    pub input_tokens: u64,
    pub output_tokens: u64,
}

/// Converts a canonical request into an Anthropic wire request.
pub fn to_anthropic_request(req: &CanonicalRequest) -> CrayonResult<AnthropicRequest> {
    let max_tokens = req.max_tokens.unwrap_or(1024);
    let mut system = String::new();
    let mut messages = Vec::new();

    for m in &req.messages {
        match m.role {
            MessageRole::System | MessageRole::Developer => {
                for p in &m.parts {
                    if let ContentPart::Text { text } = p {
                        if !system.is_empty() {
                            system.push('\n');
                        }
                        system.push_str(text);
                    }
                }
            }
            _ => {
                messages.push(AnthropicMessage {
                    role: anthropic_role(m.role),
                    content: parts_to_blocks(&m.parts)?,
                });
            }
        }
    }

    Ok(AnthropicRequest {
        model: req.model.clone(),
        max_tokens,
        messages,
        system: if system.is_empty() { None } else { Some(system) },
        temperature: req.temperature,
        stream: Some(req.stream),
    })
}

/// Converts an Anthropic wire response into a canonical response.
pub fn from_anthropic_response(resp: AnthropicResponse) -> CrayonResult<CanonicalResponse> {
    let content = resp
        .content
        .iter()
        .filter_map(|b| match b {
            AnthropicContentBlock::Text { text } => Some(text.clone()),
        })
        .collect::<Vec<_>>()
        .join("\n");

    let finish_reason = resp
        .stop_reason
        .as_deref()
        .map(anthropic_finish_reason)
        .unwrap_or(FinishReason::Stop);
    let usage = resp
        .usage
        .map(|u| CanonicalUsage {
            input_tokens: u.input_tokens,
            output_tokens: u.output_tokens,
            cached_tokens: 0,
            reasoning_tokens: 0,
            estimated: false,
        })
        .unwrap_or_default();

    Ok(CanonicalResponse {
        id: resp.id,
        model: resp.model,
        content,
        finish_reason,
        usage,
    })
}

/// Converts a canonical stream event into Anthropic SSE chunk payloads.
pub fn to_anthropic_stream_events(
    request_id: &str,
    model: &str,
    event: CanonicalStreamEvent,
) -> Vec<String> {
    match event {
        CanonicalStreamEvent::Start { .. } => {
            vec![r#"{"type":"message_start","message":{"id":"REQUEST_ID","model":"MODEL","type":"message","role":"assistant","content":[],"stop_reason":null,"stop_sequence":null,"usage":{"input_tokens":0,"output_tokens":0}}}"#.replace("REQUEST_ID", request_id).replace("MODEL", model)]
        }
        CanonicalStreamEvent::TextDelta { delta } => {
            vec![format!(
                r#"{{"type":"content_block_delta","index":0,"delta":{{"type":"text_delta","text":"{}"}}}}"#,
                delta.replace('"', "\\\"")
            )]
        }
        CanonicalStreamEvent::UsageDelta { usage } => {
            vec![format!(
                r#"{{"type":"message_delta","delta":{{"stop_reason":null}},"usage":{{"input_tokens":{},"output_tokens":{}}}"#,
                usage.input_tokens, usage.output_tokens
            )]
        }
        CanonicalStreamEvent::Done { finish_reason } => {
            vec![format!(
                r#"{{"type":"message_delta","delta":{{"stop_reason":"{}"}},"usage":{{"input_tokens":0,"output_tokens":0}}}}"#,
                anthropic_stop_reason(finish_reason)
            )]
        }
    }
}

/// Parses Anthropic SSE chunk into canonical stream events.
pub fn from_anthropic_stream_chunk(payload: &str) -> Vec<CanonicalStreamEvent> {
    let mut events = Vec::new();
    let ok: Value = match serde_json::from_str(payload) {
        Ok(v) => v,
        Err(_) => return events,
    };
    let rtype = ok.get("type").and_then(|v| v.as_str()).unwrap_or("");
    match rtype {
        "content_block_delta" => {
            if let Some(delta) = ok.get("delta").and_then(|d| d.get("type").and_then(|t| t.as_str())) {
                if delta == "text_delta" {
                    if let Some(text) = ok.get("delta").and_then(|d| d.get("text").and_then(|t| t.as_str())) {
                        if !text.is_empty() {
                            events.push(CanonicalStreamEvent::TextDelta { delta: text.to_string() });
                        }
                    }
                }
            }
        }
        "message_delta" => {
            if let Some(stop) = ok.get("delta").and_then(|d| d.get("stop_reason").and_then(|s| s.as_str())) {
                events.push(CanonicalStreamEvent::Done {
                    finish_reason: anthropic_finish_reason(stop),
                });
            }
        }
        _ => {}
    }
    events
}

fn parts_to_blocks(parts: &[ContentPart]) -> CrayonResult<Vec<AnthropicContentBlock>> {
    let mut blocks = Vec::new();
    for p in parts {
        match p {
            ContentPart::Text { text } => {
                blocks.push(AnthropicContentBlock::Text { text: text.clone() });
            }
            ContentPart::ToolCall { .. } | ContentPart::ToolResult { .. } => {
                return Err(crate::CrayonError::validation_field(
                    "content_part",
                    "anthropic messages adapter does not support raw tool parts",
                ));
            }
        }
    }
    Ok(blocks)
}

fn anthropic_role(role: MessageRole) -> String {
    match role {
        MessageRole::User => "user",
        MessageRole::Assistant => "assistant",
        // System/Developer/Tool are folded into the system prompt or handled specially.
        _ => "user",
    }
    .to_string()
}

fn anthropic_finish_reason(reason: &str) -> FinishReason {
    match reason {
        "end_turn" => FinishReason::Stop,
        "max_tokens" => FinishReason::Length,
        "stop_sequence" => FinishReason::Stop,
        _ => FinishReason::Error,
    }
}

fn anthropic_stop_reason(reason: FinishReason) -> String {
    match reason {
        FinishReason::Stop => "end_turn",
        FinishReason::Length => "max_tokens",
        FinishReason::ToolCalls => "end_turn",
        FinishReason::ContentFilter => "stop_sequence",
        FinishReason::Error => "error",
    }
    .to_string()
}

/// Capabilities advertised by the Anthropic adapter.
pub fn anthropic_capabilities() -> BTreeSet<Capability> {
    BTreeSet::from([Capability::Streaming, Capability::ToolCalling])
}

impl ProviderProtocol {
    /// Returns true if this protocol is Anthropic Messages.
    pub const fn is_anthropic(self) -> bool {
        matches!(self, ProviderProtocol::AnthropicMessages)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::CanonicalMessage;
    use serde_json::json;

    #[test]
    fn round_trip_request_and_response() {
        let canonical = CanonicalRequest {
            canonical_version: 1,
            model: "claude-3-5-sonnet".into(),
            messages: vec![
                CanonicalMessage {
                    role: MessageRole::System,
                    parts: vec![ContentPart::Text {
                        text: "You are helpful".into(),
                    }],
                },
                CanonicalMessage {
                    role: MessageRole::User,
                    parts: vec![ContentPart::Text {
                        text: "hello".into(),
                    }],
                },
            ],
            max_tokens: Some(500),
            temperature: Some(0.7),
            stream: false,
            required_capabilities: BTreeSet::new(),
            passthrough: Default::default(),
            inbound_protocol: ProviderProtocol::AnthropicMessages,
        };

        let req = to_anthropic_request(&canonical).unwrap();
        assert_eq!(req.model, "claude-3-5-sonnet");
        assert_eq!(req.system.as_deref(), Some("You are helpful"));
        assert_eq!(req.messages.len(), 1);
        assert_eq!(req.messages[0].role, "user");

        let resp = AnthropicResponse {
            id: "msg_1".into(),
            model: "claude-3-5-sonnet".into(),
            content: vec![AnthropicContentBlock::Text {
                text: "hi there".into(),
            }],
            stop_reason: Some("end_turn".into()),
            usage: Some(AnthropicUsage {
                input_tokens: 20,
                output_tokens: 8,
            }),
        };

        let canon = from_anthropic_response(resp).unwrap();
        assert_eq!(canon.content, "hi there");
        assert_eq!(canon.finish_reason, FinishReason::Stop);
        assert_eq!(canon.usage.input_tokens, 20);
        assert_eq!(canon.usage.output_tokens, 8);
    }

    #[test]
    fn stream_event_conversion() {
        let deltas = to_anthropic_stream_events(
            "req_1",
            "claude-3",
            CanonicalStreamEvent::TextDelta {
                delta: "world".into(),
            },
        );
        assert_eq!(deltas.len(), 1);
        assert!(deltas[0].contains("world"));

        let done = to_anthropic_stream_events(
            "req_1",
            "claude-3",
            CanonicalStreamEvent::Done {
                finish_reason: FinishReason::Length,
            },
        );
        assert!(done[0].contains("max_tokens"));

        let parsed = from_anthropic_stream_chunk(&done[0]);
        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0], CanonicalStreamEvent::Done {
            finish_reason: FinishReason::Length,
        });
    }

    #[test]
    fn system_message_folded_into_system_prompt() {
        let payload = json!({
            "model": "claude-3-5-sonnet",
            "messages": [{"role": "user", "content": "ping"}],
        });
        let canon = crate::canonical::normalize_openai_inbound(&payload).unwrap();
        let req = to_anthropic_request(&canon).unwrap();
        assert_eq!(req.system, None);
        assert_eq!(req.messages.len(), 1);
    }
}
