# ADR-014 — SSE stream event normalization and pre-stream retry boundary

- Status: proposed
- Date: 2026-12-08
- Owners: AIGW domain owner (unassigned)
- Related requirements: no `CRY-REQ-AIGW-STREAM-*` IDs are allocated in `.brain/batches/contract.json` yet; see BLUEPRINT §9.5, §9.9, §9.13 and design pack §41.3
- Related domains: AIGW (U02-AI, M05); AIROUTER (retry/fallback consumer, M06)
- Supersedes: none

## Context

The M05 milestone's stated high risk is "Unsafe retry after visible stream delta emission." BLUEPRINT §9.5 requires explicit stream event semantics (response start, message/choice start, text delta, tool-call delta, metadata/reasoning delta, usage update, finish reason, error, terminal completion) and requires bounded buffering and backpressure, order preservation, cancellation propagation, separate pre-first-byte and inter-chunk idle timeouts, "no unsafe fallback after visible output has begun", accurate partial/failed stream reporting, no body logging by default, and tests for malformed/truncated/duplicate SSE frames.

§9.9 makes the retry rule concrete: 5xx and transient network errors get "bounded retry with jitter before visible streaming output"; a timeout after partial output must "mark partial/failed; do not silently restart". §9.2 lists "silently retrying unsafe requests" as explicitly out of scope.

What is undecided: the exact set of canonical stream events and their invariants; where the retry boundary sits (what counts as "visible"); how two very different wire formats (OpenAI `data:` chunks ending in `[DONE]`; Anthropic typed `event:` frames ending in `message_stop`) map onto one event sequence; and what the client is told when a stream fails midway.

## Decision drivers

- Functional requirements: one canonical event sequence across protocols; multi-choice handling where exposed; provider-specific usage finalization.
- Security: no body content in logs; reasoning deltas only where provider and policy allow; cancellation actually stops upstream consumption and billing.
- Reliability: zero silent restarts after visible output; every stream ends in exactly one terminal outcome; malformed upstream frames never crash the gateway.
- Performance: bounded memory per stream; backpressure to the upstream when the client is slow; low per-event overhead.
- Maintainability: protocol adapters emit canonical events; the stream engine has no provider-specific branches.
- Compatibility: clients speaking OpenAI SSE get valid OpenAI SSE; same for Anthropic.
- Cost/resource limits: per-stream buffer caps; concurrent stream caps per tenant (§23.1).

## Options considered

### Option A — Pass through upstream SSE and retry transparently at any point

Forward upstream bytes (after minimal re-framing) to the client; on failure, reconnect and continue.

Pros / cons / risks.
- Pros: lowest latency; least code.
- Cons: cannot normalize, so the client must understand every protocol; transparent continuation after partial output produces duplicated or spliced text, which is exactly the M05 risk; usage is whatever the upstream sent.
- Risks: silent data corruption visible to end users; no place to enforce backpressure or cancellation.

### Option B — Canonical event stream with a hard "first byte emitted" retry boundary (recommended)

Adapters parse upstream SSE into a canonical `StreamEvent` sequence. A `StreamEngine` owns ordering, backpressure, timeouts, cancellation and the terminal outcome. Retry and fallback are permitted only while the engine is in the `pending` state; once it has forwarded any `ResponseStart` or content delta to the client, the stream is `committed` and no retry or fallback may occur. Failures after commit end the stream with a canonical `Error` event followed by a terminal marker that reports the stream as partial.

Pros / cons / risks.
- Pros: directly implements §9.5 and §9.9; one place to test; clients see a well-defined sequence regardless of protocol; usage finalization has a defined home.
- Cons: adds one canonical hop; TTFB includes adapter parse of the first frame; requires adapters to be incremental parsers.
- Risks: an adapter that emits `ResponseStart` too early (e.g. on HTTP 200 before any frame) shortens the retry window unnecessarily; mitigated by defining `ResponseStart` as the first *parsed* upstream frame, not the HTTP status.

### Option C — Buffer the entire upstream response, then emit

Pros / cons / risks.
- Pros: retry is trivially safe because nothing is emitted until complete.
- Cons: defeats streaming; unbounded memory for long generations; unacceptable TTFB.
- Risks: timeouts on long responses; this is not a streaming gateway.

## Decision

Adopt Option B, subject to owner approval.

1. **Canonical stream events** (versioned, `canonical_stream_version = 1`):
   - `ResponseStart { response_id, model, created_at }`
   - `ChoiceStart { index }` (only when the protocol exposes multiple choices)
   - `ContentDelta { index, part: ContentPartDelta }` where the delta kind is `text | tool_call_arguments | tool_call_start | reasoning | refusal`
   - `UsageUpdate { usage: CanonicalUsage, final: bool }`
   - `FinishReason { index, reason }`
   - `Error { code, message, retryable: bool, upstream_status? }`
   - `Completed { outcome: StreamOutcome }` — the single terminal marker; `StreamOutcome ∈ { complete, partial, failed, cancelled }`
   - Optional `KeepAlive` (internal only; never forwarded as content; may be rendered as an SSE comment).
