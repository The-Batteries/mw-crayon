use std::collections::BTreeSet;

use chrono::{Duration, Utc};
use crayon_core::{
    Actor, ActorType, AgentIdentity, ApiTokenService, AuditEvent, AuditOutcome, AuthzRequest,
    AuthzService, ConfigRegistry, ConfigScope, ConfigValue, ConfigurationEntry, CorrelationContext,
    CrayonError, Currency, DecisionOutcome, Environment, ErrorClass, EventEnvelope, FeatureFlag,
    IssueTokenRequest, Membership, MembershipStatus, Money, Permission, Policy, PolicyCondition,
    PolicyEffect, ResourceScope, RiskLevel, Role, SecretValue, SecretVault, SessionManager, User,
    UserStatus,
};
use rust_decimal::Decimal;

fn dec(s: &str) -> Decimal {
    s.parse().expect("valid decimal literal")
}

fn active_user(id: &str, mfa: bool) -> User {
    let now = Utc::now();
    User {
        id: id.to_string(),
        email: format!("{id}@crayon.local"),
        username: id.to_string(),
        display_name: format!("User {id}"),
        status: UserStatus::Active,
        mfa_enabled: mfa,
        created_at: now,
        updated_at: now,
        offboarded_at: None,
    }
}

fn setup_authz() -> AuthzService {
    let mut authz = AuthzService::new();
    authz.register_role(Role {
        id: "role_ws_operator".to_string(),
        name: "Workspace Operator".to_string(),
        description: "Can read/run workflows in assigned workspace".to_string(),
        organization_id: Some("org_1".to_string()),
        permissions: BTreeSet::from([
            Permission::new("workflow", "read"),
            Permission::new("workflow", "execute"),
            Permission::new("deployment", "execute"),
            Permission::new("role", "assign"),
        ]),
        allowed_actor_types: BTreeSet::new(),
    });
    authz.register_role(Role {
        id: "role_agent_runner".to_string(),
        name: "Agent Runner".to_string(),
        description: "Scoped agent execution role".to_string(),
        organization_id: Some("org_1".to_string()),
        permissions: BTreeSet::from([
            Permission::new("task", "read"),
            Permission::new("task", "update"),
            Permission::new("workflow", "execute"),
            Permission::new("role", "assign"),
        ]),
        allowed_actor_types: BTreeSet::from([ActorType::AiAgent]),
    });
    authz
}

#[test]
fn all_eight_actor_types_roundtrip_snake_case() {
    let expected = [
        (ActorType::HumanUser, "\"human_user\""),
        (ActorType::AiAgent, "\"ai_agent\""),
        (ActorType::ServiceAccount, "\"service_account\""),
        (ActorType::BackgroundWorker, "\"background_worker\""),
        (ActorType::HostAgent, "\"host_agent\""),
        (ActorType::WorkflowRuntime, "\"workflow_runtime\""),
        (ActorType::System, "\"system\""),
        (ActorType::ExternalCallback, "\"external_callback\""),
    ];
    for (variant, json) in expected {
        let serialized = serde_json::to_string(&variant).unwrap();
        assert_eq!(serialized, json);
        let parsed: ActorType = serde_json::from_str(&serialized).unwrap();
        assert_eq!(parsed, variant);
    }
}

