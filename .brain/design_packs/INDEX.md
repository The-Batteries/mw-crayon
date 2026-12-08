# Design Packs INDEX (BLUEPRINT §41)

Top-level index of the 12 Universe design packs. Each universe defines a bounded context with exclusive write-ownership of its crates/apps, a capability tree keyed by `CRY-REQ-*` requirement IDs, ADR cross-references, and an explicit security/verification boundary.

---

## U01-CORE — Core Platform

**Requirement namespaces:** `AUDIT`, `ARCH`, `CORE`, `ORM`, `ADDON`, `REL`
**Code ownership:** `crates/crayon-core`, `crates/crayon-orm`

```mermaid
flowchart LR
  subgraph U01["U01-CORE Context"]
    CORE["crayon-core<br/>(kernel, config, audit, addons)"]
    ORM["crayon-orm<br/>(entity store, migrations)"]
  end
  AI["U02 crayon-ai"] --> CORE
  AGENT["U03 crayon-agent"] --> CORE
  FLOW["U05 crayon-workflow"] --> ORM
  WORK["U06 crayon-work"] --> ORM
  KNOW["U07 crayon-knowledge"] --> ORM
  OBS["U12 crayon-observability"] --> CORE
  CORE --> DB[(SQLite/Postgres)]
```

**Bounded context & write-ownership:** U01 owns the kernel, audit ledger, addon/registry lifecycle, and the ORM/entity layer. Only U01 packs may write to `crates/crayon-core` and `crates/crayon-orm`; all other universes consume these via public APIs (traits + events) and may not bypass them with direct DB or kernel access.

**Capability tree:**
- `CRY-REQ-CORE-001` Kernel bootstrapping & lifecycle
- `CRY-REQ-CORE-002` Configuration & feature flags
- `CRY-REQ-AUDIT-001` Append-only audit ledger
- `CRY-REQ-AUDIT-002` Audit query/export API
- `CRY-REQ-ARCH-001` Hexagonal crate architecture enforcement
- `CRY-REQ-ARCH-002` Inter-universe event bus contract
- `CRY-REQ-ORM-001` Entity schema & migrations
- `CRY-REQ-ORM-002` Repository pattern / unit-of-work
- `CRY-REQ-ADDON-001` Addon manifest & registry
- `CRY-REQ-ADDON-002` Sandboxed addon loading
- `CRY-REQ-REL-001` Release versioning & migration tooling

**ADR cross-references:** ADR-001 (monorepo/crate layout), ADR-002 (hexagonal architecture), ADR-003 (event bus), ADR-004 (ORM choice), ADR-005 (audit ledger design), ADR-006 (addon sandboxing).

**Security/Verification boundary:** All mutations entering U01 must pass schema validation and be audit-logged before persistence. Verification: `cargo test -p crayon-core -p crayon-orm`, architecture lint (no outbound deps beyond `crayon-core` contracts), migration dry-run in CI.

---

## U02-AI — AI Gateway & Routing

**Requirement namespaces:** `AIGW`, `AIROUTER`
**Code ownership:** `crates/crayon-ai`

```mermaid
flowchart LR
  subgraph U02["U02-AI Context"]
    GW["AI Gateway<br/>(provider adapters)"]
    ROUTER["AI Router<br/>(policy, fallback, cost)"]
  end
  AGENT["U03 crayon-agent"] --> ROUTER
  FLOW["U05 crayon-workflow"] --> ROUTER
  ROUTER --> GW
  GW --> OPENAI["OpenAI"]
  GW --> ANTH["Anthropic"]
  GW --> LOCAL["Local LLM"]
  OBS["U12 crayon-observability"] --> GW
```

**Bounded context & write-ownership:** U02 owns all LLM provider integrations and routing policy. It never persists business entities (delegates to U01 ORM); other universes access models only through the `crayon-ai` router interface.

