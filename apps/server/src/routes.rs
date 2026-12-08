//! HTTP routes for crayon-server (T47/T57).
//! - GET /healthz
//! - GET /readyz
//! - GET /api/v1/universes (all 12 universes!)
//! - POST /api/v1/ai/normalize (using normalize_openai_inbound + secret redaction on audit log)
//! - POST /api/v1/knowledge/search (search documents)
//! - GET /api/v1/cloud/status
//! - GET /api/v1/business/ledger
//! - GET /api/v1/audit
//! - POST /api/v1/business/outreach/check (outreach compliance check, RBAC+bearer protected)

use axum::{
    Json, Router,
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
    routing::{get, post},
};
use crayon_ai::normalize_openai_inbound;
use crayon_business::{LedgerEntry, ReachEnvelope, ReachInboxItem};
use crayon_knowledge::SearchHit;
use crayon_observability::AuditChainEntry;
use serde::{Deserialize, Serialize};

use crate::middleware::{rbac_mutating_middleware, rbac_readonly_middleware};
use crate::state::AppState;

#[derive(Debug, Serialize, Deserialize)]
pub struct HealthStatus {
    pub status: &'static str,
    pub service: &'static str,
    pub universe_count: usize,
}

#[derive(Debug, Serialize)]
pub struct UniverseSummary {
    pub id: &'static str,
    pub slug: &'static str,
    pub name: &'static str,
    pub crate_name: &'static str,
}

#[derive(Debug, Serialize)]
pub struct UniverseDetailMetrics {
    pub audit_entries: usize,
    pub audit_chain_ok: bool,
    pub billing_entries: usize,
    pub active_services: usize,
}

#[derive(Debug, Serialize)]
pub struct UniverseDetailResponse {
    pub id: &'static str,
    pub slug: &'static str,
    pub name: &'static str,
    pub crate_name: &'static str,
    pub status: &'static str,
    pub metrics: UniverseDetailMetrics,
}

const UNIVERSE_CATALOG: &[(&str, &str, &str, &str)] = &[
    ("U01-CORE", "command-center", "Core Kernel & ORM", "crayon-core"),
    ("U02-AI", "ai-gateway", "AI Gateway & Router", "crayon-ai"),
    ("U03-AGENT", "agent-harness", "Agent Harness & Org", "crayon-agent"),
    ("U04-DEVELOPER", "code-studio", "Code Studio / IDE", "crayon-desktop"),
    ("U05-AUTOMATION", "workflow-studio", "Workflow Studio", "crayon-workflow"),
    ("U06-WORK", "work-projects", "Work & Projects", "crayon-work"),
    ("U07-KNOWLEDGE", "knowledge-vault", "Knowledge Vault", "crayon-knowledge"),
    ("U08-CLOUD", "cloud-radius", "Cloud, RADIUS & WireGuard", "crayon-cloud"),
    ("U09-NETWORK", "business-media", "Business, Media & Network", "crayon-network"),
    ("U10-BUSINESS", "license-gate", "Billing & License Gate", "crayon-business"),
    ("U11-GROWTH", "outreach-kill-switch", "Outreach Kill Switch", "crayon-business"),
    ("U12-OBSERVABILITY", "observability", "Observability & Add-ons", "crayon-observability"),
];

async fn healthz() -> Json<HealthStatus> {
    Json(HealthStatus {
        status: "ok",
        service: "crayon-server",
        universe_count: 12,
    })
}

async fn readyz(State(state): State<AppState>) -> (StatusCode, Json<HealthStatus>) {
    let ok = state.verify_audit_chain();
    let code = if ok {
        StatusCode::OK
    } else {
        StatusCode::SERVICE_UNAVAILABLE
    };
    (
        code,
        Json(HealthStatus {
            status: if ok { "ready" } else { "degraded" },
            service: "crayon-server",
            universe_count: 12,
        }),
    )
}

async fn list_universes() -> Json<Vec<UniverseSummary>> {
    Json(
        UNIVERSE_CATALOG
            .iter()
            .map(|&(id, slug, name, crate_name)| UniverseSummary { id, slug, name, crate_name })
            .collect(),
    )
}