#[test]
fn cross_workspace_and_cross_org_access_denied_by_default() {
    let mut authz = setup_authz();
    let user = active_user("usr_alice", true);
    let now = Utc::now();

    authz.register_membership(Membership {
        id: "mem_1".to_string(),
        user_id: user.id.clone(),
        organization_id: "org_1".to_string(),
        workspace_id: Some("ws_alpha".to_string()),
        team_ids: BTreeSet::new(),
        role_ids: BTreeSet::from(["role_ws_operator".to_string()]),
        status: MembershipStatus::Active,
        invited_by: None,
        created_at: now,
        expires_at: None,
    });

    let actor_alpha = Actor::human(
        &user,
        "org_1",
        Some("ws_alpha".to_string()),
        BTreeSet::new(),
        true,
    )
    .unwrap();

    // Positive: own workspace allowed
    let ok_req = AuthzRequest::new(
        actor_alpha.clone(),
        Permission::new("workflow", "execute"),
        ResourceScope::workspace("org_1", "ws_alpha", "workflow"),
        Environment::Development,
    );
    let ok_dec = authz.evaluate(&ok_req);
    assert!(ok_dec.allowed, "own workspace should allow: {ok_dec:?}");

    // Negative: cross-workspace denied
    let cross_ws_req = AuthzRequest::new(
        actor_alpha.clone(),
        Permission::new("workflow", "execute"),
        ResourceScope::workspace("org_1", "ws_beta", "workflow"),
        Environment::Development,
    );
    let cross_ws_dec = authz.evaluate(&cross_ws_req);
    assert!(!cross_ws_dec.allowed);
    assert_eq!(cross_ws_dec.outcome, DecisionOutcome::Deny);
    assert!(cross_ws_dec.reason.contains("cross-workspace"));

    // Negative: org-level actor without ws_beta membership denied
    let actor_no_ws = Actor::human(&user, "org_1", None, BTreeSet::new(), true).unwrap();
    let no_membership_req = AuthzRequest::new(
        actor_no_ws,
        Permission::new("workflow", "execute"),
        ResourceScope::workspace("org_1", "ws_beta", "workflow"),
        Environment::Development,
    );
    assert!(!authz.evaluate(&no_membership_req).allowed);

    // Negative: cross-organization denied
    let cross_org_req = AuthzRequest::new(
        actor_alpha,
        Permission::new("workflow", "execute"),
        ResourceScope::workspace("org_2", "ws_alpha", "workflow"),
        Environment::Development,
    );
    let cross_org_dec = authz.evaluate(&cross_org_req);
    assert!(!cross_org_dec.allowed);
    assert!(cross_org_dec.reason.contains("cross-organization"));
}

#[test]
fn ai_agent_cannot_exceed_assigned_scope_or_self_grant_permissions() {
    let authz = setup_authz();
    let now = Utc::now();

    let agent_identity = AgentIdentity {
        id: "agt_coder".to_string(),
        name: "Coder Agent".to_string(),
        organization_id: "org_1".to_string(),
        workspace_id: "ws_alpha".to_string(),
        role_ids: BTreeSet::from(["role_agent_runner".to_string()]),
        // Even if role_agent_runner has workflow:execute and role:assign,
        // the agent's assigned_scopes ONLY permits task:read & task:update.
        assigned_scopes: BTreeSet::from([
            Permission::new("task", "read"),
            Permission::new("task", "update"),
        ]),
        assigned_task_ids: BTreeSet::from(["tsk_101".to_string()]),
        created_by_user_id: "usr_admin".to_string(),
        is_active: true,
        created_at: now,
    };

    let agent_actor = Actor::from_agent(&agent_identity);

    // Positive: within assigned scope & assigned task
    let mut allowed_req = AuthzRequest::new(
        agent_actor.clone(),
        Permission::new("task", "update"),
        ResourceScope::workspace("org_1", "ws_alpha", "task"),
        Environment::Development,
    );
    allowed_req.task_id = Some("tsk_101".to_string());
    assert!(authz.evaluate(&allowed_req).allowed);

    // Negative: unassigned task blocked
    let mut wrong_task_req = allowed_req.clone();
    wrong_task_req.task_id = Some("tsk_999".to_string());
    let wrong_task_dec = authz.evaluate(&wrong_task_req);
    assert!(!wrong_task_dec.allowed);
    assert!(wrong_task_dec.reason.contains("not assigned to task"));

    // Negative: exceeds assigned scope (workflow:execute is in role, NOT in assigned_scopes)
    let exceed_req = AuthzRequest::new(
        agent_actor.clone(),
        Permission::new("workflow", "execute"),
        ResourceScope::workspace("org_1", "ws_alpha", "workflow"),
        Environment::Development,
    );
    let exceed_dec = authz.evaluate(&exceed_req);
    assert!(!exceed_dec.allowed);
    assert!(exceed_dec.reason.contains("exceeded assigned scope"));

    // Negative: self-grant / authz mutation blocked unconditionally even if assigned_scopes were tampered
    let mut escalated_agent = agent_actor;
    escalated_agent
        .assigned_scopes
        .insert(Permission::new("role", "assign"));
    let self_grant_req = AuthzRequest::new(
        escalated_agent,
        Permission::new("role", "assign"),
        ResourceScope::workspace("org_1", "ws_alpha", "role"),
        Environment::Development,
    );
    let self_grant_dec = authz.evaluate(&self_grant_req);
    assert!(!self_grant_dec.allowed);
    assert!(self_grant_dec.reason.contains("cannot self-grant"));
}