**Capability tree:**
- `CRY-REQ-AIGW-001` Provider adapter contract (OpenAI/Anthropic/local)
- `CRY-REQ-AIGW-002` Streaming & token accounting
- `CRY-REQ-AIGW-003` Secret/credential vault integration
- `CRY-REQ-AIROUTER-001` Policy-based model selection
- `CRY-REQ-AIROUTER-002` Fallback & retry orchestration
- `CRY-REQ-AIROUTER-003` Cost/quota enforcement

**ADR cross-references:** ADR-007 (gateway abstraction), ADR-008 (routing policy engine), ADR-009 (credential vault), ADR-010 (streaming protocol).

**Security/Verification boundary:** API keys never leave the vault; prompts/responses redacted before audit. Verification: `cargo test -p crayon-ai`, mocked provider contract tests, quota simulation suite.

---

## U03-AGENT — Agent Runtime & Organization

**Requirement namespaces:** `AGENT`, `AGENTORG`
**Code ownership:** `crates/crayon-agent`

```mermaid
flowchart LR
  subgraph U03["U03-AGENT Context"]
    RUN["Agent Runtime<br/>(loop, tools, memory)"]
    ORG["Agent Org<br/>(roles, teams, delegation)"]
  end
  RUN --> AI["U02 crayon-ai"]
  RUN --> KNOW["U07 crayon-knowledge"]
  ORG --> RUN
  FLOW["U05 crayon-workflow"] --> ORG
  DESKTOP["U04 apps/desktop"] --> ORG
```

**Bounded context & write-ownership:** U03 owns agent execution loops, tool invocation, and multi-agent organization. It writes only to `crates/crayon-agent`; persistence goes through U01 ORM, model calls through U02.

**Capability tree:**
- `CRY-REQ-AGENT-001` Agent execution loop (plan-act-observe)
- `CRY-REQ-AGENT-002` Tool registry & invocation contract
- `CRY-REQ-AGENT-003` Short/long-term memory interface
- `CRY-REQ-AGENTORG-001` Role & capability definitions
- `CRY-REQ-AGENTORG-002` Delegation & supervisor hierarchy
- `CRY-REQ-AGENTORG-003` Inter-agent messaging

**ADR cross-references:** ADR-011 (agent loop design), ADR-012 (tool contract), ADR-013 (org/delegation model).

**Security/Verification boundary:** Tool calls sandboxed and allow-listed per role; agent output validated before side effects. Verification: `cargo test -p crayon-agent`, deterministic replay harness, delegation-policy unit tests.

---

## U04-DEVELOPER — Developer Surfaces

**Requirement namespaces:** `DESKTOP`, `IDE`
**Code ownership:** `apps/desktop`, `apps/cli`, `apps/web`

```mermaid
flowchart LR
  subgraph U04["U04-DEVELOPER Context"]
    DESK["apps/desktop<br/>(Tauri shell)"]
    CLI["apps/cli"]
    WEB["apps/web"]
  end
  DESK --> CORE["U01 crayon-core"]
  CLI --> CORE
  WEB --> GWAPI["API gateway (U08)"]
  DESK --> AGENT["U03 crayon-agent"]
```

**Bounded context & write-ownership:** U04 owns all human-facing developer surfaces. Apps contain no business logic; they compose U01/U03 APIs. Write-ownership limited to `apps/desktop`, `apps/cli`, `apps/web`.

**Capability tree:**
- `CRY-REQ-DESKTOP-001` Desktop shell (Tauri) packaging
- `CRY-REQ-DESKTOP-002` Native integrations (tray, FS watch)
- `CRY-REQ-IDE-001` Editor/workspace views
- `CRY-REQ-IDE-002` Agent control & inspection UI
- `CRY-REQ-IDE-003` CLI parity with desktop commands

**ADR cross-references:** ADR-014 (Tauri choice), ADR-015 (CLI/desktop command parity), ADR-016 (web vs desktop split).

**Security/Verification boundary:** Apps authenticate via U01 identity; no direct DB or provider credentials on the client. Verification: `cargo test` for CLI, Playwright/e2e for desktop/web, packaging smoke test in CI.

