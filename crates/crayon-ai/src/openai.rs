//! OpenAI Chat Completions protocol adapter.

use crate::canonical::{
    CanonicalMessage, CanonicalRequest, CanonicalResponse, CanonicalStreamEvent, CanonicalUsage,
    Capability,
    ContentPart, FinishReason, MessageRole, ProviderProtocol,
};
use crate::CrayonResult;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeSet;

/// OpenAI chat completion request (wire format).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenAIRequest {
    pub model: String,
    pub messages: Vec<OpenAIMessage>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_tokens: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stream: Option<bool>,
}

/// OpenAI chat message (wire format).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenAIMessage {
    pub role: String,
    pub content: Value,
}

/// OpenAI chat completion response (wire format).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenAIResponse {
    pub id: String,
    pub model: String,
    pub choices: Vec<OpenAIChoice>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub usage: Option<OpenAIUsage>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenAIChoice {
    pub index: u32,
    pub message: OpenAIMessage,
    pub finish_reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenAIUsage {
    pub prompt_tokens: u64,
    pub completion_tokens: u64,
    pub total_tokens: u64,
}

/// OpenAI SSE chat completion chunk (wire format).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenAIStreamChunk {
    pub id: String,
    pub model: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub system_fingerprint: Option<String>,
    pub choices: Vec<OpenAIStreamChoice>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenAIStreamChoice {
    pub index: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delta: Option<OpenAIStreamDelta>,
    pub finish_reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenAIStreamDelta {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
}

/// Converts a canonical request into an OpenAI wire request.
pub fn to_openai_request(req: &CanonicalRequest) -> CrayonResult<OpenAIRequest> {
    let messages = req
        .messages
        .iter()
        .map(|m| canonical_to_openai_message(m))
        .collect::<CrayonResult<Vec<_>>>()?;

    Ok(OpenAIRequest {
        model: req.model.clone(),
        messages,
        max_tokens: req.max_tokens,
        temperature: req.temperature,
        stream: Some(req.stream),
    })
}

/// Converts an OpenAI wire response into a canonical response.
pub fn from_openai_response(resp: OpenAIResponse) -> CrayonResult<CanonicalResponse> {
    let choice = resp
        .choices
        .into_iter()
        .next()
        .ok_or_else(|| crate::CrayonError::validation_field("choices", "missing choice"))?;
    let content = match choice.message.content {
        Value::String(s) => s,
        other => serde_json::to_string(&other).unwrap_or_default(),
    };
    let finish_reason = choice
        .finish_reason
        .as_deref()
        .map(openai_finish_reason)
        .unwrap_or(FinishReason::Stop);
    let usage = resp
        .usage
        .map(|u| CanonicalUsage {
            input_tokens: u.prompt_tokens,
            output_tokens: u.completion_tokens,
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

/// Converts a canonical stream event into OpenAI SSE chunk payloads.
pub fn to_openai_stream_events(
    request_id: &str,
    model: &str,
    event: CanonicalStreamEvent,
) -> Vec<OpenAIStreamChunk> {
    match event {
        CanonicalStreamEvent::Start { .. } => vec![OpenAIStreamChunk {
            id: request_id.to_string(),
            model: model.to_string(),
            system_fingerprint: None,
            choices: vec![OpenAIStreamChoice {
                index: 0,
                delta: Some(OpenAIStreamDelta {
                    role: Some("assistant".into()),
                    content: None,
                }),
                finish_reason: None,
            }],
        }],
        CanonicalStreamEvent::TextDelta { delta } => {
            vec![OpenAIStreamChunk {
                id: request_id.to_string(),
                model: model.to_string(),
                system_fingerprint: None,
                choices: vec![OpenAIStreamChoice {
                    index: 0,
                    delta: Some(OpenAIStreamDelta {
                        role: None,
                        content: Some(delta),
                    }),
                    finish_reason: None,
                }],
            }]
        }
        CanonicalStreamEvent::UsageDelta { .. } => vec![],
        CanonicalStreamEvent::Done { finish_reason } => {
            vec![OpenAIStreamChunk {
                id: request_id.to_string(),
                model: model.to_string(),
                system_fingerprint: None,
                choices: vec![OpenAIStreamChoice {
                    index: 0,
                    delta: None,
                    finish_reason: Some(finish_reason_to_openai(finish_reason)),
                }],
            }]
        }
    }
}

/// Parses OpenAI SSE chunk into canonical stream events.
pub fn from_openai_stream_chunk(
    chunk: OpenAIStreamChunk,
) -> Vec<CanonicalStreamEvent> {
    let mut events = Vec::new();
    for choice in chunk.choices {
        if let Some(delta) = choice.delta {
            if delta.role.is_some() || delta.content.is_some() {
                if let Some(content) = delta.content {
                    if !content.is_empty() {
                        events.push(CanonicalStreamEvent::TextDelta { delta: content });
                    }
                }
            }
        }
        if let Some(reason) = choice.finish_reason {
            events.push(CanonicalStreamEvent::Done {
                finish_reason: openai_finish_reason(&reason),
            });
        }
    }
    events
}

fn canonical_to_openai_message(m: &CanonicalMessage) -> CrayonResult<OpenAIMessage> {
    let role = openai_role(m.role);
    let content = parts_to_content(&m.parts);
    Ok(OpenAIMessage {
        role,
        content: Value::String(content),
    })
}

fn parts_to_content(parts: &[ContentPart]) -> String {
    parts
        .iter()
        .map(|p| match p {
            ContentPart::Text { text } => text.clone(),
            ContentPart::ToolCall {
                id,
                name,
                arguments_json,
            } => format!("<tool_call id=\"{id}\" name=\"{name}\">{arguments_json}</tool_call>"),
            ContentPart::ToolResult {
                tool_call_id,
                output,
                is_error,
            } => format!(
                "<tool_result id=\"{tool_call_id}\" error=\"{is_error}\">{output}</tool_result>"
            ),
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn openai_role(role: MessageRole) -> String {
    match role {
        MessageRole::System => "system",
        MessageRole::Developer => "developer",
        MessageRole::User => "user",
        MessageRole::Assistant => "assistant",
        MessageRole::Tool => "tool",
    }
    .to_string()
}

fn openai_finish_reason(reason: &str) -> FinishReason {
    match reason {
        "stop" => FinishReason::Stop,
        "length" => FinishReason::Length,
        "tool_calls" => FinishReason::ToolCalls,
        "content_filter" => FinishReason::ContentFilter,
        _ => FinishReason::Error,
    }
}

fn finish_reason_to_openai(reason: FinishReason) -> String {
    match reason {
        FinishReason::Stop => "stop",
        FinishReason::Length => "length",
        FinishReason::ToolCalls => "tool_calls",
        FinishReason::ContentFilter => "content_filter",
        FinishReason::Error => "error",
    }
    .to_string()
}

/// Capabilities advertised by the OpenAI adapter.
pub fn openai_capabilities() -> BTreeSet<Capability> {
    BTreeSet::from([Capability::Streaming, Capability::ToolCalling, Capability::JsonSchema])
}

impl ProviderProtocol {
    /// Returns true if this protocol is OpenAI Chat Completions.
    pub const fn is_openai(self) -> bool {
        matches!(self, ProviderProtocol::OpenAiChatCompletions)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn round_trip_request_and_response() {
        let canonical = CanonicalRequest {
            canonical_version: 1,
            model: "gpt-4.1".into(),
            messages: vec![CanonicalMessage {
                role: MessageRole::User,
                parts: vec![ContentPart::Text {
                    text: "hello".into(),
                }],
            }],
            max_tokens: Some(100),
            temperature: Some(0.7),
            stream: false,
            required_capabilities: BTreeSet::new(),
            passthrough: Default::default(),
            inbound_protocol: ProviderProtocol::OpenAiChatCompletions,
        };

        let req = to_openai_request(&canonical).unwrap();
        assert_eq!(req.model, "gpt-4.1");
        assert_eq!(req.messages.len(), 1);
        assert_eq!(req.messages[0].role, "user");

        let resp = OpenAIResponse {
            id: "cmpl_1".into(),
            model: "gpt-4.1".into(),
            choices: vec![OpenAIChoice {
                index: 0,
                message: OpenAIMessage {
                    role: "assistant".into(),
                    content: Value::String("hi".into()),
                },
                finish_reason: Some("stop".into()),
            }],
            usage: Some(OpenAIUsage {
                prompt_tokens: 10,
                completion_tokens: 5,
                total_tokens: 15,
            }),
        };

        let canon = from_openai_response(resp).unwrap();
        assert_eq!(canon.content, "hi");
        assert_eq!(canon.finish_reason, FinishReason::Stop);
        assert_eq!(canon.usage.input_tokens, 10);
        assert_eq!(canon.usage.output_tokens, 5);
    }

    #[test]
    fn stream_chunk_conversion() {
        let events = to_openai_stream_events(
            "req_1",
            "gpt-4.1",
            CanonicalStreamEvent::TextDelta {
                delta: "world".into(),
            },
        );
        assert_eq!(events.len(), 1);
        let content = &events[0].choices[0].delta.as_ref().unwrap().content;
        assert_eq!(content.as_deref(), Some("world"));

        let done = to_openai_stream_events(
            "req_1",
            "gpt-4.1",
            CanonicalStreamEvent::Done {
                finish_reason: FinishReason::Stop,
            },
        );
        assert_eq!(done[0].choices[0].finish_reason.as_deref(), Some("stop"));

        let parsed = from_openai_stream_chunk(done[0].clone());
        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0], CanonicalStreamEvent::Done {
            finish_reason: FinishReason::Stop,
        });
    }

    #[test]
    fn inbound_normalization_matches_canonical_module() {
        let payload = json!({
            "model": "gpt-4.1",
            "messages": [{"role": "user", "content": "ping"}],
            "seed": 42,
        });
        let canon = crate::canonical::normalize_openai_inbound(&payload).unwrap();
        let req = to_openai_request(&canon).unwrap();
        assert_eq!(req.model, "gpt-4.1");
    }
}