#[test]
fn abac_policy_deny_mfa_and_human_approval_gate() {
    let mut authz = setup_authz();
    let user_no_mfa = active_user("usr_bob", false);
    let user_mfa = active_user("usr_carol", true);

    authz.register_policy(Policy {
        id: "pol_prod_deploy_approval".to_string(),
        name: "Production Deployment Guardrail".to_string(),
        description: "Production deploys require MFA and human approval".to_string(),
        organization_id: Some("org_1".to_string()),
        workspace_id: Some("ws_prod".to_string()),
        effect: PolicyEffect::Allow,
        permissions: BTreeSet::from([Permission::new("deployment", "execute")]),
        resource_types: BTreeSet::from(["deployment".to_string()]),
        condition: PolicyCondition {
            require_mfa: true,
            require_human_approval: true,
            ..Default::default()
        },
        priority: 100,
        enabled: true,
    });

    let actor_no_mfa = Actor::human(
        &user_no_mfa,
        "org_1",
        Some("ws_prod".to_string()),
        BTreeSet::from(["role_ws_operator".to_string()]),
        false,
    )
    .unwrap();
    let req_no_mfa = AuthzRequest::new(
        actor_no_mfa,
        Permission::new("deployment", "execute"),
        ResourceScope::workspace("org_1", "ws_prod", "deployment"),
        Environment::Production,
    );
    let dec_no_mfa = authz.evaluate(&req_no_mfa);
    assert!(!dec_no_mfa.allowed);
    assert!(dec_no_mfa.reason.contains("MFA"));

    let actor_mfa = Actor::human(
        &user_mfa,
        "org_1",
        Some("ws_prod".to_string()),
        BTreeSet::from(["role_ws_operator".to_string()]),
        true,
    )
    .unwrap();
    let mut req_mfa = AuthzRequest::new(
        actor_mfa,
        Permission::new("deployment", "execute"),
        ResourceScope::workspace("org_1", "ws_prod", "deployment"),
        Environment::Production,
    );
    let dec_needs_approval = authz.evaluate(&req_mfa);
    assert!(!dec_needs_approval.allowed);
    assert_eq!(dec_needs_approval.outcome, DecisionOutcome::RequireApproval);

    req_mfa.approval_granted = true;
    let dec_approved = authz.evaluate(&req_mfa);
    assert!(dec_approved.allowed);
    assert_eq!(dec_approved.outcome, DecisionOutcome::Allow);
    assert_eq!(
        dec_approved.matched_policy.as_deref(),
        Some("pol_prod_deploy_approval")
    );

    // Critical risk action in dev without policy still requires human approval
    let mut crit_req = AuthzRequest::new(
        req_mfa.actor.clone(),
        Permission::new("workflow", "execute"),
        ResourceScope::workspace("org_1", "ws_prod", "workflow"),
        Environment::Development,
    );
    crit_req.risk_level = RiskLevel::Critical;
    let dec_crit = authz.evaluate(&crit_req);
    assert!(!dec_crit.allowed);
    assert_eq!(dec_crit.outcome, DecisionOutcome::RequireApproval);

    // Explicit Deny policy overrides Allow
    authz.register_policy(Policy {
        id: "pol_freeze".to_string(),
        name: "Deploy Freeze".to_string(),
        description: "Freeze all production deployments".to_string(),
        organization_id: Some("org_1".to_string()),
        workspace_id: Some("ws_prod".to_string()),
        effect: PolicyEffect::Deny,
        permissions: BTreeSet::from([Permission::new("deployment", "execute")]),
        resource_types: BTreeSet::from(["deployment".to_string()]),
        condition: PolicyCondition::default(),
        priority: 200,
        enabled: true,
    });
    let dec_frozen = authz.evaluate(&req_mfa);
    assert!(!dec_frozen.allowed);
    assert_eq!(dec_frozen.matched_policy.as_deref(), Some("pol_freeze"));
}