2. **Sequence invariants.** Exactly one `ResponseStart` first (if any upstream frame is received). Zero or more content events in upstream order. Zero or more `UsageUpdate`s; a `final: true` usage event precedes `Completed` when the provider reports usage. Exactly one `Completed`, always last. After `Completed` nothing else is emitted. An `Error` event is followed only by `Completed`. Order across choices is preserved per index; the engine does not interleave across choices.
3. **Retry boundary.** The engine state is `pending → committed → terminal`.
   - `pending`: from request dispatch until the first event is *forwarded* to the client. In this state an `ErrorClass` of `transient_network`, `upstream_5xx`, `timeout_first_byte` or (if policy allows) `rate_limited` may trigger a bounded retry or a fallback to the next candidate (ADR-013 step 9). Budget: at most `max_attempts` (default 3 including the first) within `total_deadline` (default 60 s), exponential backoff with full jitter, honouring `Retry-After` (§9.9).
   - `committed`: entered the instant any event is handed to the client transport. From here, no retry, no fallback, no re-dispatch. An upstream failure produces `Error` + `Completed { partial }` if any content delta had been forwarded, or `Completed { failed }` if only `ResponseStart` had been.
   - `terminal`: after `Completed`; resources are released and the decision record is finalized.
   Because `ResponseStart` counts as "visible", adapters MUST NOT emit it from the HTTP status line; it is emitted on the first successfully parsed upstream frame.
4. **Timeouts.** `first_byte_timeout` (default 30 s) applies in `pending`; `idle_timeout` (default 60 s, reset on every received upstream frame) applies in both states; `total_deadline` bounds the whole stream including retries. All three are policy-configurable per connection (§9.3). An idle timeout in `committed` yields `Error { code: timeout_idle }` + `Completed { partial }`.
5. **Cancellation.** Client disconnect or caller cancellation drops the upstream connection, cancels the adapter's parser, and ends with `Completed { cancelled }` recorded in the decision (the client will not see it). Partial usage, if the provider reported any before cancellation, is recorded as `estimated`/`reported` per its source (§9.10).
6. **Backpressure and buffering.** Per-stream bounded channel (default 64 events). When the client is slow the engine stops reading upstream, which applies TCP backpressure to the provider; it does not buffer unboundedly. Total bytes per stream are capped (default 8 MiB); exceeding the cap is an `Error { code: stream_too_large }` + `Completed { partial }`.
7. **Protocol normalization.**
   - **OpenAI Chat Completions:** `data:` chunks; `choices[].delta` → `ContentDelta`; `finish_reason` → `FinishReason`; `usage` chunk (when `stream_options.include_usage`) → `UsageUpdate { final: true }`; `data: [DONE]` → `Completed`. Missing `[DONE]` on a clean EOF with a seen `finish_reason` is `complete`; without it, `partial`. The optional `event:` field and `id:` field are tolerated and ignored.
   - **Anthropic Messages:** `message_start` → `ResponseStart`; `content_block_start` → `ChoiceStart`/`ContentDelta { tool_call_start }`; `content_block_delta` → `ContentDelta` (`text_delta` → text, `input_json_delta` → tool-call arguments, `thinking_delta` → reasoning); `message_delta` → `FinishReason` + `UsageUpdate`; `message_stop` → `Completed`; `error` frame → `Error`. `ping` → internal keep-alive.
   - **Gemini (later):** `data:` JSON frames without a terminator; `finishReason` → `FinishReason`; `usageMetadata` → `UsageUpdate`; stream end → `Completed`. Mapped only when ADR-010 step 4 reaches Gemini.
   Each mapping is part of the §41.3 protocol transformation matrix and is covered by fixtures.
8. **Malformed input handling.** A frame that is not valid JSON, a truncated multi-line `data:` block, a frame exceeding the per-frame size cap (default 1 MiB), or an unknown event type: unknown *types* are ignored with a counter; malformed *content* in `pending` is a retryable `transient_network`-class error for that attempt; in `committed` it is `Error { code: upstream_protocol_error }` + `Completed { partial }`. Duplicate frames are forwarded as received (the engine does not deduplicate content); duplicate *terminal* frames are collapsed to one.
9. **Reasoning deltas** are forwarded only if the resolved model's capability metadata marks reasoning as exposed *and* the routing policy allows it (§9.5). Otherwise they are dropped at the adapter with a counter and are never logged.
10. **Outbound rendering.** The client-facing protocol's renderer turns canonical events back into valid wire SSE for that protocol. Canonical events with no wire equivalent in the client's protocol (e.g. `reasoning` on a client that has no such field) are omitted per the transformation matrix; the terminal marker is always rendered in the protocol's native form.

