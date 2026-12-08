<div align="center">

<img src="assets/png/crayon-hero-banner.png" alt="MoonWitness × A-L-L-A-H.com — CRAYON COLORING UNIVERSE Hero Banner" width="100%" />

<br />

<img src="assets/svg/crayon-logo-wordmark.svg" alt="CRAYON — COLORING UNIVERSE · MOONWITNESS" width="420" />

### *We observe with proof. We stay inside the lines. We color the universes.*

[![Rust 2024](https://img.shields.io/badge/Rust-2024_Edition_(1.100.1)-09090B?style=for-the-badge&logo=rust&logoColor=22D3EE)](Cargo.toml)
[![Frontend React + Vite](https://img.shields.io/badge/Web-React_18_+_Vite_+_shadcn/ui-09090B?style=for-the-badge&logo=react&logoColor=EC4899)](apps/web/package.json)
[![Blueprint v2.1.0](https://img.shields.io/badge/Blueprint-v2.1.0_Approved-09090B?style=for-the-badge&color=8B5CF6)](.brain/BLUEPRINT.md)
[![Brand DNA](https://img.shields.io/badge/Brand_DNA-MoonWitness_%C3%97_ALLAH-09090B?style=for-the-badge&color=F59E0B)](assets/BRAND_DNA.md)

</div>

---

## Ringkasan Proyek

**CRAYON — COLORING UNIVERSE** adalah platform operasi terpadu berbasis **Rust** dan **React + TypeScript (`shadcn/ui`)** yang menyatukan **12 domain operasional (*Universes*)** ke dalam satu runtime modular, diikat oleh prinsip pembuktian **MoonWitness** (*every claim verified inside the lines*) dan narasi semesta **A-L-L-A-H.com | Empire of Light**.

Dokumen arsitektur induk berada di [`.brain/BLUEPRINT.md`](.brain/BLUEPRINT.md), backlog terstruktur mengikuti [`CRAYON_MASTER_TASK_SCHEMA_v1.json`](.brain/CRAYON_MASTER_TASK_SCHEMA_v1.json), dan narasi lengkap ekosistem tersedia di [`docs/NARRATIVE.md`](docs/NARRATIVE.md).

---

## Peta 12 Universes & Workspace Rust + Web

| ID | Universe | Tinta Spektral | Crate / App Terkait | Fokus Utama |
|---|---|---|---|---|
| **U01** | **Core** | Cyan `#22D3EE` | [`crates/crayon-core`](crates/crayon-core), [`crates/crayon-orm`](crates/crayon-orm) | Identitas, RBAC/ABAC, sesi, brankas rahasia AES-GCM, audit append-only, meta-ORM & registry addon |
| **U02** | **AI** | Violet `#8B5CF6` | [`crates/crayon-ai`](crates/crayon-ai) | Gateway AI kanonik (OpenAI, Anthropic, Gemini), pool akun terenkripsi, kuota & routing adaptif |
| **U03** | **Agent** | Magenta `#EC4899` | [`crates/crayon-agent`](crates/crayon-agent) | Harness eksekusi agen, gerbang izin tool, checkpointing, organisasi agen & lease eksklusif |
| **U04** | **Developer** | Amber `#F59E0B` | [`apps/web`](apps/web), [`apps/cli`](apps/cli), [`apps/desktop`](apps/desktop) | Dashboard web MoonWitness × CRAYON (`shadcn/ui`), CLI native, IDE & terminal terintegrasi |
| **U05** | **Automation** | Emerald `#10B981` | [`crates/crayon-workflow`](crates/crayon-workflow) | Mesin workflow DAG tahan-henti (*durable execution*), trigger, & log eksekusi deterministik |
| **U06** | **Work** | Cyan `#22D3EE` | [`crates/crayon-work`](crates/crayon-work) | Proyek, work item, graf dependensi DAG, & orkestrasi tugas manusia/agen |
| **U07** | **Knowledge** | Violet `#8B5CF6` | [`crates/crayon-knowledge`](crates/crayon-knowledge) | Vault Markdown ber-identitas persisten, indexing pencarian, & gerbang retrieval |
| **U08** | **Cloud** | Magenta `#EC4899` | [`crates/crayon-cloud`](crates/crayon-cloud), [`apps/host-agent`](apps/host-agent) | Katalog layanan, deployment, manajemen domain/TLS, & agen host jarak jauh |
| **U09** | **Network** | Amber `#F59E0B` | [`crates/crayon-network`](crates/crayon-network) | Server RADIUS (RFC 2865/2866 + RFC 9765 TLS), profil VSA, akuntansi ISP, & kontrol VPN |
| **U10** | **Business** | Emerald `#10B981` | [`crates/crayon-business`](crates/crayon-business) | Billing ledger *append-only*, langganan, penagihan multi-mata uang, & kontrol kuota |
| **U11** | **Growth** | Magenta `#EC4899` | [`crates/crayon-business`](crates/crayon-business) | Engine konten terstruktur, jadwal distribusi media, & alur outreach terkelola |
| **U12** | **Observability** | Cyan `#22D3EE` | [`crates/crayon-observability`](crates/crayon-observability) | Telemetri terstruktur (log, metrik, trace) dengan redaksi rahasia otomatis |

Layanan backend & runner utama:
- [`apps/server`](apps/server) — HTTP API & Command Center backend berbasis **Axum 0.8 + Tokio**
- [`apps/worker`](apps/worker) — Background job & workflow runner
- [`apps/cli`](apps/cli) — CLI operasional CRAYON
- [`apps/host-agent`](apps/host-agent) — Agen host untuk orkestrasi node & TLS
- [`apps/desktop`](apps/desktop) — Entrypoint desktop shell native
- [`apps/web`](apps/web) — Frontend dashboard **React 18 + TypeScript + Vite + Tailwind CSS v4 + `shadcn/ui`**

---

## Brand Asset Pack (`assets/`)

Seluruh aset visual dan panduan identitas tersimpan di [`assets/BRAND_DNA.md`](assets/BRAND_DNA.md):

- **PNG Resolusi Penuh ([`assets/png/`](assets/png/)):**
  - [`crayon-hero-banner.png`](assets/png/crayon-hero-banner.png) — Banner utama *Empire of Light × CRAYON*
  - [`crayon-artwork-universes.png`](assets/png/crayon-artwork-universes.png) — Artwork spektral 12 universe
  - [`crayon-dashboard-preview.png`](assets/png/crayon-dashboard-preview.png) — Pratinjau konsep Shadow Command Center
  - [`crayon-logo-mark.png`](assets/png/crayon-logo-mark.png) — Emblem MoonWitness × CRAYON (1024×1024)
  - [`crayon-app-icon.png`](assets/png/crayon-app-icon.png) — Ikon aplikasi (1024×1024)
- **Vektor SVG ([`assets/svg/`](assets/svg/)):** [`crayon-logo.svg`](assets/svg/crayon-logo.svg), [`crayon-logo-wordmark.svg`](assets/svg/crayon-logo-wordmark.svg), [`crayon-logo-mono-dark.svg`](assets/svg/crayon-logo-mono-dark.svg), [`crayon-logo-mono-light.svg`](assets/svg/crayon-logo-mono-light.svg), [`crayon-favicon.svg`](assets/svg/crayon-favicon.svg), [`crayon-badge-moonwitness.svg`](assets/svg/crayon-badge-moonwitness.svg).
- **12 Ikon Universe ([`assets/icons/`](assets/icons/)):** [`u01-core.svg`](assets/icons/u01-core.svg) hingga [`u12-observability.svg`](assets/icons/u12-observability.svg).
- **Tipografi ([`assets/fonts/`](assets/fonts/)):** [`fonts.css`](assets/fonts/fonts.css) & [`TYPOGRAPHY.md`](assets/fonts/TYPOGRAPHY.md) (*Space Grotesk*, *Inter*, *JetBrains Mono*).
- **10 Referensi Visual ([`assets/references/`](assets/references/)):**
  [`ref-01-rocksoul-diary-1.jpg`](assets/references/ref-01-rocksoul-diary-1.jpg), [`ref-02-rocksoul-diary-2.jpg`](assets/references/ref-02-rocksoul-diary-2.jpg), [`ref-03-shadow-command-center-v1.jpg`](assets/references/ref-03-shadow-command-center-v1.jpg), [`ref-04-moonwitness-landing.jpg`](assets/references/ref-04-moonwitness-landing.jpg), [`ref-05-shadow-command-center-v2.jpg`](assets/references/ref-05-shadow-command-center-v2.jpg), [`ref-06-allah-war-room-1.jpg`](assets/references/ref-06-allah-war-room-1.jpg), [`ref-07-allah-war-room-2.jpg`](assets/references/ref-07-allah-war-room-2.jpg), [`ref-08-allah-nine-worlds-crayon.jpg`](assets/references/ref-08-allah-nine-worlds-crayon.jpg), [`ref-09-allah-empire-of-light-v1.jpg`](assets/references/ref-09-allah-empire-of-light-v1.jpg), [`ref-10-allah-empire-of-light-v2.jpg`](assets/references/ref-10-allah-empire-of-light-v2.jpg).

<div align="center">
  <img src="assets/png/crayon-dashboard-preview.png" alt="CRAYON Command Center Concept Preview" width="48%" />
  <img src="assets/png/crayon-artwork-universes.png" alt="CRAYON 12 Universes Spectral Artwork" width="48%" />
</div>

---

## Struktur Perencanaan & Verifikasi (`.brain/`)

| Path | Isi |
|---|---|
| [`.brain/BLUEPRINT.md`](.brain/BLUEPRINT.md) | Blueprint arsitektur `v2.1.0` (`approved`) |
| [`.brain/CRAYON_MASTER_TASK_SCHEMA_v1.json`](.brain/CRAYON_MASTER_TASK_SCHEMA_v1.json) | Skema JSON Draft 2020-12 untuk master backlog |
| [`.brain/decisions/`](.brain/decisions) | 35 Architecture Decision Records (`ADR-001`–`ADR-035`) |
| [`.brain/batches/`](.brain/batches) | `contract.json` + `batch_a.json`..`batch_f.json` |
| [`.brain/scripts/`](.brain/scripts) | `validate_master_task.py`, `merge_batches.py`, `export_reports.py`, `test_validator.py` |
| [`.brain/audit/`](.brain/audit) | Audit repositori & ledger referensi |

---

## Cara Menjalankan & Memverifikasi

```powershell
# 1. Validasi seluruh skema perencanaan & laporan
python .brain/scripts/test_validator.py
python .brain/scripts/validate_master_task.py --allow-implementation .brain/master_task.json

# 2. Build & test workspace Rust (2024 Edition)
cargo check --workspace --all-targets
cargo test --workspace

# 3. Typecheck, test, dan build dashboard web (gunakan bun)
bun --cwd apps/web run typecheck
bun --cwd apps/web test
bun --cwd apps/web run build
```