#[test]
fn revoked_and_expired_sessions_and_api_tokens_fail_verification() {
    let now = Utc::now();

    // Session lifecycle + refresh rotation + revocation + offboarding
    let mut sessions = SessionManager::new();
    let issued = sessions
        .create_session(
            "usr_1",
            "org_1",
            Some("ws_1".to_string()),
            "Desktop Windows",
            Some("127.0.0.1".to_string()),
            true,
            Duration::hours(1),
            now,
        )
        .unwrap();

    assert!(sessions.verify_session(&issued.session.id, now).is_ok());

    // Refresh rotates refresh token
    let refreshed = sessions
        .refresh_session(
            &issued.session.id,
            &issued.refresh_token,
            Duration::hours(2),
            now + Duration::minutes(10),
        )
        .unwrap();
    assert_ne!(refreshed.refresh_token, issued.refresh_token);

    // Old refresh token fails
    assert!(
        sessions
            .refresh_session(
                &issued.session.id,
                &issued.refresh_token,
                Duration::hours(2),
                now + Duration::minutes(11),
            )
            .is_err()
    );

    // Expired session fails
    assert!(
        sessions
            .verify_session(&issued.session.id, now + Duration::hours(3))
            .is_err()
    );

    // Revoked session fails
    sessions
        .revoke_session(&issued.session.id, "user_logout", now)
        .unwrap();
    let rev_err = sessions
        .verify_session(&issued.session.id, now + Duration::minutes(15))
        .unwrap_err();
    assert_eq!(rev_err.error_class(), ErrorClass::Authentication);

    // API token lifecycle + rotation + revocation
    let mut tokens = ApiTokenService::new();
    let tok = tokens
        .issue_token(
            IssueTokenRequest {
                name: "ci-runner".to_string(),
                issuer: "crayon-core".to_string(),
                audience: "crayon-api".to_string(),
                actor_id: "svc_ci".to_string(),
                actor_type: ActorType::ServiceAccount,
                organization_id: "org_1".to_string(),
                workspace_id: Some("ws_1".to_string()),
                scopes: BTreeSet::from([Permission::new("deployment", "execute")]),
                expires_at: Some(now + Duration::days(7)),
            },
            now,
        )
        .unwrap();

    // Token plaintext is redacted in Debug
    let tok_debug = format!("{tok:?}");
    assert!(!tok_debug.contains(&tok.plaintext));

    assert!(
        tokens
            .verify_token(&tok.plaintext, Some("crayon-api"), now)
            .is_ok()
    );
    assert!(
        tokens
            .verify_token(&tok.plaintext, Some("wrong-audience"), now)
            .is_err()
    );

    // Rotate token -> old token immediately revoked, new token works
    let rotated = tokens
        .rotate_token(&tok.token.id, Some(now + Duration::days(14)), now)
        .unwrap();
    assert_eq!(rotated.token.version, 2);
    assert_eq!(
        rotated.token.rotated_from.as_deref(),
        Some(tok.token.id.as_str())
    );
    assert!(
        tokens
            .verify_token(&tok.plaintext, Some("crayon-api"), now)
            .is_err()
    );
    assert!(
        tokens
            .verify_token(&rotated.plaintext, Some("crayon-api"), now)
            .is_ok()
    );

    // Revoke rotated token -> fails verification
    tokens
        .revoke_token(&rotated.token.id, "compromised", now)
        .unwrap();
    assert!(
        tokens
            .verify_token(&rotated.plaintext, Some("crayon-api"), now)
            .is_err()
    );
}

