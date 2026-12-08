use std::collections::BTreeMap;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::authz::{AuthzDecision, DecisionOutcome};
use crate::error::{CrayonError, CrayonResult};
use crate::identity::ActorType;

/// Cross-domain correlation context per BLUEPRINT §8.3.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CorrelationContext {
    pub correlation_id: String,
    pub causation_id: Option<String>,
    pub request_id: Option<String>,
    pub organization_id: Option<String>,
    pub workspace_id: Option<String>,
    pub actor_id: Option<String>,
    pub actor_type: Option<ActorType>,
    pub project_id: Option<String>,
    pub task_id: Option<String>,
    pub agent_run_id: Option<String>,
    pub workflow_run_id: Option<String>,
}

impl CorrelationContext {
    pub fn new_root(organization_id: Option<String>, workspace_id: Option<String>) -> Self {
        Self {
            correlation_id: format!("corr_{}", Uuid::new_v4().simple()),
            causation_id: None,
            request_id: Some(format!("req_{}", Uuid::new_v4().simple())),
            organization_id,
            workspace_id,
            actor_id: None,
            actor_type: None,
            project_id: None,
            task_id: None,
            agent_run_id: None,
            workflow_run_id: None,
        }
    }

    pub fn with_actor(mut self, actor_id: impl Into<String>, actor_type: ActorType) -> Self {
        self.actor_id = Some(actor_id.into());
        self.actor_type = Some(actor_type);
        self
    }

