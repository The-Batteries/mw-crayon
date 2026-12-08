//! CRAYON HTTP & SSE Command Center Server (`apps/server`, M04/M05/M21/T47).

mod middleware;
mod routes;
mod state;

use crate::routes::build_router;
use crate::state::AppState;
use std::net::SocketAddr;
use tokio::net::TcpListener;
use tracing_subscriber::EnvFilter;

async fn shutdown_signal() {
    let _ = tokio::signal::ctrl_c().await;
    tracing::info!("shutdown signal received, draining server");
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .init();

    let listen_raw =
        std::env::var("CRAYON_LISTEN_ADDR").unwrap_or_else(|_| "0.0.0.0:4040".to_string());
    let addr: SocketAddr = listen_raw.parse()?;
    let state = AppState::from_env()?;
    state.load_snapshot()?;
    let app = build_router(state.clone());
    let listener = TcpListener::bind(addr).await?;
    tracing::info!(%addr, "crayon-server listening");
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await?;
    state.persist_snapshot()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::middleware::{Role, sign_bearer_token};
    use crate::state::BEARER_SECRET;
    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use std::time::{SystemTime, UNIX_EPOCH};
    use tower::ServiceExt;

    fn test_app() -> axum::Router {
        build_router(AppState::default())
    }

    fn signed_auth(role: Role) -> String {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        format!("Bearer {}", sign_bearer_token(role, now + 3600, BEARER_SECRET))
    }

    #[tokio::test]
    async fn test_healthz() {
        let app = test_app();
        let resp = app
            .clone()
            .oneshot(Request::builder().uri("/healthz").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::OK);

        let body = axum::body::to_bytes(resp.into_body(), usize::MAX).await.unwrap();
        let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(json["status"], "ok");
        assert_eq!(json["universe_count"], 12);
    }

    #[tokio::test]
    async fn test_readyz() {
        let app = test_app();
        let resp = app
            .clone()
            .oneshot(Request::builder().uri("/readyz").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::OK);

        let body = axum::body::to_bytes(resp.into_body(), usize::MAX).await.unwrap();
        let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(json["status"], "ready");
    }

    #[tokio::test]
    async fn test_universes() {
        let app = test_app();
        let resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/v1/universes")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::OK);

        let body = axum::body::to_bytes(resp.into_body(), usize::MAX).await.unwrap();
        let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(json.as_array().unwrap().len(), 12);
        // Verify all 12 universes present
        let ids: Vec<&str> = json.as_array().unwrap().iter()
            .map(|u| u["id"].as_str().unwrap())
            .collect();
        assert_eq!(ids, vec![
            "U01-CORE", "U02-AI", "U03-AGENT", "U04-DEVELOPER",
            "U05-AUTOMATION", "U06-WORK", "U07-KNOWLEDGE", "U08-CLOUD",
            "U09-NETWORK", "U10-BUSINESS", "U11-GROWTH", "U12-OBSERVABILITY"
        ]);
    }

    #[tokio::test]
    async fn test_ai_normalize() {
        let app = test_app();
        let req = Request::builder()
            .method("POST")
            .uri("/api/v1/ai/normalize")
            .header("content-type", "application/json")
            .header("x-crayon-role", "Admin")
            .header("authorization", signed_auth(Role::Admin))
            .body(Body::from(
                serde_json::json!({
                    "model": "gpt-4.1",
                    "messages": [{"role": "user", "content": "witness"}]
                })
                .to_string(),
            ))
            .unwrap();
        let resp = app.clone().oneshot(req).await.unwrap();
        assert_eq!(resp.status(), StatusCode::OK);

        let body = axum::body::to_bytes(resp.into_body(), usize::MAX).await.unwrap();
        let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(json["ok"], true);
        assert!(json["canonical_version"].is_string());
        assert_eq!(json["model"], "gpt-4.1");
        assert_eq!(json["message_count"], 1);
    }

    #[tokio::test]
    async fn test_rbac_rejection_on_protected_post_without_role() {
        let app = test_app();

        // No role header - should be rejected
        let req = Request::builder()
            .method("POST")
            .uri("/api/v1/ai/normalize")
            .header("content-type", "application/json")
            .body(Body::from(
                serde_json::json!({
                    "model": "gpt-4.1",
                    "messages": [{"role": "user", "content": "test"}]
                })
                .to_string(),
            ))
            .unwrap();
        let resp = app.clone().oneshot(req).await.unwrap();
        assert_eq!(resp.status(), StatusCode::FORBIDDEN);

        // Reader role - should be rejected (no mutate permission)
        let req = Request::builder()
            .method("POST")
            .uri("/api/v1/ai/normalize")
            .header("content-type", "application/json")
            .header("x-crayon-role", "Reader")
            .header("authorization", signed_auth(Role::Reader))
            .body(Body::from(
                serde_json::json!({
                    "model": "gpt-4.1",
                    "messages": [{"role": "user", "content": "test"}]
                })
                .to_string(),
            ))
            .unwrap();
        let resp = app.clone().oneshot(req).await.unwrap();
        assert_eq!(resp.status(), StatusCode::FORBIDDEN);

        // Admin role but no bearer - should be rejected
        let req = Request::builder()
            .method("POST")
            .uri("/api/v1/ai/normalize")
            .header("content-type", "application/json")
            .header("x-crayon-role", "Admin")
            .body(Body::from(
                serde_json::json!({
                    "model": "gpt-4.1",
                    "messages": [{"role": "user", "content": "test"}]
                })
                .to_string(),
            ))
            .unwrap();
        let resp = app.clone().oneshot(req).await.unwrap();
        assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn test_security_headers_presence() {
        let app = test_app();
        let resp = app
            .clone()
            .oneshot(Request::builder().uri("/healthz").body(Body::empty()).unwrap())
            .await
            .unwrap();

        let headers = resp.headers();
        assert_eq!(headers.get("x-content-type-options").unwrap(), "nosniff");
        assert_eq!(headers.get("x-frame-options").unwrap(), "DENY");
        assert_eq!(headers.get("cache-control").unwrap(), "no-store");
        assert!(headers.get("x-request-id").is_some());
    }

    #[tokio::test]
    async fn test_audit_chain_integrity() {
        let app = test_app();

        // First, make a request that generates an audit entry
        let req = Request::builder()
            .method("POST")
            .uri("/api/v1/ai/normalize")
            .header("content-type", "application/json")
            .header("x-crayon-role", "Admin")
            .header("authorization", signed_auth(Role::Admin))
            .body(Body::from(
                serde_json::json!({
                    "model": "gpt-4.1",
                    "messages": [{"role": "user", "content": "test"}]
                })
                .to_string(),
            ))
            .unwrap();
        let _ = app.clone().oneshot(req).await.unwrap();

        // Now read the audit log
        let req = Request::builder()
            .uri("/api/v1/audit")
            .header("x-crayon-role", "Admin")
            .header("authorization", signed_auth(Role::Admin))
            .body(Body::empty())
            .unwrap();
        let resp = app.clone().oneshot(req).await.unwrap();
        assert_eq!(resp.status(), StatusCode::OK);

        let body = axum::body::to_bytes(resp.into_body(), usize::MAX).await.unwrap();
        let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
        let entries = json.as_array().unwrap();

        // Should have at least one entry
        assert!(!entries.is_empty());

        // Verify chain integrity: each entry's hash should link to previous
        for (i, entry) in entries.iter().enumerate() {
            assert!(entry["hash"].is_string());
            assert!(entry["prev_hash"].is_string());
            if i > 0 {
                assert_eq!(entry["prev_hash"], entries[i - 1]["hash"]);
            }
        }

        // Also verify readyz still reports ready
        let resp = app
            .clone()
            .oneshot(Request::builder().uri("/readyz").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn test_knowledge_search_route() {
        let app = test_app();
        let req = Request::builder()
            .method("POST")
            .uri("/api/v1/knowledge/search")
            .header("content-type", "application/json")
            .header("x-crayon-role", "Admin")
            .header("authorization", signed_auth(Role::Admin))
            .body(Body::from(
                serde_json::json!({
                    "query": "test",
                    "limit": 10
                })
                .to_string(),
            ))
            .unwrap();
        let resp = app.clone().oneshot(req).await.unwrap();
        assert_eq!(resp.status(), StatusCode::OK);

        let body = axum::body::to_bytes(resp.into_body(), usize::MAX).await.unwrap();
        let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
        assert!(json.is_array());
    }

    #[tokio::test]
    async fn test_cloud_status_route() {
        let app = test_app();
        let req = Request::builder()
            .uri("/api/v1/cloud/status")
            .header("x-crayon-role", "Reader")
            .body(Body::empty())
            .unwrap();
        let resp = app.clone().oneshot(req).await.unwrap();
        assert_eq!(resp.status(), StatusCode::OK);

        let body = axum::body::to_bytes(resp.into_body(), usize::MAX).await.unwrap();
        let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
        assert!(json["hosts_enrolled"].is_number());
        assert!(json["deployments_total"].is_number());
        assert!(json["active_services"].is_number());
        assert!(json["backups_total"].is_number());
        assert!(json["routes_registered"].is_number());
    }

    #[tokio::test]
    async fn test_business_ledger_route() {
        let app = test_app();
        let req = Request::builder()
            .uri("/api/v1/business/ledger")
            .header("x-crayon-role", "Reader")
            .body(Body::empty())
            .unwrap();
        let resp = app.clone().oneshot(req).await.unwrap();
        assert_eq!(resp.status(), StatusCode::OK);

        let body = axum::body::to_bytes(resp.into_body(), usize::MAX).await.unwrap();
        let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
        assert!(json.is_array());
    }

    #[tokio::test]
    async fn test_tampered_expired_and_wrong_role_bearer_tokens_rejected() {
        let app = test_app();

        // 1. Tampered signature -> 401
        let mut tampered = sign_bearer_token(Role::Admin, u64::MAX / 2, BEARER_SECRET);
        tampered.pop();
        tampered.push(if tampered.ends_with('0') { '1' } else { '0' });
        let req = Request::builder()
            .method("POST")
            .uri("/api/v1/knowledge/search")
            .header("content-type", "application/json")
            .header("x-crayon-role", "Admin")
            .header("authorization", format!("Bearer {tampered}"))
            .body(Body::from(r#"{"query":"test","limit":5}"#))
            .unwrap();
        assert_eq!(app.clone().oneshot(req).await.unwrap().status(), StatusCode::UNAUTHORIZED);

        // 2. Expired token -> 401
        let expired = sign_bearer_token(Role::Admin, 1, BEARER_SECRET);
        let req = Request::builder()
            .method("POST")
            .uri("/api/v1/knowledge/search")
            .header("content-type", "application/json")
            .header("x-crayon-role", "Admin")
            .header("authorization", format!("Bearer {expired}"))
            .body(Body::from(r#"{"query":"test","limit":5}"#))
            .unwrap();
        assert_eq!(app.clone().oneshot(req).await.unwrap().status(), StatusCode::UNAUTHORIZED);

        // 3. Role mismatch in token (Operator token claiming Admin header) -> rejected
        let op_auth = signed_auth(Role::Operator);
        let req = Request::builder()
            .method("POST")
            .uri("/api/v1/knowledge/search")
            .header("content-type", "application/json")
            .header("x-crayon-role", "Admin")
            .header("authorization", op_auth)
            .body(Body::from(r#"{"query":"test","limit":5}"#))
            .unwrap();
        let status = app.oneshot(req).await.unwrap().status();
        assert!(status == StatusCode::UNAUTHORIZED || status == StatusCode::FORBIDDEN);
    }

    #[tokio::test]
    async fn test_outreach_check_route() {
        let app = test_app();
        let req = Request::builder()
            .method("POST")
            .uri("/api/v1/business/outreach/check")
            .header("content-type", "application/json")
            .header("x-crayon-role", "Admin")
            .header("authorization", signed_auth(Role::Admin))
            .body(Body::from(
                serde_json::json!({
                    "recipient": "alice@example.com"
                })
                .to_string(),
            ))
            .unwrap();
        let resp = app.oneshot(req).await.unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
        let body = axum::body::to_bytes(resp.into_body(), usize::MAX).await.unwrap();
        let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(json["recipient"], "alice@example.com");
        assert!(json["can_send"].is_boolean());
    }

    #[tokio::test]
    async fn test_universe_detail_route() {
        let app = test_app();

        for slug in ["command-center", "ai-gateway", "observability", "U02-AI"] {
            let req = Request::builder()
                .uri(format!("/api/v1/universes/{slug}"))
                .body(Body::empty())
                .unwrap();
            let resp = app.clone().oneshot(req).await.unwrap();
            assert_eq!(resp.status(), StatusCode::OK);
            let body = axum::body::to_bytes(resp.into_body(), usize::MAX).await.unwrap();
            let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
            assert_eq!(json["status"], "online");
            assert!(json["metrics"]["audit_chain_ok"].as_bool().unwrap());
        }

        let req = Request::builder()
            .uri("/api/v1/universes/nonexistent")
            .body(Body::empty())
            .unwrap();
        let resp = app.oneshot(req).await.unwrap();
        assert_eq!(resp.status(), StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn test_reach_routes_and_inbox_attribution() {
        let state = AppState::default();
        let app = build_router(state.clone());

        let doc_resp = app
            .clone()
            .oneshot(Request::builder().uri("/api/v1/reach/doctor").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(doc_resp.status(), StatusCode::OK);
        let doc_body = axum::body::to_bytes(doc_resp.into_body(), usize::MAX).await.unwrap();
        let doc_json: serde_json::Value = serde_json::from_slice(&doc_body).unwrap();
        assert_eq!(doc_json["ok"], true);
        assert_eq!(doc_json["items"].as_array().unwrap().len(), 10);

        let ch_resp = app
            .clone()
            .oneshot(Request::builder().uri("/api/v1/reach/channels").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(ch_resp.status(), StatusCode::OK);

        let req = Request::builder()
            .method("POST")
            .uri("/api/v1/reach/inbox/ingest")
            .header("content-type", "application/json")
            .header("x-crayon-role", "Admin")
            .header("authorization", signed_auth(Role::Admin))
            .body(Body::from(
                serde_json::json!({
                    "item_id": "reach-001",
                    "channel": "github",
                    "sender": "contributor@example.com",
                    "subject": "Re: Outreach Campaign",
                    "body": "Count me in",
                    "campaign_id": "camp_reach_1"
                })
                .to_string(),
            ))
            .unwrap();
        let resp = app.oneshot(req).await.unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
        assert_eq!(state.outreach.lock().unwrap().replies_for("camp_reach_1"), 1);
    }

    #[tokio::test]
    async fn test_non_ascii_request_id_does_not_panic() {
        let app = test_app();
        let bad_val = axum::http::HeaderValue::from_bytes(b"bad-\xff-id").unwrap();
        let mut req = Request::builder().uri("/healthz").body(Body::empty()).unwrap();
        req.headers_mut().insert("x-request-id", bad_val);
        let resp = app.oneshot(req).await.unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
    }

    #[test]
    fn test_production_env_requires_strong_bearer_secret() {
        let prev_env = std::env::var("CRAYON_ENV").ok();
        let prev_sec = std::env::var("CRAYON_BEARER_SECRET").ok();
        unsafe {
            std::env::set_var("CRAYON_ENV", "production");
            std::env::remove_var("CRAYON_BEARER_SECRET");
        }
        assert!(AppState::from_env().is_err());

        unsafe {
            std::env::set_var("CRAYON_BEARER_SECRET", "short");
        }
        assert!(AppState::from_env().is_err());

        unsafe {
            std::env::set_var("CRAYON_BEARER_SECRET", "0123456789abcdef0123456789abcdef");
        }
        assert!(AppState::from_env().is_ok());

        unsafe {
            match prev_env {
                Some(v) => std::env::set_var("CRAYON_ENV", v),
                None => std::env::remove_var("CRAYON_ENV"),
            }
            match prev_sec {
                Some(v) => std::env::set_var("CRAYON_BEARER_SECRET", v),
                None => std::env::remove_var("CRAYON_BEARER_SECRET"),
            }
        }
    }

    #[test]
    fn test_snapshot_persistence_roundtrip() {
        let dir = std::env::temp_dir().join(format!(
            "crayon_srv_snap_{}",
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        {
            let st = AppState::with_persistence(dir.clone()).unwrap();
            st.audit_log("tester", "persist.test", "U01-CORE", "roundtrip=1");
            let item: crayon_business::ReachInboxItem = serde_json::from_value(serde_json::json!({
                "item_id": "item_1",
                "channel": "web",
                "sender": "tester@example.com",
                "subject": "hello",
                "body": "world",
                "campaign_id": null,
                "received_at": "2026-01-01T00:00:00Z"
            }))
            .unwrap();
            let mut gate = st.outreach.lock().unwrap();
            st.reach_inbox
                .lock()
                .unwrap()
                .ingest(&st.reach_registry, &mut gate, item)
                .unwrap();
            drop(gate);
            st.persist_snapshot().unwrap();
        }
        {
            let reloaded = AppState::with_persistence(dir.clone()).unwrap();
            reloaded.load_snapshot().unwrap();
            assert!(reloaded.verify_audit_chain());
            assert_eq!(reloaded.audit.lock().unwrap().entries().len(), 1);
            assert_eq!(reloaded.reach_inbox.lock().unwrap().items().len(), 1);
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}