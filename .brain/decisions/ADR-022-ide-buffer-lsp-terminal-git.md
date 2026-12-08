# ADR-022 — IDE incremental text buffer, LSP lifecycle, terminal, and Git guards

- Status: proposed
- Date: 2026-12-08
- Owners: Crayon architecture owner; IDE domain owner
- Related requirements: EC-M12-0001; GATE-M12; ADR-022
- Related domains: IDE (U04-DEVELOPER; M12)
- Supersedes: none

## Context
Contract question: which verified architecture and boundaries govern ide incremental text buffer, lsp lifecycle, terminal, and Git guards?

M12 must deliver incremental text buffer, LSP lifecycle, terminal policy, Git guards, and AI patch preview. Contract risk for M12 is medium: external file edits overwriting unsaved user buffers. In `.brain/audit/reference_ledger.json`, `ref-16-zed` is verified with a critical crate-level license split: GPUI/extension APIs are Apache-2.0, while core editor/collab crates are GPLv3 with historical AGPLv3 references. CRAYON adopts automated license auditing, strict crate separation, and high-performance editing concepts; it rejects linking GPLv3/AGPLv3 editor/collab crates into non-GPL binaries. `ref-08-opencode` is verified MIT and informs multi-surface UX and hybrid TypeScript/Rust boundaries; autonomous execution requires sandboxing and explicit approval gates.

## Decision drivers
- Functional requirements: incremental editing, undo/redo, diagnostics/completion via LSP, terminal sessions, Git status/diff, AI patch preview.
- Security: command-injection resistance, explicit approval for destructive Git actions, license contamination avoidance.
- Reliability: unsaved buffers win over external edits until conflict is resolved; LSP restarts cleanly.
- Performance: rope/piece-table edits and incremental reindex; bounded LSP response handling.
- Maintainability: no GPL/AGPL crate coupling; capability-scoped IDE services.
- Compatibility: standard LSP protocol and Git CLI/file conventions.
- Cost/resource limits: reuse workspace/KNOW context rather than a second index stack.

## Options considered
### Option A
Rust-native modular design for ide incremental text buffer, lsp lifecycle, terminal, and Git guards. Pros: license-safe, CRAYON-owned conflict policy, explicit guardrails for terminal/Git. Cons: more implementation work for buffer and LSP plumbing. Risks: subtle editor-state bugs and LSP vendor quirks.

### Option B
Deferred external runtime dependency for ide incremental text buffer, lsp lifecycle, terminal, and Git guards. Pros: faster feature breadth by reusing an editor/agent runtime. Cons: GPL/AGPL contamination risk, weaker buffer-conflict control, autonomous execution surface. Risks: license violation and accidental destructive commands or buffer loss.

## Decision
This ADR proposes Option A.

- Text buffers are incremental, transaction-logged, and workspace-scoped; unsaved changes are never silently replaced by external file changes.
- LSP servers are per-workspace processes with explicit capabilities, timeouts, cancellation, and restart/backoff policy; untrusted servers run with least privilege.
- Terminal sessions are typed capabilities, not arbitrary string injection from UI/AI paths; command previews and allow/deny policy apply to agent-originated commands.
- Git actions expose status/diff as read-only by default; destructive or history-rewriting operations require explicit user confirmation and dry-run output.
- AI patches are previewed as diffs and applied transactionally to buffers/files with conflict detection.
- Zed/OpenCode concepts are used only as architecture references; no GPLv3/AGPLv3 editor/collab crate or closed service dependency is linked.

## Consequences
Positive: license-safe core, safer user data handling, predictable LSP/terminal lifecycle, explicit AI patch review.
Negative: initial editor parity is lower than mature editors.
Neutral: LSP and Git services can evolve behind stable capability interfaces.

## Security and operations impact
Threats: command injection, secret exposure in terminal/logs, license contamination, external edit overwrite, malicious LSP server. Permissions: terminal/LSP/Git capabilities are separately granted and revocable; agent-originated actions require approval. Migration: existing workspace files are opened as-is; conflict prompts appear on first divergence. Backup/recovery: buffer snapshots and transaction logs are recoverable; Git remains the source of truth for committed files. Observability: log capability decisions, LSP crashes, terminal policy denials, Git guard prompts, and patch apply results; redact command arguments and file contents.

## Validation plan
POC: one workspace with buffer edits, external file change, LSP diagnostics/completion, terminal policy denial, Git destructive guard, and AI patch preview. Tests: undo/redo correctness, external-edit conflict, LSP restart/cancel, terminal injection denial, Git guard confirmation, patch rollback, and license audit. Measurements: edit latency, LSP response p95, and patch apply time. Evidence: EC-M12-0001 integration/security checks and GATE-M12 review.

## Follow-up requirements/tasks
- IDE-BUFFER-01: incremental buffer and conflict contract.
- IDE-LSP-01: lifecycle, capability, and cancellation policy.
- IDE-TERM-01: typed terminal capability and guard policy.
- IDE-GIT-01: destructive-action guard and dry-run contract.
- IDE-PATCH-01: transactional AI patch preview/apply.
- IDE-LICENSE-01: CI license audit for editor dependencies.