#[test]
fn secret_never_leaks_in_debug_display_json_or_audit_and_vault_encrypts_at_rest() {
    let now = Utc::now();
    let mut vault = SecretVault::new_with_random_key("mk_v1");
    let raw_secret = "sk-super-secret-provider-key-99887766";

    let secret_ref = vault
        .put_secret(
            "org_1",
            Some("ws_1".to_string()),
            "openai_api_key",
            raw_secret,
            now,
        )
        .unwrap();

    // Verify SecretRef Debug, Display, JSON never contain plaintext secret
    let ref_debug = format!("{secret_ref:?}");
    let ref_display = format!("{secret_ref}");
    let ref_json = serde_json::to_string(&secret_ref).unwrap();
    assert!(!ref_debug.contains(raw_secret));
    assert!(!ref_display.contains(raw_secret));
    assert!(!ref_json.contains(raw_secret));

    // Verify SecretValue Debug and Display never leak plaintext
    let decrypted: SecretValue = vault
        .get_secret(&secret_ref.id, "org_1", Some("ws_1"))
        .unwrap();
    assert_eq!(format!("{decrypted:?}"), "[REDACTED]");
    assert_eq!(format!("{decrypted}"), "[REDACTED]");
    assert_eq!(decrypted.expose_secret(), raw_secret);

    // Verify SecretVault Debug never leaks plaintext or key bytes
    let vault_debug = format!("{vault:?}");
    assert!(!vault_debug.contains(raw_secret));

    // Verify cross-tenant secret access is denied
    assert!(
        vault
            .get_secret(&secret_ref.id, "org_2", Some("ws_1"))
            .is_err()
    );
    assert!(
        vault
            .get_secret(&secret_ref.id, "org_1", Some("ws_other"))
            .is_err()
    );

    // Verify key rotation re-encrypts under new key_id and preserves plaintext
    vault.register_key("mk_v2", [0x42u8; 32], 2).unwrap();
    vault.set_active_key("mk_v2").unwrap();
    let rotated_ref = vault
        .rotate_secret_key(&secret_ref.id, "org_1", Some("ws_1"), now)
        .unwrap();
    assert_eq!(rotated_ref.key_id, "mk_v2");
    assert_eq!(rotated_ref.key_version, 2);
    let after_rotate = vault
        .get_secret(&secret_ref.id, "org_1", Some("ws_1"))
        .unwrap();
    assert_eq!(after_rotate.expose_secret(), raw_secret);

    // Verify AuditEvent redacts sensitive keys in metadata & JSON
    let corr = CorrelationContext::new_root(Some("org_1".to_string()), Some("ws_1".to_string()));
    let audit = AuditEvent::new(
        &corr,
        "org_1",
        Some("ws_1".to_string()),
        "usr_1",
        ActorType::HumanUser,
        "secret:read",
        "secret",
        Some(secret_ref.id.clone()),
        AuditOutcome::Success,
        "authorized read",
    )
    .with_metadata("api_key", raw_secret)
    .with_metadata("secret_ref", secret_ref.id.clone());

    let audit_json = serde_json::to_string(&audit).unwrap();
    let audit_debug = format!("{audit:?}");
    assert!(!audit_json.contains(raw_secret));
    assert!(!audit_debug.contains(raw_secret));
    assert_eq!(audit.metadata.get("api_key").unwrap(), "[REDACTED]");
}

