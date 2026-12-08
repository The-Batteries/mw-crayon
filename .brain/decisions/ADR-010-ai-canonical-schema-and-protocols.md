# ADR-010 — AI canonical request schema and protocol compatibility order

- Status: proposed
- Date: 2026-12-08
- Owners: AIGW domain owner (unassigned); architecture reviewer (unassigned)
- Related requirements: no `CRY-REQ-AIGW-*` IDs are allocated in `.brain/batches/contract.json` yet; see BLUEPRINT §9.3, §9.4, §9.10, §9.11 and design pack §41.3
- Related domains: AIGW (U02-AI, M05); AIROUTER (consumer of the canonical model, M06)
- Supersedes: none

## Context

BLUEPRINT §9.1 makes the AI Universe the single normalized interface between CRAYON clients/agents/workflows and configured model providers. §9.4 fixes an initial protocol priority order (OpenAI Chat Completions, Anthropic Messages, SSE streaming for both, Gemini later, OpenAI Responses as a separate capability) and requires one canonical internal representation for messages, content parts, media references, tool definitions/calls, output modes, sampling parameters, provider extension metadata, streaming event types and usage/finish reasons.

Three things are undecided and block the M05 vertical slice:

1. The shape of the canonical representation (how provider-neutral it is, and where provider-specific data lives).
2. How lossy or lossless conversion is at each boundary (§9.4: "Preserve unknown/provider-specific fields when safe and documented. Do not silently discard unsupported fields.").
3. The order in which inbound and outbound protocols are implemented and verified.

The alternatives in `contract.json` for this record are generic ("Rust-native modular design" vs "deferred external runtime dependency"). The one concrete external option on the table is delegating normalization to an external gateway (ref-03 Bifrost, ref-04 OmniRoute, ref-07 9router). The reference ledger marks all three `optional_external_provider`, with OmniRoute and FreeLLMAPI lineage unverified, so that option is assessed on its merits but is not the default.

## Decision drivers

- Functional requirements: one canonical model must express every field listed in §9.4 for the three priority protocols.
- Security: no silent field dropping (a silently dropped `tool_choice` or safety setting changes model behaviour); provider-extension metadata must not become a secret or policy bypass channel (§22.3, §22.5).
- Reliability: lossy conversion must be explicit and reportable; canonical model must round-trip a request through a fake provider with no unexplained diffs.
- Performance: conversion happens on the gateway hot path (§23.1); it must be allocation-bounded and must not require a database roundtrip.
- Maintainability: adding a protocol must not require editing the canonical core.
- Compatibility: clients already speaking OpenAI or Anthropic wire formats must work unchanged.
- Cost/resource limits: single Rust process; no second runtime (BLUEPRINT §5.1, ledger ref-03 "Go runtime dependency ... rejected or deferred").

## Options considered

### Option A — Native Rust canonical model, lowest-common-denominator core

A minimal `CanonicalRequest` containing only fields that all three protocols share. Provider-specific fields are carried in an opaque extension map and are otherwise unsupported.

Pros / cons / risks.
- Pros: smallest schema; fastest to ship; trivially stable.
- Cons: features unique to one protocol (Anthropic `cache_control`, Gemini `safetySettings`, OpenAI `logprobs`) become unusable or get dropped, which violates §9.4.
- Risks: the extension map becomes an untyped dumping ground that adapters read inconsistently.

### Option B — Native Rust canonical model, superset core with typed extensions (recommended)

A `CanonicalRequest`/`CanonicalResponse`/`CanonicalStreamEvent` set modelled as the union of well-understood features, where each feature has an explicit `Capability` tag. Provider-specific data is held in typed, namespaced `ProviderExtension` values keyed by `(provider_id, protocol)`. An adapter declares a `CapabilitySet`; conversion returns either a faithful mapping, a documented lossy mapping (recorded on the request), or `UnsupportedCapability` with an explanation.

Pros / cons / risks.
- Pros: satisfies §9.4's no-silent-drop rule; new protocols are additive; the capability set feeds routing candidate filtering (§9.6 step 4–6) and the model capability dictionary (§41.3) from one source.
- Cons: larger schema; the superset grows as providers add features; lossy mappings need per-field documentation.
- Risks: "superset" can drift into modelling one provider's semantics as canonical. Mitigated by requiring each canonical field to name at least two protocols that use it, or to be marked provider-origin.

### Option C — Delegate normalization to an external gateway

Run Bifrost/OmniRoute/9router as a sidecar and treat its unified API as the canonical model.

Pros / cons / risks.
- Pros: no protocol code to write or maintain.
- Cons: adds a Go/unknown runtime against §5.1; the canonical model becomes whatever a third party chose; CRAYON loses control of no-silent-drop guarantees, redaction, and usage attribution.
- Risks: OmniRoute/9router/FreeLLMAPI have unverified fork lineage or unaudited source in the reference ledger; supply-chain and prompt-exposure exposure on the hot path.

## Decision

Adopt Option B, subject to owner approval.

1. **Canonical schema.** Define in a Rust protocol crate (target location under `crates/protocol` per §4.1, exact path set by the repository audit):
   - `CanonicalRequest`: ordered `CanonicalMessage` list; `CanonicalMessage { role, content: Vec<ContentPart>, name?, tool_call_id? }` with roles `system | developer | user | assistant | tool`; `ContentPart` covering text, image, audio, video, file reference, reasoning, tool call, tool result; `ToolDefinition`, `ToolChoice`, `ResponseFormat` (text / JSON object / JSON schema), `SamplingParams`, `TokenLimits`, `StreamOptions`, `RequestMetadata` (tenant, attribution, idempotency key), `extensions: ProviderExtensions`.
   - `CanonicalResponse` and `CanonicalUsage` with input / output / cached / reasoning token categories as `Option<u64>` plus a `UsageSource` of `reported | estimated` (§9.10).
   - `FinishReason` as a closed enum (`stop`, `length`, `tool_calls`, `content_filter`, `error`, `cancelled`, `other(String)`).
   - Schema version field `canonical_version` on every message; start at `1`.