## Consequences

Positive
- The M05 risk ("unsafe retry after visible delta") is structurally impossible: the engine has no code path from `committed` back to dispatch.
- One event model serves the gateway, the request inspector, usage attribution and the fake-provider conformance suite.
- Partial streams are reported honestly; clients can decide how to present them.

Negative
- A canonical hop adds a small TTFB cost and requires incremental parsers per protocol.
- Providers that send `ResponseStart`-equivalent frames very early but then stall give a short retry window; the first-byte timeout is the only lever.

Neutral
- The client sees fewer mid-stream "rescues" than with a pass-through proxy; this is intentional.

## Security and operations impact

- Threats: prompt-injected upstream content arriving as deltas is still untrusted data (§22.3) and is never interpreted by the engine; a malicious upstream sending oversized or infinite frames is bounded by per-frame and per-stream caps; a client holding connections open is bounded by tenant concurrency caps and `total_deadline`; reasoning leakage is gated by policy.
- Permissions: streaming enablement and reasoning visibility are per-connection and per-policy settings.
- Logging: event payloads are not logged by default (§9.5); only event *kinds*, counts, sizes, timings and the outcome are recorded. Debug body logging, if ever enabled, goes through the §9.12 redaction policy.
- Migration: no stored state to migrate; stream behaviour is versioned by `canonical_stream_version` so client-facing semantics can be evolved with an announcement.
- Recovery: streams are not resumable across process restarts; a worker loss mid-stream ends as a client-visible disconnect and a `partial`/`failed` decision record on next reconciliation (links to AGENT `CHECKPOINT`, out of scope here).
- Observability: counters per outcome, per error code, per retry reason; histograms for TTFB, stream duration, events per stream, bytes per stream; gauges for open streams per tenant. Events `ai.request.completed.v1` / `ai.request.failed.v1` carry the outcome (§9.11).
- Resource limits: open streams per tenant and per process are capped; exceeding the cap returns a non-streaming 429 before entering `pending`.

## Validation plan

- POC: engine plus OpenAI and Anthropic adapters against fake upstream servers that can inject delays, truncation, duplicate frames, malformed JSON and mid-stream disconnects.
- Tests (from §9.5 and §9.13):
  - Ordering: a recorded multi-choice Anthropic stream renders to canonical and back with preserved per-index order.
  - Retry boundary (the M05 gate): inject a 503 before the first frame → retry occurs and the client sees one clean stream; inject a disconnect after the first `ContentDelta` → client receives `Error` + `Completed { partial }` and the upstream is contacted exactly once more than the pre-dispatch attempt count (i.e. zero extra attempts).
  - Timeouts: first-byte and idle timeouts are triggered independently and produce the specified outcomes.
  - Cancellation: client disconnect closes the upstream socket within 1 s and records `cancelled`.
  - Malformed/truncated/duplicate frames: each fixture produces the specified outcome without a panic or hang.
  - Backpressure: a slow client causes upstream reads to pause; memory per stream stays under the cap.
  - Size caps: oversize frame and oversize stream each terminate with the specified error.
  - Usage finalization: for each protocol, the final usage event matches the provider fixture; absence yields an `estimated` flag.
  - Reasoning gating: with policy disallowing reasoning, no reasoning delta reaches the client or the logs.
  - Redaction: log capture across all stream paths contains no seeded canary content.
  - Terminal marker: every stream, including panicking-adapter injection, ends with exactly one `Completed`.
- Measurements: per-event engine overhead p99 under 100 µs excluding network; TTFB overhead versus direct upstream under 5 ms (targets to be confirmed against §23.2).
- Acceptance evidence: all tests in CI, with the retry-boundary test explicitly named as the M05 risk mitigation, before M05 exit.

## Follow-up requirements/tasks

Stable `CRY-REQ-AIGW-STREAM-*` IDs are not yet allocated in `contract.json`; allocate them when the M05 requirements are authored. This record depends on:

- ADR-010 — canonical `ContentPart`, `CanonicalUsage` and `FinishReason` types.
- ADR-011 — `ErrorClass` taxonomy and `execute_stream` on the adapter trait.
- ADR-013 — step 9 fallback consumes the `pending`-state boundary.

Open questions for the owner:
- Whether `ResponseStart` should count as "visible" (shorter retry window, stricter) or whether only content deltas should (longer window, slight risk of a duplicate `message_start`-class frame to the client). This record takes the stricter reading.
- Default values for `max_attempts`, `total_deadline`, `first_byte_timeout`, `idle_timeout`, frame and stream size caps.
