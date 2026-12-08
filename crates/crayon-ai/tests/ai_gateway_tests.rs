use chrono::{Duration, Utc};
use crayon_ai::{
    anthropic::{
        from_anthropic_response, from_anthropic_stream_chunk, to_anthropic_request,
        to_anthropic_stream_events, AnthropicContentBlock, AnthropicResponse, AnthropicUsage,
    },
    crate_name, normalize_openai_inbound,
    openai::{
        from_openai_response, from_openai_stream_chunk, to_openai_request, to_openai_stream_events,
        OpenAIChoice, OpenAIMessage, OpenAIResponse, OpenAIUsage,
    },
    router::{protocol_capabilities, AccountSelector},
    sse::{canonical_to_sse, parse_sse_stream_text, sse_to_canonical, SseEvent, SseFramedStream},
    validate_egress_conversion, CanonicalMessage, CanonicalRequest, CanonicalStreamEvent,
    Capability, ContentPart, FinishReason, MessageRole, ProviderAccount, ProviderProtocol,
    ProviderRouter, QuotaGate, QuotaRegistry,
};
use rust_decimal::Decimal;
use serde_json::{json, Value};
use std::collections::BTreeSet;
use tokio_stream::StreamExt;

#[test]
fn public_symbols_and_crate_name() {
    assert_eq!(crate_name(), "crayon-ai");
    assert!(ProviderProtocol::OpenAiChatCompletions.is_openai());
    assert!(ProviderProtocol::AnthropicMessages.is_anthropic());
}

#[test]
fn open_ai_normalization_and_no_silent_drop() {
    let req = normalize_openai_inbound(&json!({
        "model": "gpt-4.1",
        "stream": true,
        "seed": 42,
        "messages": [{"role": "user", "content": "ping"}]
    }))
    .unwrap();
    assert!(req.passthrough.contains_key("seed"));

    let all_caps = BTreeSet::from([Capability::Streaming]);
    assert!(
        validate_egress_conversion(&req, ProviderProtocol::OpenAiChatCompletions, &all_caps)
            .is_ok()
    );
    assert!(
        validate_egress_conversion(&req, ProviderProtocol::AnthropicMessages, &all_caps).is_err()
    );
}

#[test]
fn openai_and_anthropic_adapter_round_trips() {
    let canonical = CanonicalRequest {
        canonical_version: 1,
        model: "gpt-4.1".into(),
        messages: vec![
            CanonicalMessage {
                role: MessageRole::System,
                parts: vec![ContentPart::Text {
                    text: "System prompt".into(),
                }],
            },
            CanonicalMessage {
                role: MessageRole::User,
                parts: vec![ContentPart::Text {
                    text: "Hello".into(),
                }],
            },
        ],
        max_tokens: Some(256),
        temperature: Some(0.5),
        stream: false,
        required_capabilities: BTreeSet::new(),
        passthrough: Default::default(),
        inbound_protocol: ProviderProtocol::OpenAiChatCompletions,
    };

    let oai_req = to_openai_request(&canonical).unwrap();
    assert_eq!(oai_req.messages.len(), 2);

    let oai_resp = from_openai_response(OpenAIResponse {
        id: "cmpl_123".into(),
        model: "gpt-4.1".into(),
        choices: vec![OpenAIChoice {
            index: 0,
            message: OpenAIMessage {
                role: "assistant".into(),
                content: Value::String("world".into()),
            },
            finish_reason: Some("stop".into()),
        }],
        usage: Some(OpenAIUsage {
            prompt_tokens: 12,
            completion_tokens: 4,
            total_tokens: 16,
        }),
    })
    .unwrap();
    assert_eq!(oai_resp.content, "world");
    assert_eq!(oai_resp.finish_reason, FinishReason::Stop);

    let anth_req = to_anthropic_request(&canonical).unwrap();
    assert_eq!(anth_req.system.as_deref(), Some("System prompt"));
    assert_eq!(anth_req.messages.len(), 1);

    let anth_resp = from_anthropic_response(AnthropicResponse {
        id: "msg_123".into(),
        model: "claude-3-5-sonnet".into(),
        content: vec![AnthropicContentBlock::Text {
            text: "anthropic world".into(),
        }],
        stop_reason: Some("end_turn".into()),
        usage: Some(AnthropicUsage {
            input_tokens: 15,
            output_tokens: 6,
        }),
    })
    .unwrap();
    assert_eq!(anth_resp.content, "anthropic world");
    assert_eq!(anth_resp.usage.input_tokens, 15);
}

