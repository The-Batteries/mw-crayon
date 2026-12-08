# CRAYON Production Readiness Audit Report (`T69`)

- **Audit Date:** `2026-12-09T01:51:00+07:00`
- **Verdict:** **BLOCK** (not ready for unattended production traffic until Wave `W14` `T70`–`T74` complete)
- **Method:** Local-evidence 3-track read-only audit (`prod-audit-backend`, `prod-audit-frontend`, `prod-audit-ops-tests`) + direct workspace test/clippy runs. Zero external scanners invoked.

---

## 1. Automated Verification Baseline

| Suite | Command | Exit Code | Result |
|---|---|---:|---|
| Schema & Validator Tests | `python .brain/scripts/test_validator.py` | `0` | 18/18 passed |
| Master Task Validation | `python .brain/scripts/validate_master_task.py --allow-implementation .brain/master_task.json` | `0` | `tasks=87, requirements=87, errors=0` |
| Web Typecheck | `bun run typecheck` (`apps/web`) | `0` | 0 TS errors |
| Web Unit Suite | `bun test` (`apps/web`) | `0` | 22 pass, 0 fail, 200 `expect()` calls |
| Web Production Bundle | `bun run build` (`apps/web`) | `0` | 61 modules bundled (`dist/`) |
| Rust Workspace Tests | `cargo test --workspace --offline` | `0` | 0 failed across all 17 crates/apps |
| Rust Workspace Clippy | `cargo clippy --workspace --all-targets --offline` | `0` | 0 errors; remaining warnings: unused workspace/crate deps (`crayon-orm` in `crayon-agent`/`apps/server`, `tracing` in `apps/cli`, `smallvec` in `crayon-network`), minor `dead_code`/`collapsible_if` lints |

---

## 2. Production Blockers & Findings (Verified File:Line Evidence)

### P0 — Ship Blockers (Fix Mandatory Before Production Release)

1. **Hardcoded Secret, Bind Address & Non-Configurable Storage Paths**
   - `apps/server/src/state.rs:12` hardcodes `pub const BEARER_SECRET: &[u8] = b"crayon-server-bearer-secret-v1";` with zero environment lookup.
   - `apps/server/src/main.rs:19` hardcodes `127.0.0.1:4040` instead of reading `CRAYON_LISTEN_ADDR` / `PORT` (Coolify/container deployments must bind `0.0.0.0:$PORT`).
   - `apps/server/src/state.rs:38` hardcodes `./data/knowledge` instead of `CRAYON_DATA_DIR`.
2. **Volatile In-Memory-Only Server State**
   - `apps/server/src/state.rs:37-44` initializes `audit`, `cloud`, `billing`, `outreach`, `reach_inbox` purely via `*::default()` inside `Arc<Mutex<...>>`. All ledger entries, consent/suppression records, inbox attributions, and tamper-evident audit chains vanish on server restart.
3. **Request Handler Panics & Missing Server Safeguards**
   - `apps/server/src/middleware.rs:344,351`: `HeaderValue::from_str(&request_id).unwrap()` panics on non-ASCII `x-request-id` header input (unauthenticated DoS vector).
   - `apps/server/src/routes.rs:223,250,304,335,397,481,482`: direct `.lock().unwrap()` panics on mutex poison instead of returning `500`/`503`.
   - `apps/server/src/main.rs:13-25` lacks `tokio::signal` graceful shutdown (`SIGINT`/`SIGTERM`).
   - `apps/server/src/routes.rs:508-538` lacks `DefaultBodyLimit` and CORS configuration for production browser origins.
