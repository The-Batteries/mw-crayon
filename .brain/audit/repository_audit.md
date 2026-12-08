# M00 Repository & Toolchain Audit Report

- **Audit ID:** `M00-repo-toolchain-audit`
- **Milestone:** `M00` (`BLUEPRINT.md §27`, lines 3240–3265)
- **Workspace:** `z:\RZ\repository\experiments\mw-crayon`
- **Mode:** Read-only audit (zero source modifications, zero `git init`)
- **Timestamp (UTC):** `2026-12-08T16:12:00Z`

---

## 1. Repository State (`verified_runtime`)

| Field | Value |
|---|---|
| `local_path` | `z:\RZ\repository\experiments\mw-crayon` |
| `is_git_repo` | `false` (`Test-Path .git` -> `False`) |
| `repository_url` | `null` |
| `branch` | `null` |
| `repository_commit` | `null` |
| `dirty_working_tree` | `null` |
| `git status` | Exit `128`: `fatal: not a git repository (or any of the parent directories): .git` |

---

## 2. Workspace File Inventory (`verified_source`)

Total: **6 directories**, **15 files**. Zero `Cargo.toml`, `src/`, `migrations/`, `tests/`, CI workflows, Docker files, `rust-toolchain.toml`, or `.env` templates exist.

### Core Specification Artifacts

| File | Bytes | Lines | SHA256 |
|---|---:|---:|---|
| `.brain\BLUEPRINT.md` | 212,634 | 5,826 | `2260CF79FC39D8C9326A24E8484FEC52B54897AB971DE7E2D62AEDC589345BD1` |
| `.brain\CRAYON_MASTER_TASK_SCHEMA_v1.json` | 20,165 | 400 | `57B0F37BCE23D8FCE249F9E1AC12C7FD2524B6FA8A38A86E021DCA3A53F95E4D` |

### Plan Artifacts (`.plan\`)

- `.plan\crayon-master-plan.md` (227 B)
- `.plan\.brain\taskos.sqlite` (253,952 B)
- `.plan\crayon-master-plan\.leases.local.json` (1,375 B)
- `.plan\crayon-master-plan\ADR-001-crayon-master-plan.md` (146 B)
- `.plan\crayon-master-plan\manifest.json` (1,588 B)
- `.plan\crayon-master-plan\specs\W0.md` (970 B), `W1.md` (642 B), `W2.md` (1,617 B), `W3.md` (645 B)
- `.plan\crayon-master-plan\waves\W0.json` (5,496 B), `W1.json` (4,101 B), `W2.json` (8,314 B), `W3.json` (3,078 B)

---

## 3. Host OS & Hardware (`verified_runtime`)

| Property | Value |
|---|---|
| OS | Microsoft Windows 11 Pro (`10.0.26200`, Build `26200`, 64-bit) |
| CPU | AMD Ryzen 5 7500F 6-Core Processor (6 physical cores / 12 logical processors) |
| RAM | 31.62 GB (`33,948,598,272` bytes) |

---

## 4. Toolchain & CLI Probe (`verified_runtime`)

| Tool | Present | Exit | Version / Output | Path |
|---|---|---:|---|---|
| `rustc` | Yes | 0 | `rustc 1.100.1 (20ddd0171 2026-11-25)` | `C:\Users\bjo16\.cargo\bin\rustc.exe` |
| `cargo` | Yes | 0 | `cargo 1.100.1 (3acc79c0c 2026-11-05)` | `C:\Users\bjo16\.cargo\bin\cargo.exe` |
| `rustup` | Yes | 0 | Active: `stable-x86_64-pc-windows-msvc`; Installed: `stable`, `1.99.1`; Targets: `wasm32-unknown-unknown`, `x86_64-pc-windows-msvc`, `x86_64-unknown-linux-gnu`; Home: `Z:\.rustup` | `C:\Users\bjo16\.cargo\bin\rustup.exe` |
| `loco` | Yes | 0 | `loco 1.2.0` | `C:\Users\bjo16\.cargo\bin\loco.exe` |
| `git` | Yes | 0 | `git version 2.56.0.windows.2` | `C:\Program Files\Git\cmd\git.exe` |
| `docker` | Yes | 0 | `Docker version 29.9.3, build 5457199` | `Z:\Docker\DockerDesktop\resources\bin\docker.exe` |
| `python` | Yes | 0 | `Python 3.12.10` | `C:\Users\bjo16\AppData\Local\Programs\Python\Python312\python.exe` |
| `node` | Yes | 0 | `v26.14.0` | `C:\nvm4w\nodejs\node.exe` |
| `bun` | Yes | 0 | `1.4.5` | `C:\Users\bjo16\AppData\Local\vite-plus\data\fallback-bin\bun.exe` |
| `npm` | Yes (broken) | 1 | `vp: Tool 'npm' not found at C:\Users\bjo16\AppData\Local\nvm\v26.14.0\npm.cmd` | `C:\Users\bjo16\AppData\Local\vite-plus\data\fallback-bin\npm.exe` |
| `dx` | **No** | — | Not on PATH | `null` |
| `psql` | **No** | — | Not on PATH | `null` |
| `sqlite3` | **No** | — | Not on PATH | `null` |
| `ffmpeg` | **No** | — | Not on PATH | `null` |
| `wg` | **No** | — | Not on PATH | `null` |

