//! Normalized SSE event framing.

use crate::canonical::CanonicalStreamEvent;
use crate::CrayonResult;
use serde::{Deserialize, Serialize};
use std::pin::Pin;
use std::task::{Context, Poll};
use tokio_stream::Stream;

/// A framed SSE event ready to write to a transport.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SseEvent {
    pub event: Option<String>,
    pub data: String,
    pub id: Option<String>,
    pub retry: Option<u32>,
}

impl SseEvent {
    pub fn data(data: impl Into<String>) -> Self {
        Self {
            event: None,
            data: data.into(),
            id: None,
            retry: None,
        }
    }

    pub fn typed(event: impl Into<String>, data: impl Into<String>) -> Self {
        Self {
            event: Some(event.into()),
            data: data.into(),
            id: None,
            retry: None,
        }
    }

    pub fn with_id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    pub fn with_retry(mut self, ms: u32) -> Self {
        self.retry = Some(ms);
        self
    }

    /// Renders this event to the SSE wire format.
    pub fn render(&self) -> String {
        let mut out = String::new();
        if let Some(id) = &self.id {
            out.push_str(&format!("id: {}\r\n", id));
        }
        if let Some(event) = &self.event {
            out.push_str(&format!("event: {}\r\n", event));
        }
        if let Some(retry) = self.retry {
            out.push_str(&format!("retry: {}\r\n", retry));
        }
        for line in self.data.lines() {
            out.push_str(&format!("data: {}\r\n", line));
        }
        out.push_str("\r\n");
        out
    }
}

/// Converts a canonical stream event into a framed SSE event.
pub fn canonical_to_sse(
    request_id: &str,
    event: CanonicalStreamEvent,
) -> CrayonResult<SseEvent> {
    let data = serde_json::to_string(&event).map_err(|e| {
        crate::CrayonError::validation_field(
            "sse_frame",
            format!("failed to serialize stream event: {e}"),
        )
    })?;
    let ev = match &event {
        CanonicalStreamEvent::Start { .. } => SseEvent::typed("start", data).with_id(request_id),
        CanonicalStreamEvent::TextDelta { .. } => SseEvent::typed("text_delta", data),
        CanonicalStreamEvent::UsageDelta { .. } => SseEvent::typed("usage_delta", data),
        CanonicalStreamEvent::Done { .. } => SseEvent::typed("done", data).with_id(request_id),
    };
    Ok(ev)
}

/// Parses a framed SSE event back into a canonical stream event.
pub fn sse_to_canonical(sse: &SseEvent) -> CrayonResult<CanonicalStreamEvent> {
    let event: CanonicalStreamEvent =
        serde_json::from_str(&sse.data).map_err(|e| {
            crate::CrayonError::validation_field(
                "sse_frame",
                format!("failed to parse stream event data: {e}"),
            )
        })?;
    Ok(event)
}

/// Parses raw SSE text lines into framed events.
pub fn parse_sse_stream_text(text: &str) -> Vec<CrayonResult<SseEvent>> {
    let mut events = Vec::new();
    let mut cur_event: Option<String> = None;
    let mut cur_data: Vec<String> = Vec::new();
    let mut cur_id: Option<String> = None;
    let mut cur_retry: Option<u32> = None;

    let flush = |cur_event: Option<String>,
                 cur_data: Vec<String>,
                 cur_id: Option<String>,
                 cur_retry: Option<u32>| {
        if cur_data.is_empty() && cur_event.is_none() && cur_id.is_none() {
            return None;
        }
        Some(SseEvent {
            event: cur_event,
            data: cur_data.join("\n"),
            id: cur_id,
            retry: cur_retry,
        })
    };

    for line in text.lines() {
        let line = line.trim_end_matches('\r');
        if line.is_empty() {
            if let Some(ev) = flush(cur_event.take(), cur_data, cur_id.take(), cur_retry.take()) {
                events.push(Ok(ev));
            }
            cur_data = Vec::new();
            continue;
        }
        if line.starts_with(':') {
            // comment line
            continue;
        }
        if let Some(rest) = line.strip_prefix("event: ") {
            cur_event = Some(rest.to_string());
        } else if let Some(rest) = line.strip_prefix("data: ") {
            cur_data.push(rest.to_string());
        } else if let Some(rest) = line.strip_prefix("id: ") {
            cur_id = Some(rest.to_string());
        } else if let Some(rest) = line.strip_prefix("retry: ") {
            cur_retry = rest.trim().parse().ok();
        }
    }
    if let Some(ev) = flush(cur_event, cur_data, cur_id, cur_retry) {
        events.push(Ok(ev));
    }
    events
}

