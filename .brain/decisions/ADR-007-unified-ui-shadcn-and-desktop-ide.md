# ADR-007 — Unified UI stack: React Vite Tailwind shadcn/ui and Rust desktop IDE engine

- Status: proposed
- Date: 2026-12-08
- Owners: DESKTOP domain owner (unassigned); architecture reviewer (unassigned)
- Related requirements: `CRY-REQ-DESKTOP-SHELL-0001`, `CRY-REQ-IDE-BUFFER-0001`
- Related domains: DESKTOP, IDE (U04-DEVELOPER, M04)
- Supersedes: none

## Context

`BLUEPRINT.md` v2.1.0 assigns **Unified UI stack: React Vite Tailwind shadcn/ui and Rust desktop IDE engine** under milestone `M04` (*Unified Shell, Web UI (shadcn/ui) and Desktop Host*). The target runtime surface is `apps/web/src/App.tsx` (React + Vite + Tailwind + shadcn/ui dashboard and desktop host shell). Existing codebase inventory confirms Rust 2024 Edition (`rustc 1.100.1`), Axum 0.8 + Tokio backend runtime, and pure-Rust workspace dependencies in `Cargo.toml` with offline registry cache.

Two concrete architectural questions must stay pinned before marking `ADR-007` accepted:
1. Module boundary, persistence/state contract, and error taxonomy inside `apps/web/src/App.tsx`.
2. Trust boundaries, credential zeroization, and failure handling when invoked across `apps/server`, `apps/worker`, `apps/cli`, or `apps/host-agent`.

## Decision drivers

- **Single Rust Runtime Parity:** Zero external Go, Node, or Python sidecar dependencies on the CRAYON backend hot path (`Cargo.toml`).
- **Fail-Closed Boundaries:** Explicit validation, authorization lease checks, and secret redaction before crossing persistence, HTTP, or process boundaries.
- **Deterministic Verification:** All invariants testable offline under `cargo test --workspace` without external cloud credentials or mutable network dependencies.
- **Additive Modularity:** Changes inside `apps/web/src/App.tsx` isolate cleanly behind typed traits and canonical DTOs so downstream milestones do not depend on internal concrete types.

## Options considered

### Option A — Adopted Rust-native modular design for unified ui stack: react vite tailwind shadcn/ui and rust desktop ide engine (Recommended)

Implement the domain contract natively inside `apps/web/src/App.tsx` using typed Rust enums, `thiserror` domain errors, explicit lease/capability gates, and JSON/SQL-compatible records registered with `crayon-core` and `crayon-orm`.

- **Pros:** Compiles into a single binary with `crayon-core`; deterministic unit and contract testing; zero cross-runtime serialization hops or license contamination.
- **Cons:** Requires writing and maintaining native Rust protocol/state machines instead of wrapping third-party daemons.
- **Risks:** Scope creep between `M04` and downstream consumers; mitigated via strict crate dependency edges in `Cargo.toml`.

### Option B — Deferred external runtime dependency for unified ui stack: react vite tailwind shadcn/ui and rust desktop ide engine

Delegate execution or state storage to an external daemon or out-of-process wrapper and synchronize over local IPC or CLI shelling.

- **Pros:** Shorter initial prototype for complex upstream protocols.
- **Cons:** Violates single-binary deployment and introduces orphaned child processes, platform-specific Windows/Linux differences, and weaker secret zeroization.
- **Risks:** Version drift and unverified security surface outside the Rust type system.

## Decision

Adopt **Option A**, subject to owner approval:

1. **Primary ownership:** Anchor all types, traits, and validation invariants for **Unified UI stack: React Vite Tailwind shadcn/ui and Rust desktop IDE engine** in `apps/web/src/App.tsx` within milestone `M04` (`DESKTOP` domain).
2. **Typed interfaces & error taxonomy:** Expose explicit `Result<T, DomainError>` contracts with zero silent fallbacks (`panic!`/`unwrap()` forbidden in non-test code paths).
3. **Security boundaries:** Validate inputs at API/CLI ingress, scrub credentials with `zeroize` where keys exist, and emit structured audit events to `crayon-observability` / `crayon-core`.
4. **Milestone alignment:** Keep ADR frontmatter `status: proposed` in `.brain/master_task.json` until Section 38 checklist sign-off promotes records post-audit.

## Consequences

- **Positive:** Uniform build (`cargo check --workspace --all-targets`), deterministic offline test coverage, and zero extra runtime processes.
- **Negative:** Higher upfront implementation volume in `apps/web/src/App.tsx` and stricter compile-time coupling checks between domains.
- **Neutral:** Future external connectors remain additive behind trait implementations without altering public callers.

## Security and operations impact

- **Threats:** Unauthorized mutation across tenants/scopes, malformed external inputs, secret leakage in logs/errors, and unclosed resource handles.
- **Mitigations:** Mandatory `crayon-core` scope/lease enforcement, bounded allocations, parameterized persistence queries, and structured error redaction.
- **Observability:** Emit domain counters, structured spans, and failure reason codes mapped to `.brain/requirement_coverage.csv`.
- **Recovery:** Re-run deterministic migrations or idempotent reconciliation routines; reject partial state writes on error.

## Validation plan

- **Automated unit & contract tests:** Execute `cargo test -p crayon-core` covering valid paths, rejected inputs, and fail-closed edge cases.
- **Workspace integration:** Verify `cargo check --workspace --all-targets` and `cargo test --workspace` exit with status `0`.
- **Plan traceability:** Validate `master_task.json` linkage to `ADR-007` via `python .brain/scripts/validate_master_task.py --allow-implementation .brain/master_task.json`.

## Follow-up requirements/tasks

Linked batch items in `.brain/batches/batch_a.json` allocate requirements ``CRY-REQ-DESKTOP-SHELL-0001`, `CRY-REQ-IDE-BUFFER-0001`` and executable tasks anchored under `M04`.
