//! CRAYON AI Universe (M05 & M06):
//! Canonical request/response schema (zero silent drops), OpenAI & Anthropic protocol adapters,
//! normalized SSE event framing, encrypted/pooled account rotation, and adaptive quota gates.

pub use crayon_core::{CrayonError, CrayonResult};

pub mod anthropic;
pub mod canonical;
pub mod openai;
pub mod pool;
pub mod quota;
pub mod router;
pub mod sse;

pub use anthropic::{
    anthropic_capabilities, from_anthropic_response, from_anthropic_stream_chunk,
    to_anthropic_request, to_anthropic_stream_events, AnthropicContentBlock, AnthropicMessage,
    AnthropicRequest, AnthropicResponse, AnthropicUsage,
};
pub use canonical::{
    normalize_openai_inbound, validate_egress_conversion, CanonicalMessage, CanonicalRequest,
    CanonicalResponse, CanonicalStreamEvent, CanonicalUsage, Capability, ContentPart, FinishReason,
    MessageRole, ProviderProtocol,
};
pub use openai::{
    from_openai_response, from_openai_stream_chunk, openai_capabilities, to_openai_request,
    to_openai_stream_events, OpenAIChoice, OpenAIMessage, OpenAIRequest, OpenAIResponse,
    OpenAIStreamChoice, OpenAIStreamChunk, OpenAIStreamDelta, OpenAIUsage,
};
pub use pool::{ProviderAccount, ProviderRouter};
pub use quota::{QuotaGate, QuotaRegistry};
pub use router::{protocol_capabilities, AccountSelector};
pub use sse::{
    canonical_to_sse, parse_sse_stream_text, sse_to_canonical, SseEvent, SseFramedStream,
};

pub fn crate_name() -> &'static str {
    "crayon-ai"
}