4. **Frontend Demo Data Override & Unwired Live API Contract**
   - `apps/web/src/features/UniverseViews.tsx:342,361`: `setData({...FALLBACK[id], ...payload})` causes backend object `metrics` (`routes.rs:133-148`) to overwrite `FALLBACK`'s `metrics` array, making `MetricGrid` (`UniverseViews.tsx:430-443`) render empty while `services`/`activity` fall back to static demo items (`UniverseViews.tsx:61-81`).
   - `apps/web/src/lib/api.ts:147`: `normalizeChat` targets `/api/v1/ai/chat/normalize`, mismatching backend `/api/v1/ai/normalize` (`routes.rs:527` -> HTTP 404).
   - `apps/web/src/lib/api.ts:28-37,143`: `universes()` types `{ universes: [...] }` instead of backend `Vec<UniverseSummary>`.
   - Zero calls in `apps/web/src` to backend operational routes (`/api/v1/reach/doctor`, `/api/v1/reach/channels`, `/api/v1/reach/inbox/ingest`, `/api/v1/business/outreach/check`, `/api/v1/business/ledger`, `/api/v1/knowledge/search`, `/api/v1/cloud/status`, `/api/v1/audit`).
5. **Missing Production Asset Hosting, Containerization & CI/CD**
   - No static file / `apps/web/dist` host handler in `apps/server`.
   - Root workspace lacks `.gitignore`, `.dockerignore`, `.env.example`, `Dockerfile`, `.github/workflows/ci.yml`, `.github/workflows/release.yml`, and initialized public Git repository.

### P1 — High Severity (Required for Operational Fidelity)

1. **`App.tsx` Readiness Indicator Uses `navigator.onLine` Only (`apps/web/src/App.tsx:90-101,264-267`):** never polls `api.ready()` / `/readyz`.
2. **Frontend Auth Header Omission (`apps/web/src/lib/api.ts:93-100`):** mutating/protected routes require `x-crayon-role` and HMAC-signed `Authorization: Bearer` header.
3. **Simulated Runtime Boundaries Outside Server:**
   - `crates/crayon-ai`, `crayon-workflow` executor, and `crayon-network` expose schema/protocol state machines and unit tests without outbound HTTP/UDP daemons yet.
   - `apps/worker/src/main.rs:271-277` executes a single bootstrap DAG cycle; `WorkerConfig.once` (`main.rs:26`) is unused.
   - `apps/host-agent/src/main.rs:213,221,271,292` runs deterministic self-check routines with placeholder local keys (`pk_{host_id}`, `SHA256:bootstrapkey`).
   - `UniverseViews.tsx:539-548` SSE tester replays client fixture instead of live server event stream.

### P2 — Low / Maintenance

1. `apps/web/index.html:5` references `/vite.svg`, absent in `apps/web/public/`.
2. Remaining 4 manifest `unused dependency` warnings + clippy style lints (`dead_code` on `sign_bearer_token`/`as_str` non-test build, `collapsible_if`, `bool_comparison`).

---

## 3. Remediation Backlog Created (Wave `W14`)

All P0/P1 items above map directly to TaskOS Wave `W14`:
- **`T70`**: Harden `apps/server` env config (`CRAYON_LISTEN_ADDR`, `CRAYON_BEARER_SECRET`, `CRAYON_DATA_DIR`), zero non-test `.unwrap()`, `DefaultBodyLimit`, CORS, `SIGINT`/`SIGTERM` graceful shutdown, JSON-file durable persistence for audit/ledger/outreach/reach_inbox, and serve `apps/web/dist` static files.
- **`T71`**: Fix `apps/web` API contracts (`/api/v1/ai/normalize`, `UniverseSummary[]`), surface live backend `metrics` + `/api/v1/readyz` polling + Reach Doctor/Channels + Outreach Kill Switch & Audit log views, fix favicon.
- **`T72`**: Create `.gitignore`, `.dockerignore`, `.env.example`, multi-stage production `Dockerfile` (Bun frontend build + Rust release binary), `.github/workflows/ci.yml` (Rust + Web + Python schema), and `.github/workflows/release.yml` (GitHub Release artifacts + Docker/GHCR).
- **`T73`**: Initialize Git, audit for leaked secrets/temp artifacts, create public GitHub repository, push cleanly.
- **`T74`**: Final full-stack verification across Rust, Web, container/CI lint, and `.brain/audit/production_verification.txt`.