---

## U05-AUTOMATION — Workflow Engine

**Requirement namespaces:** `FLOW`
**Code ownership:** `crates/crayon-workflow`

```mermaid
flowchart LR
  subgraph U05["U05-AUTOMATION Context"]
    DSL["Flow DSL parser"]
    ENG["Execution engine<br/>(DAG, retries, triggers)"]
  end
  ENG --> AI["U02 crayon-ai"]
  ENG --> AGENT["U03 crayon-agent"]
  ENG --> ORM["U01 crayon-orm"]
  WORK["U06 crayon-work"] --> ENG
  OBS["U12 crayon-observability"] --> ENG
```

**Bounded context & write-ownership:** U05 owns flow definitions, trigger scheduling, and DAG execution. Sole writer of `crates/crayon-workflow`; emits events consumed by U06/U12.

**Capability tree:**
- `CRY-REQ-FLOW-001` Flow DSL schema & validation
- `CRY-REQ-FLOW-002` DAG executor with retries/compensation
- `CRY-REQ-FLOW-003` Triggers (cron, webhook, event)
- `CRY-REQ-FLOW-004` Human-in-the-loop approval steps

**ADR cross-references:** ADR-017 (DSL design), ADR-018 (execution/ordering semantics), ADR-019 (trigger bus).

**Security/Verification boundary:** Flow steps execute under caller's capability set; external webhooks signature-verified. Verification: `cargo test -p crayon-workflow`, property tests on DAG scheduler, replay-from-event tests.

---

## U06-WORK — Work Management

**Requirement namespaces:** `WORK`
**Code ownership:** `crates/crayon-work`

```mermaid
flowchart LR
  subgraph U06["U06-WORK Context"]
    TASKS["Tasks/Projects domain"]
    SLATE["SLA & assignment engine"]
  end
  TASKS --> ORM["U01 crayon-orm"]
  FLOW["U05 crayon-workflow"] --> TASKS
  BIZ["U10 crayon-business"] --> SLATE
  OBS["U12 crayon-observability"] --> SLATE
```

**Bounded context & write-ownership:** U06 owns task/project entities and assignment logic. Writes only via U01 ORM repositories; no other universe mutates work entities directly.

**Capability tree:**
- `CRY-REQ-WORK-001` Task/project entity model
- `CRY-REQ-WORK-002` Assignment & SLA engine
- `CRY-REQ-WORK-003` Status boards & reporting API
- `CRY-REQ-WORK-004` Automation hooks (to U05)

**ADR cross-references:** ADR-020 (work domain model), ADR-021 (SLA engine).

**Security/Verification boundary:** Role-scoped visibility on work items; state transitions validated by domain invariants. Verification: `cargo test -p crayon-work`, invariant fuzz tests on transitions.

---

## U07-KNOWLEDGE — Knowledge & Retrieval

**Requirement namespaces:** `KNOW`
**Code ownership:** `crates/crayon-knowledge`

```mermaid
flowchart LR
  subgraph U07["U07-KNOWLEDGE Context"]
    INGEST["Ingestion & chunking"]
    RETRIEVE["Vector + hybrid retrieval"]
  end
  INGEST --> ORM["U01 crayon-orm"]
  RETRIEVE --> VEC[(Vector store)]
  AGENT["U03 crayon-agent"] --> RETRIEVE
  INGEST --> AI["U02 crayon-ai (embeddings)"]
```

**Bounded context & write-ownership:** U07 owns ingestion pipelines, embedding indices, and retrieval APIs. Sole writer of `crates/crayon-knowledge` and the vector index; agents consume retrieval read-only.

**Capability tree:**
- `CRY-REQ-KNOW-001` Document ingestion & chunking
- `CRY-REQ-KNOW-002` Embedding pipeline
- `CRY-REQ-KNOW-003` Hybrid (vector+BM25) retrieval
- `CRY-REQ-KNOW-004` Knowledge ACLs & tenancy

