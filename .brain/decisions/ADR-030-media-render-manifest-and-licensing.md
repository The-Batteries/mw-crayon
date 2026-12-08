# ADR-030 — Media render manifest pinning, FFmpeg arg isolation, and asset license gate

- Status: proposed
- Date: 2026-12-08
- Owners: MEDIA domain owner (unassigned); architecture reviewer (unassigned)
- Related requirements: `CRY-REQ-MEDIA-PIPELINE-0001`
- Related domains: MEDIA (U11-GROWTH, M17)
- Supersedes: none

## Context

`BLUEPRINT.md` v2.1.0 assigns **Media render manifest pinning, FFmpeg arg isolation, and asset license gate** under milestone `M17` (*Media Factory and Content Production*). The target runtime surface is `crates/crayon-business/src/media.rs` (Media production pipeline, asset licensing, render runner, and export manifests). Existing codebase inventory confirms Rust 2024 Edition (`rustc 1.100.1`), Axum 0.8 + Tokio backend runtime, and pure-Rust workspace dependencies in `Cargo.toml` with offline registry cache.

Two concrete architectural questions must stay pinned before marking `ADR-030` accepted:
1. Module boundary, persistence/state contract, and error taxonomy inside `crates/crayon-business/src/media.rs`.
2. Trust boundaries, credential zeroization, and failure handling when invoked across `apps/server`, `apps/worker`, `apps/cli`, or `apps/host-agent`.

## Decision drivers

- **Single Rust Runtime Parity:** Zero external Go, Node, or Python sidecar dependencies on the CRAYON backend hot path (`Cargo.toml`).
- **Fail-Closed Boundaries:** Explicit validation, authorization lease checks, and secret redaction before crossing persistence, HTTP, or process boundaries.
- **Deterministic Verification:** All invariants testable offline under `cargo test --workspace` without external cloud credentials or mutable network dependencies.
- **Additive Modularity:** Changes inside `crates/crayon-business/src/media.rs` isolate cleanly behind typed traits and canonical DTOs so downstream milestones do not depend on internal concrete types.

## Options considered

### Option A — Adopted Rust-native modular design for media render manifest pinning, ffmpeg arg isolation, and asset license gate (Recommended)

Implement the domain contract natively inside `crates/crayon-business/src/media.rs` using typed Rust enums, `thiserror` domain errors, explicit lease/capability gates, and JSON/SQL-compatible records registered with `crayon-core` and `crayon-orm`.

- **Pros:** Compiles into a single binary with `crayon-core`; deterministic unit and contract testing; zero cross-runtime serialization hops or license contamination.
- **Cons:** Requires writing and maintaining native Rust protocol/state machines instead of wrapping third-party daemons.
- **Risks:** Scope creep between `M17` and downstream consumers; mitigated via strict crate dependency edges in `Cargo.toml`.

### Option B — Deferred external runtime dependency for media render manifest pinning, ffmpeg arg isolation, and asset license gate

Delegate execution or state storage to an external daemon or out-of-process wrapper and synchronize over local IPC or CLI shelling.

- **Pros:** Shorter initial prototype for complex upstream protocols.
- **Cons:** Violates single-binary deployment and introduces orphaned child processes, platform-specific Windows/Linux differences, and weaker secret zeroization.
- **Risks:** Version drift and unverified security surface outside the Rust type system.

## Decision

Adopt **Option A**, subject to owner approval:

1. **Primary ownership:** Anchor all types, traits, and validation invariants for **Media render manifest pinning, FFmpeg arg isolation, and asset license gate** in `crates/crayon-business/src/media.rs` within milestone `M17` (`MEDIA` domain).
2. **Typed interfaces & error taxonomy:** Expose explicit `Result<T, DomainError>` contracts with zero silent fallbacks (`panic!`/`unwrap()` forbidden in non-test code paths).
3. **Security boundaries:** Validate inputs at API/CLI ingress, scrub credentials with `zeroize` where keys exist, and emit structured audit events to `crayon-observability` / `crayon-core`.
4. **Milestone alignment:** Keep ADR frontmatter `status: proposed` in `.brain/master_task.json` until Section 38 checklist sign-off promotes records post-audit.

## Consequences

- **Positive:** Uniform build (`cargo check --workspace --all-targets`), deterministic offline test coverage, and zero extra runtime processes.
- **Negative:** Higher upfront implementation volume in `crates/crayon-business/src/media.rs` and stricter compile-time coupling checks between domains.
- **Neutral:** Future external connectors remain additive behind trait implementations without altering public callers.

## Security and operations impact

- **Threats:** Unauthorized mutation across tenants/scopes, malformed external inputs, secret leakage in logs/errors, and unclosed resource handles.
- **Mitigations:** Mandatory `crayon-core` scope/lease enforcement, bounded allocations, parameterized persistence queries, and structured error redaction.
- **Observability:** Emit domain counters, structured spans, and failure reason codes mapped to `.brain/requirement_coverage.csv`.
- **Recovery:** Re-run deterministic migrations or idempotent reconciliation routines; reject partial state writes on error.

## Validation plan

- **Automated unit & contract tests:** Execute `cargo test -p crayon-business` covering valid paths, rejected inputs, and fail-closed edge cases.
- **Workspace integration:** Verify `cargo check --workspace --all-targets` and `cargo test --workspace` exit with status `0`.
- **Plan traceability:** Validate `master_task.json` linkage to `ADR-030` via `python .brain/scripts/validate_master_task.py --allow-implementation .brain/master_task.json`.

## Follow-up requirements/tasks

Linked batch items in `.brain/batches/batch_e.json` allocate requirements ``CRY-REQ-MEDIA-PIPELINE-0001`` and executable tasks anchored under `M17`.
