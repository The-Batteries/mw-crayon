//! Canonical request/response schema (zero silent drops).

use crate::CrayonResult;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProviderProtocol {
    OpenAiChatCompletions,
    AnthropicMessages,
    GeminiGenerateContent,
    OpenAiResponses,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MessageRole {
    System,
    Developer,
    User,
    Assistant,
    Tool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ContentPart {
    Text { text: String },
    ToolCall { id: String, name: String, arguments_json: String },
    ToolResult { tool_call_id: String, output: String, is_error: bool },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CanonicalMessage {
    pub role: MessageRole,
    pub parts: Vec<ContentPart>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Capability {
    Streaming,
    ToolCalling,
    JsonSchema,
    Reasoning,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CanonicalRequest {
    pub canonical_version: u32,
    pub model: String,
    pub messages: Vec<CanonicalMessage>,
    pub max_tokens: Option<u32>,
    pub temperature: Option<f32>,
    pub stream: bool,
    pub required_capabilities: BTreeSet<Capability>,
    /// Passthrough fields are only forwarded when inbound and outbound protocols match.
    pub passthrough: BTreeMap<String, serde_json::Value>,
    pub inbound_protocol: ProviderProtocol,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FinishReason {
    Stop,
    Length,
    ToolCalls,
    ContentFilter,
    Error,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct CanonicalUsage {
    pub input_tokens: u64,
    pub output_tokens: u64,
    pub cached_tokens: u64,
    pub reasoning_tokens: u64,
    pub estimated: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CanonicalResponse {
    pub id: String,
    pub model: String,
    pub content: String,
    pub finish_reason: FinishReason,
    pub usage: CanonicalUsage,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "event", rename_all = "snake_case")]
pub enum CanonicalStreamEvent {
    Start { request_id: String, model: String },
    TextDelta { delta: String },
    UsageDelta { usage: CanonicalUsage },
    Done { finish_reason: FinishReason },
}

/// Validates protocol conversion boundaries and refuses cross-protocol silent passthrough drops.
pub fn validate_egress_conversion(
    req: &CanonicalRequest,
    outbound: ProviderProtocol,
    supported: &BTreeSet<Capability>,
) -> CrayonResult<()> {
    for cap in &req.required_capabilities {
        if !supported.contains(cap) {
            return Err(crate::CrayonError::validation_field(
                "required_capabilities",
                format!("outbound protocol {outbound:?} lacks required capability {cap:?}"),
            ));
        }
    }
    if !req.passthrough.is_empty() && req.inbound_protocol != outbound {
        return Err(crate::CrayonError::validation_field(
            "passthrough",
            format!(
                "refusing silent drop of passthrough fields across protocols ({:?} -> {:?})",
                req.inbound_protocol, outbound
            ),
        ));
    }
    Ok(())
}

pub fn normalize_openai_inbound(payload: &serde_json::Value) -> CrayonResult<CanonicalRequest> {
    let model = payload
        .get("model")
        .and_then(|v| v.as_str())
        .filter(|s| !s.trim().is_empty())
        .ok_or_else(|| crate::CrayonError::validation_field("model", "missing non-empty model"))?;
    let msgs = payload
        .get("messages")
        .and_then(|v| v.as_array())
        .ok_or_else(|| crate::CrayonError::validation_field("messages", "messages array required"))?;

    let mut canonical_msgs = Vec::with_capacity(msgs.len());
    for m in msgs {
        let role_str = m.get("role").and_then(|r| r.as_str()).unwrap_or("user");
        let role = match role_str {
            "system" => MessageRole::System,
            "developer" => MessageRole::Developer,
            "user" => MessageRole::User,
            "assistant" => MessageRole::Assistant,
            "tool" => MessageRole::Tool,
            other => {
                return Err(crate::CrayonError::validation_field(
                    "messages.role",
                    format!("unsupported role `{other}`"),
                ));
            }
        };
        let text = m
            .get("content")
            .and_then(|c| c.as_str())
            .unwrap_or_default()
            .to_string();
        canonical_msgs.push(CanonicalMessage {
            role,
            parts: vec![ContentPart::Text { text }],
        });
    }

    let stream = payload
        .get("stream")
        .and_then(|s| s.as_bool())
        .unwrap_or(false);
    let mut caps = BTreeSet::new();
    if stream {
        caps.insert(Capability::Streaming);
    }

    let known = ["model", "messages", "max_tokens", "temperature", "stream"];
    let mut passthrough = BTreeMap::new();
    if let Some(obj) = payload.as_object() {
        for (k, v) in obj {
            if !known.contains(&k.as_str()) {
                passthrough.insert(k.clone(), v.clone());
            }
        }
    }

    Ok(CanonicalRequest {
        canonical_version: 1,
        model: model.to_string(),
        messages: canonical_msgs,
        max_tokens: payload
            .get("max_tokens")
            .and_then(|v| v.as_u64())
            .map(|n| n as u32),
        temperature: payload
            .get("temperature")
            .and_then(|v| v.as_f64())
            .map(|f| f as f32),
        stream,
        required_capabilities: caps,
        passthrough,
        inbound_protocol: ProviderProtocol::OpenAiChatCompletions,
    })
}