    pub fn child_with_causation(&self, causation_id: impl Into<String>) -> Self {
        let mut next = self.clone();
        next.causation_id = Some(causation_id.into());
        next
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EventActor {
    pub id: String,
    #[serde(rename = "type")]
    pub actor_type: ActorType,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EventAggregate {
    #[serde(rename = "type")]
    pub aggregate_type: String,
    pub id: String,
}

/// Canonical cross-domain event envelope matching BLUEPRINT §8.1 and §45.6.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EventEnvelope<T = serde_json::Value> {
    pub event_id: String,
    pub event_type: String,
    pub event_version: u32,
    pub occurred_at: DateTime<Utc>,
    pub recorded_at: DateTime<Utc>,
    pub source_domain: String,
    pub source_component: String,
    pub correlation_id: String,
    pub causation_id: Option<String>,
    pub organization_id: Option<String>,
    pub workspace_id: Option<String>,
    pub actor: Option<EventActor>,
    pub aggregate: EventAggregate,
    pub payload: T,
    pub schema_ref: String,
}

impl<T> EventEnvelope<T> {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        event_type: impl Into<String>,
        event_version: u32,
        source_domain: impl Into<String>,
        source_component: impl Into<String>,
        correlation: &CorrelationContext,
        aggregate_type: impl Into<String>,
        aggregate_id: impl Into<String>,
        payload: T,
    ) -> CrayonResult<Self> {
        let event_type = event_type.into();
        if event_type.trim().is_empty() || !event_type.contains('.') {
            return Err(CrayonError::validation_field(
                "event_type",
                "event_type must be a non-empty namespaced identifier (e.g. domain.entity.action.v1)",
            ));
        }
        let now = Utc::now();
        let actor = match (&correlation.actor_id, correlation.actor_type) {
            (Some(id), Some(actor_type)) => Some(EventActor {
                id: id.clone(),
                actor_type,
            }),
            _ => None,
        };
        let base_type = event_type
            .rsplit_once(".v")
            .map(|(prefix, _)| prefix)
            .unwrap_or(event_type.as_str());
        let schema_ref = format!("schema://crayon/events/{base_type}/v{event_version}");
        Ok(Self {
            event_id: format!("evt_{}", Uuid::new_v4().simple()),
            event_type,
            event_version,
            occurred_at: now,
            recorded_at: now,
            source_domain: source_domain.into(),
            source_component: source_component.into(),
            correlation_id: correlation.correlation_id.clone(),
            causation_id: correlation.causation_id.clone(),
            organization_id: correlation.organization_id.clone(),
            workspace_id: correlation.workspace_id.clone(),
            actor,
            aggregate: EventAggregate {
                aggregate_type: aggregate_type.into(),
                id: aggregate_id.into(),
            },
            payload,
            schema_ref,
        })
    }

    /// Create a downstream event caused by `parent`, preserving `correlation_id`,
    /// tenant identifiers, and setting `causation_id = Some(parent.event_id)`.
    #[allow(clippy::too_many_arguments)]
    pub fn caused_by<P>(
        parent: &EventEnvelope<P>,
        event_type: impl Into<String>,
        event_version: u32,
        source_domain: impl Into<String>,
        source_component: impl Into<String>,
        aggregate_type: impl Into<String>,
        aggregate_id: impl Into<String>,
        payload: T,
    ) -> CrayonResult<Self> {
        let corr = CorrelationContext {
            correlation_id: parent.correlation_id.clone(),
            causation_id: Some(parent.event_id.clone()),
            request_id: None,
            organization_id: parent.organization_id.clone(),
            workspace_id: parent.workspace_id.clone(),
            actor_id: parent.actor.as_ref().map(|a| a.id.clone()),
            actor_type: parent.actor.as_ref().map(|a| a.actor_type),
            project_id: None,
            task_id: None,
            agent_run_id: None,
            workflow_run_id: None,
        };
        Self::new(
            event_type,
            event_version,
            source_domain,
            source_component,
            &corr,
            aggregate_type,
            aggregate_id,
            payload,
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AuditOutcome {
    Success,
    Denied,
    RequireApproval,
    Error,
}

const SENSITIVE_KEY_MARKERS: &[&str] = &[
    "secret",
    "password",
    "passwd",
    "token",
    "api_key",
    "apikey",
    "private_key",
    "credential",
    "authorization",
    "ciphertext",
    "master_key",
];

fn is_sensitive_key(key: &str) -> bool {
    let lower = key.to_ascii_lowercase();
    SENSITIVE_KEY_MARKERS.iter().any(|m| lower.contains(m))
}

/// Immutable security/compliance audit record (BLUEPRINT §6.3, §6.7).
/// Sensitive metadata keys are automatically redacted on insertion.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuditEvent {
    pub audit_id: String,
    pub occurred_at: DateTime<Utc>,
    pub correlation_id: String,
    pub causation_id: Option<String>,
    pub organization_id: String,
    pub workspace_id: Option<String>,
    pub actor_id: String,
    pub actor_type: ActorType,
    pub action: String,
    pub resource_type: String,
    pub resource_id: Option<String>,
    pub outcome: AuditOutcome,
    pub reason: String,
    pub policy_id: Option<String>,
    pub role_id: Option<String>,
    pub metadata: BTreeMap<String, String>,
}

impl AuditEvent {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        correlation: &CorrelationContext,
        organization_id: impl Into<String>,
        workspace_id: Option<String>,
        actor_id: impl Into<String>,
        actor_type: ActorType,
        action: impl Into<String>,
        resource_type: impl Into<String>,
        resource_id: Option<String>,
        outcome: AuditOutcome,
        reason: impl Into<String>,
    ) -> Self {
        Self {
            audit_id: format!("aud_{}", Uuid::new_v4().simple()),
            occurred_at: Utc::now(),
            correlation_id: correlation.correlation_id.clone(),
            causation_id: correlation.causation_id.clone(),
            organization_id: organization_id.into(),
            workspace_id,
            actor_id: actor_id.into(),
            actor_type,
            action: action.into(),
            resource_type: resource_type.into(),
            resource_id,
            outcome,
            reason: reason.into(),
            policy_id: None,
            role_id: None,
            metadata: BTreeMap::new(),
        }
    }

    pub fn from_authz_decision(
        correlation: &CorrelationContext,
        organization_id: impl Into<String>,
        workspace_id: Option<String>,
        actor_id: impl Into<String>,
        actor_type: ActorType,
        action: impl Into<String>,
        resource_type: impl Into<String>,
        resource_id: Option<String>,
        decision: &AuthzDecision,
    ) -> Self {
        let outcome = match decision.outcome {
            DecisionOutcome::Allow => AuditOutcome::Success,
            DecisionOutcome::Deny => AuditOutcome::Denied,
            DecisionOutcome::RequireApproval => AuditOutcome::RequireApproval,
        };
        let mut evt = Self::new(
            correlation,
            organization_id,
            workspace_id,
            actor_id,
            actor_type,
            action,
            resource_type,
            resource_id,
            outcome,
            decision.reason.clone(),
        );
        evt.policy_id = decision.matched_policy.clone();
        evt.role_id = decision.matched_role.clone();
        evt
    }

    pub fn with_metadata(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        let key = key.into();
        let val = if is_sensitive_key(&key) {
            "[REDACTED]".to_string()
        } else {
            value.into()
        };
        self.metadata.insert(key, val);
        self
    }
}