**ADR cross-references:** ADR-022 (vector store choice), ADR-023 (retrieval ranking), ADR-024 (ingestion idempotency).

**Security/Verification boundary:** ACL-filtered retrieval (no cross-tenant leakage); PII scrub on ingestion. Verification: `cargo test -p crayon-knowledge`, retrieval recall benchmarks, ACL leak tests.

---

## U08-CLOUD — Cloud & Host Agent

**Requirement namespaces:** `CLOUD`
**Code ownership:** `crates/crayon-cloud`, `apps/host-agent`

```mermaid
flowchart LR
  subgraph U08["U08-CLOUD Context"]
    CTRL["crayon-cloud<br/>(control plane, tenancy)"]
    HOST["apps/host-agent<br/>(node daemon)"]
  end
  HOST --> CTRL
  CTRL --> CORE["U01 crayon-core"]
  NET["U09 crayon-network"] --> HOST
  OBS["U12 crayon-observability"] --> HOST
```

**Bounded context & write-ownership:** U08 owns the SaaS control plane and the on-node host agent daemon. Sole writer of `crates/crayon-cloud` and `apps/host-agent`; other universes deploy onto, but never modify, this plane.

**Capability tree:**
- `CRY-REQ-CLOUD-001` Tenant provisioning & isolation
- `CRY-REQ-CLOUD-002` Node enrollment & mTLS identity
- `CRY-REQ-CLOUD-003` Rollout/upgrade orchestration
- `CRY-REQ-CLOUD-004` API gateway & rate limiting

**ADR cross-references:** ADR-025 (control-plane topology), ADR-026 (mTLS enrollment), ADR-027 (host-agent privilege model).

**Security/Verification boundary:** All node traffic mTLS; host-agent runs least-privilege with seccomp profile. Verification: `cargo test -p crayon-cloud`, enrollment PKI integration tests, e2e rollout canary.

---

## U09-NETWORK — ISP & VPN

**Requirement namespaces:** `ISP`, `VPN`
**Code ownership:** `crates/crayon-network`

```mermaid
flowchart LR
  subgraph U09["U09-NETWORK Context"]
    ISP["ISP telemetry<br/>(probe, QoS)"]
    VPN["VPN mesh<br/>(WireGuard orchestration)"]
  end
  VPN --> HOST["U08 apps/host-agent"]
  ISP --> OBS["U12 crayon-observability"]
  VPN --> PEERS["Peer nodes"]
```

**Bounded context & write-ownership:** U09 owns connectivity probing and the VPN mesh. Sole writer of `crates/crayon-network`; exposes health/peer events to U08 and U12.

**Capability tree:**
- `CRY-REQ-ISP-001` Throughput/latency probing
- `CRY-REQ-ISP-002` QoS classification & alerts
- `CRY-REQ-VPN-001` WireGuard mesh provisioning
- `CRY-REQ-VPN-002` Key rotation & peer lifecycle
- `CRY-REQ-VPN-003` Split-tunnel policy engine

**ADR cross-references:** ADR-028 (WireGuard choice), ADR-029 (key rotation scheme).

**Security/Verification boundary:** Private keys generated on-node, never transmitted; probe data anonymized. Verification: `cargo test -p crayon-network`, mesh formation integration tests, key-rotation soak test.

---

## U10-BUSINESS — Business Operations

**Requirement namespaces:** `BIZ`
**Code ownership:** `crates/crayon-business`

```mermaid
flowchart LR
  subgraph U10["U10-BUSINESS Context"]
    CRM["CRM/accounts"]
    BILL["Billing & invoicing"]
  end
  BILL --> ORM["U01 crayon-orm"]
  WORK["U06 crayon-work"] --> CRM
  BILL --> PSP["Payment provider"]
  OBS["U12 crayon-observability"] --> BILL
```

**Bounded context & write-ownership:** U10 owns commercial domain entities (accounts, invoices). Writes only to `crates/crayon-business`; financial mutations go through U01 audit ledger.