#[tokio::test]
async fn sse_framing_and_stream_adapters() {
    let event = CanonicalStreamEvent::TextDelta {
        delta: "stream chunk".into(),
    };
    let sse = canonical_to_sse("req_42", event.clone()).unwrap();
    let back = sse_to_canonical(&sse).unwrap();
    assert_eq!(back, event);

    let raw = sse.render();
    let parsed = parse_sse_stream_text(&raw);
    assert_eq!(parsed.len(), 1);
    assert_eq!(parsed[0].as_ref().unwrap(), &sse);

    let oai_chunks = to_openai_stream_events("req_42", "gpt-4.1", event.clone());
    assert_eq!(from_openai_stream_chunk(oai_chunks[0].clone()), vec![event.clone()]);

    let anth_chunks = to_anthropic_stream_events("req_42", "claude-3-5-sonnet", event.clone());
    assert_eq!(from_anthropic_stream_chunk(&anth_chunks[0]), vec![event.clone()]);

    let inner = tokio_stream::iter(vec![
        Ok(CanonicalStreamEvent::Start {
            request_id: "req_42".into(),
            model: "gpt-4.1".into(),
        }),
        Ok(CanonicalStreamEvent::Done {
            finish_reason: FinishReason::Stop,
        }),
    ]);
    let mut framed = SseFramedStream::new(inner, "req_42");
    let first = framed.next().await.unwrap().unwrap();
    assert!(first.contains("event: start"));
    let second = framed.next().await.unwrap().unwrap();
    assert!(second.contains("event: done"));
    assert!(framed.next().await.is_none());

    let custom = SseEvent::data("plain").with_id("1").with_retry(500);
    assert!(custom.render().contains("retry: 500"));
}

#[test]
fn adaptive_cooldown_quota_and_account_selector() {
    let now = Utc::now();
    let router = ProviderRouter::new(vec![
        ProviderAccount {
            account_id: "acc_1".into(),
            provider_id: "openai".into(),
            priority: 1,
            enabled: true,
            secret_ref_id: "sec_1".into(),
            cooldown_until: None,
            quota_remaining: Some(1000),
            cost_per_1k_tokens: Decimal::new(2, 3),
        },
        ProviderAccount {
            account_id: "acc_2".into(),
            provider_id: "openai".into(),
            priority: 2,
            enabled: true,
            secret_ref_id: "sec_2".into(),
            cooldown_until: None,
            quota_remaining: Some(1000),
            cost_per_1k_tokens: Decimal::new(3, 3),
        },
    ]);

    let mut quotas = QuotaRegistry::new();
    quotas.register(QuotaGate::new("acc_1", 100, 10));
    quotas.register(QuotaGate::new("acc_2", 100, 10));

    let mut selector = AccountSelector::new(router, quotas);
    let (id1, _) = selector.select("openai", now, 40).unwrap();
    assert_eq!(id1, "acc_1");

    selector.record_rate_limit("acc_1", now, 60).unwrap();
    let (id2, _) = selector.select("openai", now, 40).unwrap();
    assert_eq!(id2, "acc_2");

    selector.record_usage("acc_2", 200).unwrap();

    let (id3, _) = selector
        .select("openai", now + Duration::seconds(61), 40)
        .unwrap();
    assert_eq!(id3, "acc_1");

    let caps = protocol_capabilities(ProviderProtocol::OpenAiChatCompletions);
    assert!(caps.contains(&Capability::JsonSchema));
}