/// A stream adapter that frames canonical stream events into SSE bytes.
pub struct SseFramedStream<S> {
    inner: S,
    request_id: String,
}

impl<S> SseFramedStream<S>
where
    S: Stream<Item = CrayonResult<CanonicalStreamEvent>> + Unpin,
{
    pub fn new(inner: S, request_id: impl Into<String>) -> Self {
        Self {
            inner,
            request_id: request_id.into(),
        }
    }
}

impl<S> Stream for SseFramedStream<S>
where
    S: Stream<Item = CrayonResult<CanonicalStreamEvent>> + Unpin,
{
    type Item = CrayonResult<String>;

    fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        match Pin::new(&mut self.inner).poll_next(cx) {
            Poll::Ready(Some(Ok(event))) => {
                let sse = canonical_to_sse(&self.request_id, event)
                    .map(|ev| ev.render());
                Poll::Ready(Some(sse))
            }
            Poll::Ready(Some(Err(e))) => Poll::Ready(Some(Err(e))),
            Poll::Ready(None) => Poll::Ready(None),
            Poll::Pending => Poll::Pending,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::canonical::{CanonicalMessage, ContentPart, FinishReason, MessageRole};

    #[test]
    fn render_and_parse_round_trip() {
        let ev = SseEvent::typed("text_delta", r#"{"delta":"hi"}"#)
            .with_id("req_1")
            .with_retry(3000);
        let rendered = ev.render();
        let parsed = parse_sse_stream_text(&rendered);
        assert_eq!(parsed.len(), 1);
        let parsed = parsed[0].as_ref().unwrap();
        assert_eq!(parsed.event.as_deref(), Some("text_delta"));
        assert_eq!(parsed.id.as_deref(), Some("req_1"));
        assert_eq!(parsed.retry, Some(3000));
    }

    #[test]
    fn canonical_to_sse_round_trip() {
        let event = CanonicalStreamEvent::TextDelta {
            delta: "hello".into(),
        };
        let sse = canonical_to_sse("req_1", event).unwrap();
        assert_eq!(sse.event.as_deref(), Some("text_delta"));
        let back = sse_to_canonical(&sse).unwrap();
        assert_eq!(back, CanonicalStreamEvent::TextDelta {
            delta: "hello".into(),
        });
    }

    #[test]
    fn parse_multiple_events() {
        let text = "event: start\r\ndata: {\"request_id\":\"r1\",\"model\":\"m\"}\r\n\r\n\
                    event: text_delta\r\ndata: {\"delta\":\"ab\"}\r\n\r\n";
        let events = parse_sse_stream_text(text);
        assert_eq!(events.len(), 2);
        let e0 = events[0].as_ref().unwrap();
        assert_eq!(e0.event.as_deref(), Some("start"));
        let e1 = events[1].as_ref().unwrap();
        assert_eq!(e1.event.as_deref(), Some("text_delta"));
    }

    #[test]
    fn done_event_render() {
        let event = CanonicalStreamEvent::Done {
            finish_reason: FinishReason::Stop,
        };
        let sse = canonical_to_sse("req_9", event).unwrap();
        let rendered = sse.render();
        assert!(rendered.contains("event: done"));
        assert!(rendered.contains("id: req_9"));
    }

    #[test]
    fn message_with_parts() {
        let _m = CanonicalMessage {
            role: MessageRole::User,
            parts: vec![ContentPart::Text {
                text: "hi".into(),
            }],
        };
        assert_eq!(_m.parts.len(), 1);
    }
}