**Capability tree:**
- `CRY-REQ-BIZ-001` Account/CRM entity model
- `CRY-REQ-BIZ-002` Billing cycles & invoicing
- `CRY-REQ-BIZ-003` Payment provider integration
- `CRY-REQ-BIZ-004` Contract & entitlement tracking

**ADR cross-references:** ADR-030 (billing domain model), ADR-031 (PSP adapter).

**Security/Verification boundary:** Financial operations double-entry audited; PSP tokens vault-held (U02 vault). Verification: `cargo test -p crayon-business`, invoice rounding property tests, PSP sandbox e2e.

---

## U11-GROWTH — Media & Outreach

**Requirement namespaces:** `MEDIA`, `OUTREACH`
**Code ownership:** `crates/crayon-business` (growth modules within U10 crate, isolated modules)

```mermaid
flowchart LR
  subgraph U11["U11-GROWTH Context"]
    MEDIA["Media generation<br/>(content pipelines)"]
    OUTR["Outreach campaigns<br/>(sequences, analytics)"]
  end
  MEDIA --> AI["U02 crayon-ai"]
  OUTR --> BIZ["U10 crayon-business"]
  OUTR --> FLOW["U05 crayon-workflow"]
```

**Bounded context & write-ownership:** U11 modules live inside `crates/crayon-business` under `growth/` modules with module-level ownership; they may not touch billing/CRM internals, only their public ports.

**Capability tree:**
- `CRY-REQ-MEDIA-001` AI content generation pipeline
- `CRY-REQ-MEDIA-002` Asset library & licensing metadata
- `CRY-REQ-OUTREACH-001` Campaign sequencing
- `CRY-REQ-OUTREACH-002` Delivery/open analytics
- `CRY-REQ-OUTREACH-003` Consent & suppression lists

**ADR cross-references:** ADR-032 (growth module split), ADR-033 (consent model).

**Security/Verification boundary:** Suppression lists enforced at send time; generated media watermarked and license-checked. Verification: `cargo test -p crayon-business growth::`, campaign simulation tests, consent enforcement tests.

---

## U12-OBSERVABILITY — Telemetry & Ops Insight

**Requirement namespaces:** `OBS`
**Code ownership:** `crates/crayon-observability`

```mermaid
flowchart LR
  subgraph U12["U12-OBSERVABILITY Context"]
    COLLECT["Collectors<br/>(metrics, logs, traces)"]
    ALERT["Alerting & SLO engine"]
    DASH["Dashboards API"]
  end
  ALL["All universes U01–U11"] --> COLLECT
  COLLECT --> ALERT
  ALERT --> DASH
  ALERT --> ONCALL["On-call channels"]
```

**Bounded context & write-ownership:** U12 owns telemetry ingestion, storage, alerting, and dashboard APIs. It is strictly read-only with respect to other universes' domains and is the sole writer of `crates/crayon-observability` and its TSDB.

**Capability tree:**
- `CRY-REQ-OBS-001` OpenTelemetry ingestion pipeline
- `CRY-REQ-OBS-002` Metrics/log/trace storage & retention
- `CRY-REQ-OBS-003` Alerting rules & SLO engine
- `CRY-REQ-OBS-004` Dashboard & query API
- `CRY-REQ-OBS-005` Cost/cardinality guardrails

**ADR cross-references:** ADR-034 (OTel-first pipeline), ADR-035 (SLO/alerting design).

**Security/Verification boundary:** Telemetry scrubbed of secrets/PII at ingestion; alert channels authenticated. Verification: `cargo test -p crayon-observability`, ingestion fuzz tests, SLO burn-rate simulation suite.

---

## Cross-Universe Invariants

- Every capability MUST map to at least one `CRY-REQ-*` ID and one ADR (ADR-001..ADR-035).
- Write-ownership is exclusive per crate/app; cross-universe writes only via events or public ports (enforced by architecture lint).
- All universes emit telemetry to U12 and audit mutations through U01; none may bypass these boundaries.