---

## 5. M00 Repository Audit Checklist Mapping (`BLUEPRINT.md` L3248–L3264)

| # | Line | Checklist Item | Evidence Label | Finding |
|---:|---:|---|---|---|
| 1 | 3248 | Record repo URL, local path, branch, commit SHA, dirty status | `verified_runtime` | Not a git repo (`is_git_repo: false`, `branch: null`, `repository_commit: null`, `git status` exit 128). |
| 2 | 3249 | Inventory all workspace/package manifests | `verified_source` | 0 `Cargo.toml` / `package.json`; only `.brain/` and `.plan/` exist. |
| 3 | 3250 | Record Rust toolchain, target triples, cargo aliases, build profiles | `verified_runtime` | `rustc 1.100.1`, `cargo 1.100.1`, `stable-x86_64-pc-windows-msvc`, 3 targets; no workspace cargo aliases/profiles. |
| 4 | 3251 | Record exact Loco, ORM, SQLx, Axum/Tower, desktop framework versions | `verified_runtime` | Global `loco 1.2.0`; no workspace `Cargo.toml`/`Cargo.lock` for crate versions. |
| 5 | 3252 | Inspect Cargo features and optional dependencies | `not_applicable` | No `Cargo.toml` in workspace. |
| 6 | 3253 | Record current database engine, migrations, seed strategy | `not_applicable` | No app DB config, `migrations/`, or seeds (only `.plan/.brain/taskos.sqlite`). |
| 7 | 3254 | Inventory controllers, services, models, workers, tasks, initializers, config | `not_applicable` | No `src/` directory or backend code. |
| 8 | 3255 | Inventory desktop/frontend routes, components, themes, assets, state patterns | `not_applicable` | No desktop/frontend source files. |
| 9 | 3256 | Record current API routes and DTOs | `not_applicable` | No API routes or DTOs. |
| 10 | 3257 | Inspect auth, session and permission implementation | `not_applicable` | No auth/session/permission code. |
| 11 | 3258 | Inspect test count, test commands, fixtures and failures | `not_applicable` | 0 tests, no `tests/` or fixtures. |
| 12 | 3259 | Inspect formatting, clippy, CI workflows and release process | `not_applicable` | No `rustfmt.toml`, `clippy.toml`, `.github/workflows/`, or release config. |
| 13 | 3260 | Inspect Docker/Compose, deployment files and environment templates | `not_applicable` | No Dockerfile, compose, deployment manifests, or `.env.example`. |
| 14 | 3261 | Identify secrets accidentally committed or exposed in examples | `verified_source` | Zero secrets exposed; no `.env`, key, or credential files present. |
| 15 | 3262 | Identify duplicate modules, unused dependencies, placeholder code, TODOs | `not_applicable` | No source modules or dependency manifests. |
| 16 | 3263 | Run baseline format/check/test/lint commands without changing source | `not_applicable` | Cannot run `cargo fmt/check/test/clippy` without `Cargo.toml`; deferred to M02 scaffold. |
| 17 | 3264 | Record OS/tooling prerequisites and reproducibility gaps | `verified_runtime` | Windows 11 Pro; missing `dx`, `psql`, `sqlite3`, `ffmpeg`, `wg`; broken `npm` shim; no `.git`, `rust-toolchain.toml`, or Cargo workspace. |

---

## 6. Reproducibility Gaps & Prerequisites

1. **No Git repository (High):** `.git` does not exist; provenance, commits, and branch tracking are unavailable until initialized.
2. **No Cargo workspace / lockfile (High):** Zero `Cargo.toml` or `Cargo.lock`; baseline build/lint/test gates cannot execute.
3. **No `rust-toolchain.toml` (Medium):** Host defaults to `stable-x86_64-pc-windows-msvc` (`1.100.1`) without repo-level pinning.
4. **Missing domain CLIs (Medium):** `dx`, `psql`, `sqlite3`, `ffmpeg`, and `wg` are absent from `PATH`.
5. **Broken `npm` shim (Low):** `vite-plus` fallback `npm.exe` exits 1 (`nvm\v26.14.0\npm.cmd` missing); `bun 1.4.5` and `node v26.14.0` are functional.