async fn universe_detail(
    State(state): State<AppState>,
    Path(id_or_slug): Path<String>,
) -> (StatusCode, Json<serde_json::Value>) {
    let found = UNIVERSE_CATALOG
        .iter()
        .find(|&&(id, slug, _, _)| slug.eq_ignore_ascii_case(&id_or_slug) || id.eq_ignore_ascii_case(&id_or_slug));
    let Some(&(id, slug, name, crate_name)) = found else {
        return (
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({ "error": "universe not found", "id": id_or_slug })),
        );
    };
    let (audit_entries, audit_chain_ok) = state
        .audit
        .lock()
        .map(|a| (a.entries().len(), a.verify_chain().is_ok()))
        .unwrap_or((0, false));
    let billing_entries = state.billing.lock().map(|b| b.entries().len()).unwrap_or(0);
    let active_services = state
        .cloud
        .lock()
        .map(|c| usize::from(c.active_digest("crayon-server").is_some()))
        .unwrap_or(0);
    (
        StatusCode::OK,
        Json(serde_json::json!(UniverseDetailResponse {
            id,
            slug,
            name,
            crate_name,
            status: "online",
            metrics: UniverseDetailMetrics {
                audit_entries,
                audit_chain_ok,
                billing_entries,
                active_services,
            },
        })),
    )
}