#[test]
fn money_decimal_arithmetic_and_currency_mismatch_rejection() {
    let usd_1 = Money::new(dec("19.99"), Currency::Usd);
    let usd_2 = Money::from_minor_units(250, Currency::Usd); // 2.50 USD
    let eur_1 = Money::new(dec("10.00"), Currency::Eur);
    let jpy_1 = Money::from_minor_units(1500, Currency::Jpy);

    assert_eq!(usd_2.amount, dec("2.50"));
    assert_eq!(jpy_1.amount, dec("1500"));

    let sum = usd_1.checked_add(&usd_2).unwrap();
    assert_eq!(sum.amount, dec("22.49"));
    assert_eq!(sum.currency, Currency::Usd);

    let diff = sum.checked_sub(&usd_2).unwrap();
    assert_eq!(diff.amount, dec("19.99"));

    let tax = Money::new(dec("10.00"), Currency::Usd)
        .checked_mul(dec("0.0825"))
        .unwrap()
        .round_to_minor_units();
    // rust_decimal::round_dp uses banker's rounding (MidpointNearestEven): 0.825 -> 0.82
    assert_eq!(tax.amount, dec("0.82"));

    // Currency mismatch rejected
    let mismatch_add = usd_1.checked_add(&eur_1).unwrap_err();
    assert_eq!(mismatch_add.error_class(), ErrorClass::Validation);
    let mismatch_sub = usd_1.checked_sub(&eur_1).unwrap_err();
    assert_eq!(mismatch_sub.error_class(), ErrorClass::Validation);

    // Division by zero rejected
    assert!(usd_1.checked_div(dec("0")).is_err());

    // Invalid currency code rejected
    assert!(Currency::from_code("US").is_err());
    assert!(Currency::from_code("123").is_err());
    assert_eq!(Currency::from_code("usd").unwrap(), Currency::Usd);
}

#[test]
fn event_envelope_correlation_causation_propagation_and_serialization() {
    let corr = CorrelationContext::new_root(Some("org_1".to_string()), Some("ws_1".to_string()))
        .with_actor("agt_1", ActorType::AiAgent);

    let parent = EventEnvelope::new(
        "agent.run.started.v1",
        1,
        "agent",
        "agent-runner",
        &corr,
        "agent_run",
        "run_1",
        serde_json::json!({ "goal": "summarize" }),
    )
    .unwrap();

    let child = EventEnvelope::caused_by(
        &parent,
        "ai.request.completed.v1",
        1,
        "ai",
        "gateway",
        "model_request",
        "mreq_1",
        serde_json::json!({ "tokens": 128 }),
    )
    .unwrap();

    assert_eq!(child.correlation_id, parent.correlation_id);
    assert_eq!(child.causation_id.as_deref(), Some(parent.event_id.as_str()));
    assert_eq!(child.organization_id, parent.organization_id);
    assert_eq!(child.workspace_id, parent.workspace_id);
    assert_eq!(
        child.schema_ref,
        "schema://crayon/events/ai.request.completed/v1"
    );

    let json: serde_json::Value = serde_json::to_value(&child).unwrap();
    assert_eq!(json["actor"]["type"], "ai_agent");
    assert_eq!(json["aggregate"]["type"], "model_request");
    assert_eq!(json["event_type"], "ai.request.completed.v1");

    // Roundtrip deserialize
    let roundtrip: EventEnvelope = serde_json::from_value(json).unwrap();
    assert_eq!(roundtrip, child);
}