2. **Conversion contract.** Each `ProtocolAdapter` implements `inbound_request`, `outbound_request`, `inbound_response`, `outbound_response`, and stream-event mapping. Every field mapping is classified `exact | lossy | unsupported`. Lossy mappings are allowed only when listed in the protocol transformation matrix (§41.3) and MUST be reported in `RequestMetadata.conversion_notes`; unsupported fields MUST produce `UnsupportedCapability { field, protocol, explanation }` — never a silent drop (§9.4).
3. **Unknown fields.** Unknown inbound fields are preserved verbatim in a `passthrough` map and forwarded only to the same protocol they arrived on. They are never re-interpreted as canonical fields and never forwarded across protocols.
4. **Compatibility order** (normative for M05/M06, per §9.4):
   1. OpenAI Chat Completions — inbound and outbound.
   2. Anthropic Messages — inbound and outbound.
   3. Streaming SSE for both (see ADR-014 for the stream contract).
   4. Gemini — only after the canonical model supports its request shape (`systemInstruction`, `contents`/`parts`, `safetySettings`, `generationConfig`).
   5. OpenAI Responses API — a separate inbound protocol with its own adapter and capability set; MUST NOT be implemented as an alias of Chat Completions.
5. **Boundaries.** The canonical schema is internal. No canonical type is exposed on a public wire API; external clients always speak a supported provider protocol. Routing (ADR-013) and adapters (ADR-011) consume the canonical model and MUST NOT parse raw provider JSON.
6. **Out of scope for this record:** the streaming event contract (ADR-014), provider credential handling (ADR-012), and routing strategy (ADR-013).

## Consequences

Positive
- One schema serves the gateway, router, usage attribution, fake-provider conformance suite and request inspector.
- Capability requirements are machine-readable, so routing can exclude incapable candidates before an upstream call (§9.6 step 6).
- No-silent-drop is enforceable by test, not by review.

Negative
- Larger up-front schema and a per-field transformation matrix to maintain.
- Every new provider feature requires a canonical decision (adopt, mark provider-origin, or reject), which slows "just pass it through" additions.

Neutral
- Lossy mappings are visible to operators; some will read as warnings on requests that previously "worked" by silently ignoring fields.

## Security and operations impact

- Threats: prompt/policy smuggling via extension or passthrough fields; capability spoofing by a client that claims support it lacks; cross-protocol field confusion (an Anthropic-only field reinterpreted as an OpenAI one).
- Mitigations: passthrough is same-protocol only; extensions are namespaced and size-capped; canonical validation rejects unknown top-level types; `conversion_notes` are recorded on the routing decision for audit.
- Permissions: protocol enablement is a per-connection setting (§9.3 ProviderConnection); a disabled protocol returns `UnsupportedCapability`, not a fallback.
- Migration: `canonical_version` is bumped on any breaking change to a canonical type; adapters declare which versions they support; stored requests keep their original canonical version.
- Observability: counters for `exact`, `lossy`, `unsupported` per (protocol, field); no request or response body is logged by default (§9.5, §9.12).
- Recovery: canonical conversion is pure and stateless; no backup or recovery implications beyond schema versioning.

## Validation plan

- POC: round-trip fixture suite — for each of the three priority protocols, convert a recorded request inbound → canonical → outbound and diff against the expected upstream payload; assert zero unclassified diffs.
- Tests:
  - Golden fixtures per endpoint per protocol (§9.13 "protocol contract fixtures per endpoint").
  - Unknown-field preservation: inject an unknown field and assert it is in `passthrough` on same-protocol egress and rejected on cross-protocol egress.
  - Unsupported-field rejection: assert an `UnsupportedCapability` error with the field name, for at least one field per protocol.
  - Lossy-mapping disclosure: assert every lossy mapping appears in `conversion_notes`.
  - Property test: `inbound_request` never panics on arbitrary JSON within the body size limit.
- Measurements: conversion latency p99 under 1 ms for a 32 KiB request body on the M00 toolchain (target to be confirmed against the §23.2 baseline).
- Acceptance evidence: fake-provider conformance suite (§41.3) passing for OpenAI Chat Completions and Anthropic Messages before M05 exit; Gemini and Responses gated behind their own milestone exit criteria.

## Follow-up requirements/tasks

Stable `CRY-REQ-AIGW-CANONICAL-*` and `CRY-REQ-AIGW-PROTOCOL-*` IDs are not yet allocated in `contract.json`; allocate them when the M05 requirements are authored. This record depends on:

- ADR-014 (SSE stream event normalization) — consumes the canonical stream event types defined here.
- ADR-011 (provider adapter trait) — adapters produce and consume this schema.
- ADR-013 (routing policy) — uses the `CapabilitySet` for candidate filtering.

Open questions for the owner:
- Whether `developer` role is a distinct canonical role or normalised to `system` with a flag (OpenAI distinguishes them; Anthropic does not).
- Whether reasoning content is a `ContentPart` variant in v1 or a provider-origin extension until at least two protocols expose it in a comparable form.