#[derive(Debug, Serialize)]
pub struct AiNormalizeResponse {
    pub ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub canonical_version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_count: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

async fn ai_normalize(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<serde_json::Value>,
) -> (StatusCode, Json<AiNormalizeResponse>) {
    let actor = headers
        .get("x-request-id")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("unknown");

    match normalize_openai_inbound(&payload) {
        Ok(canonical) => {
            state.audit_log(actor, "ai.normalize", "U02-AI", &format!("model={}", canonical.model));
            (
                StatusCode::OK,
                Json(AiNormalizeResponse {
                    ok: true,
                    canonical_version: Some(canonical.canonical_version.to_string()),
                    model: Some(canonical.model),
                    message_count: Some(canonical.messages.len()),
                    error: None,
                }),
            )
        }
        Err(err) => (
            StatusCode::BAD_REQUEST,
            Json(AiNormalizeResponse {
                ok: false,
                canonical_version: None,
                model: None,
                message_count: None,
                error: Some(err.to_string()),
            }),
        ),
    }
}

#[derive(Debug, Deserialize)]
pub struct KnowledgeSearchRequest {
    pub query: String,
    #[serde(default = "default_limit")]
    pub limit: usize,
}

fn default_limit() -> usize {
    20
}

async fn knowledge_search(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<KnowledgeSearchRequest>,
) -> Result<(StatusCode, Json<Vec<SearchHit>>), StatusCode> {
    let actor = headers
        .get("x-request-id")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("unknown");

    let hits = {
        let vault = state.lock_err(&state.knowledge)?;
        vault.search(&req.query, req.limit)
    };

    state.audit_log(actor, "knowledge.search", "U07-KNOWLEDGE", &format!("query={}, hits={}", req.query, hits.len()));
    Ok((StatusCode::OK, Json(hits)))
}

#[derive(Debug, Serialize)]
pub struct CloudStatusResponse {
    pub hosts_enrolled: usize,
    pub deployments_total: usize,
    pub active_services: usize,
    pub backups_total: usize,
    pub routes_registered: usize,
}

async fn cloud_status(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<(StatusCode, Json<CloudStatusResponse>), StatusCode> {
    let actor = headers
        .get("x-request-id")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("unknown");

    let (hosts, deployments, active, backups, routes) = {
        let cloud = state.lock_err(&state.cloud)?;
        let active_default = usize::from(cloud.active_digest("crayon-server").is_some());
        let has_default_route = usize::from(cloud.lookup_route("localhost").is_some());
        (0usize, active_default, active_default, 0usize, has_default_route)
    };

    state.audit_log(actor, "cloud.status", "U08-CLOUD", &format!("hosts={}, deployments={}", hosts, deployments));
    Ok((
        StatusCode::OK,
        Json(CloudStatusResponse {
            hosts_enrolled: hosts,
            deployments_total: deployments,
            active_services: active,
            backups_total: backups,
            routes_registered: routes,
        }),
    ))
}

#[derive(Debug, Serialize)]
pub struct LedgerEntryResponse {
    pub entry_id: String,
    pub account_id: String,
    pub currency: String,
    pub amount: String,
    pub direction: String,
    pub reference: String,
    pub created_at: String,
}

impl From<LedgerEntry> for LedgerEntryResponse {
    fn from(e: LedgerEntry) -> Self {
        Self {
            entry_id: e.entry_id.to_string(),
            account_id: e.account_id,
            currency: e.currency,
            amount: e.amount.to_string(),
            direction: format!("{:?}", e.direction),
            reference: e.reference,
            created_at: e.created_at.to_rfc3339(),
        }
    }
}

async fn business_ledger(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<(StatusCode, Json<Vec<LedgerEntryResponse>>), StatusCode> {
    let actor = headers
        .get("x-request-id")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("unknown");

    let entries: Vec<LedgerEntryResponse> = {
        let ledger = state.lock_err(&state.billing)?;
        ledger.entries().iter().cloned().map(LedgerEntryResponse::from).collect()
    };

    state.audit_log(actor, "business.ledger", "U10-BUSINESS", &format!("entries={}", entries.len()));
    Ok((StatusCode::OK, Json(entries)))
}

#[derive(Debug, Deserialize)]
pub struct OutreachCheckRequest {
    pub recipient: String,
}

#[derive(Debug, Serialize)]
pub struct OutreachCheckResponse {
    pub recipient: String,
    pub can_send: bool,
    pub reason: Option<String>,
}

async fn outreach_check(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<OutreachCheckRequest>,
) -> Result<(StatusCode, Json<OutreachCheckResponse>), StatusCode> {
    let actor = headers
        .get("x-request-id")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("unknown");

    let norm = req.recipient.trim().to_ascii_lowercase();
    let result = {
        let gate = state.lock_err(&state.outreach)?;
        gate.can_send(&req.recipient)
    };

    let (can_send, reason) = match result {
        Ok(()) => (true, None),
        Err(err) => (false, Some(err.to_string())),
    };

    state.audit_log(
        actor,
        "business.outreach.check",
        "U10-BUSINESS",
        &format!("recipient={}, can_send={}", norm, can_send),
    );
    let _ = state.persist_snapshot();

    Ok((
        StatusCode::OK,
        Json(OutreachCheckResponse {
            recipient: norm,
            can_send,
            reason,
        }),
    ))
}

#[derive(Debug, Serialize)]
pub struct AuditEntryResponse {
    pub index: usize,
    pub prev_hash: String,
    pub hash: String,
    pub timestamp: String,
    pub actor: String,
    pub action: String,
    pub universe: String,
    pub detail: String,
}

impl From<&AuditChainEntry> for AuditEntryResponse {
    fn from(e: &AuditChainEntry) -> Self {
        Self {
            index: e.seq as usize,
            prev_hash: e.prev_hash_hex.clone(),
            hash: e.entry_hash_hex.clone(),
            timestamp: e.timestamp.to_rfc3339(),
            actor: e.actor_id.clone(),
            action: e.action.clone(),
            universe: e.universe.clone(),
            detail: e.detail_redacted.clone(),
        }
    }
}

async fn audit_log(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<(StatusCode, Json<Vec<AuditEntryResponse>>), StatusCode> {
    let actor = headers
        .get("x-request-id")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("unknown");

    let (entries, chain_ok): (Vec<AuditEntryResponse>, bool) = {
        let audit = state.lock_err(&state.audit)?;
        let chain_ok = audit.verify_chain().is_ok();
        (audit.entries().iter().map(AuditEntryResponse::from).collect(), chain_ok)
    };

    state.audit_log(actor, "audit.read", "U12-OBSERVABILITY", &format!("entries={}, chain_ok={}", entries.len(), chain_ok));
    Ok((StatusCode::OK, Json(entries)))
}

/// Build the main router with all routes and middleware.
#[derive(Debug, Deserialize)]
pub struct ReachInboxIngestRequest {
    pub item_id: String,
    pub channel: String,
    pub sender: String,
    pub subject: String,
    pub body: String,
    #[serde(default)]
    pub campaign_id: Option<String>,
}

async fn reach_doctor(State(state): State<AppState>) -> Json<serde_json::Value> {
    Json(serde_json::json!(state.reach_registry.doctor_envelope()))
}

async fn reach_channels(State(state): State<AppState>) -> Json<serde_json::Value> {
    Json(serde_json::json!(state.reach_registry.channels_envelope()))
}

fn utc_rfc3339_now() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let days = (secs / 86_400) as i64 + 719_468;
    let era = if days >= 0 { days } else { days - 146_096 } / 146_097;
    let doe = days - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let yr = y + i64::from(m <= 2);
    let rem = secs % 86_400;
    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z",
        yr,
        m,
        d,
        rem / 3600,
        (rem % 3600) / 60,
        rem % 60
    )
}

async fn reach_inbox_ingest(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<ReachInboxIngestRequest>,
) -> Result<(StatusCode, Json<serde_json::Value>), StatusCode> {
    let actor = headers
        .get("x-request-id")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("unknown");

    let item: ReachInboxItem = match serde_json::from_value(serde_json::json!({
        "item_id": req.item_id,
        "channel": req.channel,
        "sender": req.sender,
        "subject": req.subject,
        "body": req.body,
        "campaign_id": req.campaign_id,
        "received_at": utc_rfc3339_now(),
    })) {
        Ok(it) => it,
        Err(err) => {
            let err_env: ReachEnvelope<ReachInboxItem> =
                ReachEnvelope::err(req.channel, "inbox.ingest", "bridge", err.to_string());
            return Ok((StatusCode::BAD_REQUEST, Json(serde_json::json!(err_env))));
        }
    };

    let result = {
        let mut inbox = state.lock_err(&state.reach_inbox)?;
        let mut outreach = state.lock_err(&state.outreach)?;
        inbox.ingest(&state.reach_registry, &mut outreach, item)
    };

    match result {
        Ok(env) => {
            state.audit_log(
                actor,
                "reach.inbox.ingest",
                "U11-GROWTH",
                &format!("channel={}, items={}", env.channel, env.items.len()),
            );
            let _ = state.persist_snapshot();
            Ok((StatusCode::OK, Json(serde_json::json!(env))))
        }
        Err(err) => {
            let status = match &err {
                crayon_core::CrayonError::NotFound { .. } => StatusCode::NOT_FOUND,
                _ => StatusCode::BAD_REQUEST,
            };
            let err_env: ReachEnvelope<ReachInboxItem> =
                ReachEnvelope::err(req.channel, "inbox.ingest", "bridge", err.to_string());
            Ok((status, Json(serde_json::json!(err_env))))
        }
    }
}

fn content_type_for_path(path: &str) -> &'static str {
    if path.ends_with(".html") {
        "text/html; charset=utf-8"
    } else if path.ends_with(".js") {
        "application/javascript; charset=utf-8"
    } else if path.ends_with(".css") {
        "text/css; charset=utf-8"
    } else if path.ends_with(".svg") {
        "image/svg+xml"
    } else if path.ends_with(".json") {
        "application/json"
    } else if path.ends_with(".png") {
        "image/png"
    } else {
        "application/octet-stream"
    }
}

async fn serve_index(State(state): State<AppState>) -> (StatusCode, HeaderMap, Vec<u8>) {
    let mut headers = HeaderMap::new();
    let index_path = state.web_dist_dir.join("index.html");
    match std::fs::read(&index_path) {
        Ok(bytes) => {
            if let Ok(hv) = axum::http::HeaderValue::from_str("text/html; charset=utf-8") {
                headers.insert("content-type", hv);
            }
            (StatusCode::OK, headers, bytes)
        }
        Err(_) => (StatusCode::NOT_FOUND, headers, b"index.html not built".to_vec()),
    }
}

async fn serve_asset(
    State(state): State<AppState>,
    Path(file): Path<String>,
) -> (StatusCode, HeaderMap, Vec<u8>) {
    let mut headers = HeaderMap::new();
    if file.contains("..") || file.contains('\\') || file.starts_with('/') {
        return (StatusCode::BAD_REQUEST, headers, b"invalid asset path".to_vec());
    }
    let full = state.web_dist_dir.join("assets").join(&file);
    match std::fs::read(&full) {
        Ok(bytes) => {
            if let Ok(hv) = axum::http::HeaderValue::from_str(content_type_for_path(&file)) {
                headers.insert("content-type", hv);
            }
            (StatusCode::OK, headers, bytes)
        }
        Err(_) => (StatusCode::NOT_FOUND, headers, b"asset not found".to_vec()),
    }
}

pub fn build_router(state: AppState) -> Router {
    // Public routes (no RBAC)
    let public_routes = Router::new()
        .route("/", get(serve_index))
        .route("/assets/{*file}", get(serve_asset))
        .route("/healthz", get(healthz))
        .route("/readyz", get(readyz))
        .route("/api/v1/universes", get(list_universes))
        .route("/api/v1/universes/{id}", get(universe_detail))
        .route("/api/v1/reach/doctor", get(reach_doctor))
        .route("/api/v1/reach/channels", get(reach_channels));

    // Read-only routes (require RBAC read role)
    let readonly_routes = Router::new()
        .route("/api/v1/cloud/status", get(cloud_status))
        .route("/api/v1/business/ledger", get(business_ledger))
        .route("/api/v1/audit", get(audit_log))
        .layer(axum::middleware::from_fn(rbac_readonly_middleware));

    // Mutating routes (require RBAC mutate role + bearer token)
    let mutating_routes = Router::new()
        .route("/api/v1/ai/normalize", post(ai_normalize))
        .route("/api/v1/knowledge/search", post(knowledge_search))
        .route("/api/v1/business/outreach/check", post(outreach_check))
        .route("/api/v1/reach/inbox/ingest", post(reach_inbox_ingest))
        .layer(axum::middleware::from_fn_with_state(state.clone(), rbac_mutating_middleware));

    public_routes
        .merge(readonly_routes)
        .merge(mutating_routes)
        .layer(axum::extract::DefaultBodyLimit::max(2 * 1024 * 1024))
        .layer(axum::middleware::from_fn_with_state(
            state.clone(),
            crate::middleware::request_id_and_security_headers,
        ))
        .with_state(state)
}