#[test]
fn all_fourteen_error_taxonomy_classes_and_retryability() {
    let cases = [
        (CrayonError::validation("bad input"), ErrorClass::Validation, false, 400),
        (CrayonError::authentication("bad token"), ErrorClass::Authentication, false, 401),
        (CrayonError::authorization("denied"), ErrorClass::Authorization, false, 403),
        (CrayonError::not_found("task", "1"), ErrorClass::NotFound, false, 404),
        (CrayonError::conflict("state mismatch"), ErrorClass::Conflict, false, 409),
        (CrayonError::rate_limited("slow down", Some(500)), ErrorClass::RateLimited, true, 429),
        (CrayonError::quota_exhausted("budget hit"), ErrorClass::QuotaExhausted, false, 429),
        (CrayonError::timeout("deadline"), ErrorClass::Timeout, true, 504),
        (CrayonError::cancelled("user stop"), ErrorClass::Cancelled, false, 499),
        (CrayonError::upstream_unavailable("503"), ErrorClass::UpstreamUnavailable, true, 503),
        (CrayonError::upstream_rejected("422"), ErrorClass::UpstreamRejected, false, 502),
        (CrayonError::transient_internal("db blip"), ErrorClass::TransientInternal, true, 503),
        (CrayonError::permanent_internal("bug"), ErrorClass::PermanentInternal, false, 500),
        (CrayonError::data_integrity("corrupt"), ErrorClass::DataIntegrity, false, 500),
    ];

    for (err, expected_class, expected_retry, expected_status) in cases {
        assert_eq!(err.error_class(), expected_class);
        assert_eq!(err.is_retryable(), expected_retry);
        assert_eq!(err.http_status(), expected_status);
    }
}

#[test]
fn config_registry_precedence_and_sensitive_redaction() {
    let now = Utc::now();
    let mut cfg = ConfigRegistry::new();
    cfg.set_entry(ConfigurationEntry {
        key: "ai.max_tokens".to_string(),
        value: ConfigValue::Integer(4096),
        scope: ConfigScope::Global,
        is_sensitive: false,
        description: "Global default".to_string(),
        updated_at: now,
        updated_by: "system".to_string(),
    });
    cfg.set_entry(ConfigurationEntry {
        key: "ai.max_tokens".to_string(),
        value: ConfigValue::Integer(8192),
        scope: ConfigScope::Workspace {
            organization_id: "org_1".to_string(),
            workspace_id: "ws_1".to_string(),
        },
        is_sensitive: false,
        description: "Workspace override".to_string(),
        updated_at: now,
        updated_by: "usr_1".to_string(),
    });
    cfg.set_entry(ConfigurationEntry {
        key: "smtp.password".to_string(),
        value: ConfigValue::String("super-secret-pass".to_string()),
        scope: ConfigScope::Global,
        is_sensitive: true,
        description: "Sensitive setting".to_string(),
        updated_at: now,
        updated_by: "usr_1".to_string(),
    });

    assert_eq!(
        cfg.get_entry("ai.max_tokens", Some("org_1"), Some("ws_1"))
            .unwrap()
            .value,
        ConfigValue::Integer(8192)
    );
    assert_eq!(
        cfg.get_entry("ai.max_tokens", Some("org_1"), Some("ws_other"))
            .unwrap()
            .value,
        ConfigValue::Integer(4096)
    );
    let sensitive_dbg = format!("{:?}", cfg.get_entry("smtp.password", None, None).unwrap());
    assert!(!sensitive_dbg.contains("super-secret-pass"));
    assert!(sensitive_dbg.contains("[REDACTED]"));

    cfg.set_flag(FeatureFlag {
        key: "agent.autonomous_exec".to_string(),
        enabled: true,
        organization_id: Some("org_1".to_string()),
        workspace_id: Some("ws_1".to_string()),
        allowed_actor_types: BTreeSet::from([ActorType::HumanUser]),
        description: "Only humans in ws_1".to_string(),
    });
    assert!(cfg.is_flag_enabled(
        "agent.autonomous_exec",
        Some("org_1"),
        Some("ws_1"),
        ActorType::HumanUser
    ));
    assert!(!cfg.is_flag_enabled(
        "agent.autonomous_exec",
        Some("org_1"),
        Some("ws_1"),
        ActorType::AiAgent
    ));
}
