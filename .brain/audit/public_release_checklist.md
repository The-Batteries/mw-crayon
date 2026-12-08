# CRAYON Public Release Checklist (`T73`)

- **Repository:** `The-Batteries/mw-crayon`
- **Visibility:** `public`
- **Default Branch:** `main`
- **Secret Scan:** Verified via `rg` across workspace (no `ghp_`, `gho_`, `github_pat_`, private keys, `sk_live_`, or AWS keys outside redaction unit tests in `crates/crayon-observability/src/redaction.rs`).
- **Ignored Artifacts:** `target/`, `apps/web/node_modules/`, `apps/web/dist/`, `.env`, `data/`, `.plan/.brain/`, `__pycache__/`.
- **CI/CD & Container:** `.github/workflows/ci.yml`, `.github/workflows/release.yml`, `Dockerfile`, `.dockerignore`, `.env.example`.
- **Coolify Readiness:** `Dockerfile` multi-stage build (Bun frontend + Rust `crayon-server` + `/healthz` healthcheck on port `4040`), ready for Coolify GitHub Connector deployment on `main`.
