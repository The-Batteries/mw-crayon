use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt;

use serde::{Deserialize, Serialize};

use crate::error::{CrayonError, CrayonResult};
use crate::identity::{Actor, ActorType, Environment, Membership, MembershipStatus, RiskLevel};

/// Capability identifier `<resource>:<action>`, supporting `*` wildcard.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Permission {
    pub resource: String,
    pub action: String,
}

impl Permission {
    pub fn new(resource: impl Into<String>, action: impl Into<String>) -> Self {
        Self {
            resource: resource.into(),
            action: action.into(),
        }
    }

    pub fn parse(spec: &str) -> CrayonResult<Self> {
        let Some((resource, action)) = spec.split_once(':') else {
            return Err(CrayonError::validation_field(
                "permission",
                format!("permission '{spec}' must follow '<resource>:<action>' format"),
            ));
        };
        if resource.trim().is_empty() || action.trim().is_empty() {
            return Err(CrayonError::validation_field(
                "permission",
                "permission resource and action must not be empty",
            ));
        }
        Ok(Self::new(resource.trim(), action.trim()))
    }

    /// Returns true if `self` (a granted capability or pattern) covers `required`.
    pub fn grants(&self, required: &Permission) -> bool {
        let res_match = self.resource == "*" || self.resource == required.resource;
        let act_match = self.action == "*" || self.action == required.action;
        res_match && act_match
    }

    pub fn is_authz_mutation(&self) -> bool {
        let authz_res = matches!(
            self.resource.as_str(),
            "authz" | "role" | "policy" | "permission" | "membership" | "*"
        );
        let mutating_act = matches!(
            self.action.as_str(),
            "assign" | "grant" | "write" | "create" | "update" | "delete" | "escalate" | "*"
        );
        authz_res && mutating_act
    }
}

impl fmt::Debug for Permission {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}", self.resource, self.action)
    }
}

impl fmt::Display for Permission {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}", self.resource, self.action)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Role {
    pub id: String,
    pub name: String,
    pub description: String,
    pub organization_id: Option<String>,
    pub permissions: BTreeSet<Permission>,
    /// If non-empty, restricts which actor types may hold/exercise this role.
    pub allowed_actor_types: BTreeSet<ActorType>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResourceScope {
    pub organization_id: String,
    pub workspace_id: Option<String>,
    pub project_id: Option<String>,
    pub resource_type: String,
    pub resource_id: Option<String>,
}

impl ResourceScope {
    pub fn workspace(
        organization_id: impl Into<String>,
        workspace_id: impl Into<String>,
        resource_type: impl Into<String>,
    ) -> Self {
        Self {
            organization_id: organization_id.into(),
            workspace_id: Some(workspace_id.into()),
            project_id: None,
            resource_type: resource_type.into(),
            resource_id: None,
        }
    }

    pub fn organization(
        organization_id: impl Into<String>,
        resource_type: impl Into<String>,
    ) -> Self {
        Self {
            organization_id: organization_id.into(),
            workspace_id: None,
            project_id: None,
            resource_type: resource_type.into(),
            resource_id: None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PolicyEffect {
    Allow,
    Deny,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PolicyCondition {
    pub allowed_actor_types: Option<BTreeSet<ActorType>>,
    pub allowed_environments: Option<BTreeSet<Environment>>,
    pub max_risk_level: Option<RiskLevel>,
    pub require_mfa: bool,
    pub require_human_approval: bool,
    pub require_assigned_task: bool,
    pub required_attributes: BTreeMap<String, String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Policy {
    pub id: String,
    pub name: String,
    pub description: String,
    pub organization_id: Option<String>,
    pub workspace_id: Option<String>,
    pub effect: PolicyEffect,
    pub permissions: BTreeSet<Permission>,
    pub resource_types: BTreeSet<String>,
    pub condition: PolicyCondition,
    pub priority: i32,
    pub enabled: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuthzRequest {
    pub actor: Actor,
    pub permission: Permission,
    pub scope: ResourceScope,
    pub environment: Environment,
    pub risk_level: RiskLevel,
    pub task_id: Option<String>,
    pub attributes: BTreeMap<String, String>,
    pub approval_granted: bool,
}

impl AuthzRequest {
    pub fn new(
        actor: Actor,
        permission: Permission,
        scope: ResourceScope,
        environment: Environment,
    ) -> Self {
        Self {
            actor,
            permission,
            scope,
            environment,
            risk_level: RiskLevel::Low,
            task_id: None,
            attributes: BTreeMap::new(),
            approval_granted: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DecisionOutcome {
    Allow,
    Deny,
    RequireApproval,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuthzDecision {
    pub allowed: bool,
    pub outcome: DecisionOutcome,
    pub reason: String,
    pub matched_policy: Option<String>,
    pub matched_role: Option<String>,
    pub evaluated_layers: Vec<String>,
}

impl AuthzDecision {
    fn deny(
        reason: impl Into<String>,
        matched_policy: Option<String>,
        matched_role: Option<String>,
        evaluated_layers: Vec<String>,
    ) -> Self {
        Self {
            allowed: false,
            outcome: DecisionOutcome::Deny,
            reason: reason.into(),
            matched_policy,
            matched_role,
            evaluated_layers,
        }
    }

    fn require_approval(
        reason: impl Into<String>,
        matched_policy: Option<String>,
        matched_role: Option<String>,
        evaluated_layers: Vec<String>,
    ) -> Self {
        Self {
            allowed: false,
            outcome: DecisionOutcome::RequireApproval,
            reason: reason.into(),
            matched_policy,
            matched_role,
            evaluated_layers,
        }
    }

    fn allow(
        reason: impl Into<String>,
        matched_policy: Option<String>,
        matched_role: Option<String>,
        evaluated_layers: Vec<String>,
    ) -> Self {
        Self {
            allowed: true,
            outcome: DecisionOutcome::Allow,
            reason: reason.into(),
            matched_policy,
            matched_role,
            evaluated_layers,
        }
    }
}

/// Layered server-side authorization engine (BLUEPRINT §6.4):
/// 1. Tenant / Workspace / Actor boundary
/// 2. Non-human / AI Agent scope containment & self-escalation guard
/// 3. RBAC (Role permissions)
/// 4. ABAC / Policy & Human Approval gate
///
/// Default deny. Every decision is explainable.
#[derive(Debug, Default)]
pub struct AuthzService {
    roles: HashMap<String, Role>,
    policies: Vec<Policy>,
    memberships: Vec<Membership>,
}

impl AuthzService {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register_role(&mut self, role: Role) {
        self.roles.insert(role.id.clone(), role);
    }

    pub fn register_policy(&mut self, policy: Policy) {
        self.policies.retain(|p| p.id != policy.id);
        self.policies.push(policy);
        self.policies.sort_by(|a, b| b.priority.cmp(&a.priority));
    }

    pub fn register_membership(&mut self, membership: Membership) {
        self.memberships.retain(|m| m.id != membership.id);
        self.memberships.push(membership);
    }

    pub fn evaluate(&self, req: &AuthzRequest) -> AuthzDecision {
        let mut layers = Vec::new();
        layers.push("tenant_boundary".to_string());

        // Layer 1: Actor activity & Tenant / Workspace boundary
        if !req.actor.is_active {
            return AuthzDecision::deny("actor is inactive or offboarded", None, None, layers);
        }

        if req.actor.organization_id != req.scope.organization_id {
            return AuthzDecision::deny(
                format!(
                    "cross-organization access denied: actor org '{}' != target org '{}'",
                    req.actor.organization_id, req.scope.organization_id
                ),
                None,
                None,
                layers,
            );
        }

        if let Some(target_ws) = &req.scope.workspace_id {
            match &req.actor.workspace_id {
                Some(actor_ws) if actor_ws != target_ws => {
                    return AuthzDecision::deny(
                        format!(
                            "cross-workspace access denied: actor workspace '{actor_ws}' != target workspace '{target_ws}'"
                        ),
                        None,
                        None,
                        layers,
                    );
                }
                None if req.actor.actor_type == ActorType::HumanUser => {
                    // Check if human user has an active membership explicitly granting target_ws
                    let has_ws_membership = self.memberships.iter().any(|m| {
                        m.user_id == req.actor.actor_id
                            && m.organization_id == req.scope.organization_id
                            && m.status == MembershipStatus::Active
                            && (m.workspace_id.as_deref() == Some(target_ws.as_str())
                                || m.workspace_id.is_none())
                    });
                    if !has_ws_membership {
                        return AuthzDecision::deny(
                            format!(
                                "cross-workspace access denied: user '{}' has no active membership in workspace '{target_ws}'",
                                req.actor.actor_id
                            ),
                            None,
                            None,
                            layers,
                        );
                    }
                }
                _ => {}
            }
        }

        // Layer 2: Non-human / AI agent scope containment
        layers.push("actor_scope_containment".to_string());
        if req.actor.actor_type == ActorType::AiAgent {
            if req.permission.is_authz_mutation() {
                return AuthzDecision::deny(
                    "AI agent cannot self-grant permissions or mutate authorization roles/policies",
                    None,
                    None,
                    layers,
                );
            }
            let in_assigned_scope = req
                .actor
                .assigned_scopes
                .iter()
                .any(|scope_perm| scope_perm.grants(&req.permission));
            if !in_assigned_scope {
                return AuthzDecision::deny(
                    format!(
                        "AI agent '{}' exceeded assigned scope for permission '{}'",
                        req.actor.actor_id, req.permission
                    ),
                    None,
                    None,
                    layers,
                );
            }
            if let Some(task_id) = &req.task_id
                && !req.actor.assigned_task_ids.is_empty()
                && !req.actor.assigned_task_ids.contains(task_id)
            {
                return AuthzDecision::deny(
                    format!(
                        "AI agent '{}' is not assigned to task '{task_id}'",
                        req.actor.actor_id
                    ),
                    None,
                    None,
                    layers,
                );
            }
        } else if req.actor.actor_type.is_non_human() && !req.actor.assigned_scopes.is_empty() {
            let in_assigned_scope = req
                .actor
                .assigned_scopes
                .iter()
                .any(|scope_perm| scope_perm.grants(&req.permission));
            if !in_assigned_scope {
                return AuthzDecision::deny(
                    format!(
                        "non-human actor '{}' ({}) exceeded assigned scope for '{}'",
                        req.actor.actor_id, req.actor.actor_type, req.permission
                    ),
                    None,
                    None,
                    layers,
                );
            }
        }

        // Layer 3: RBAC evaluation
        layers.push("rbac".to_string());
        let mut effective_role_ids: BTreeSet<String> = req.actor.role_ids.clone();
        if req.actor.actor_type == ActorType::HumanUser {
            for m in &self.memberships {
                if m.user_id == req.actor.actor_id
                    && m.organization_id == req.scope.organization_id
                    && m.status == MembershipStatus::Active
                    && (m.workspace_id.is_none() || m.workspace_id == req.scope.workspace_id)
                {
                    effective_role_ids.extend(m.role_ids.iter().cloned());
                }
            }
        }

        let mut matched_role: Option<String> = None;
        for role_id in &effective_role_ids {
            if let Some(role) = self.roles.get(role_id) {
                if let Some(role_org) = &role.organization_id
                    && role_org != &req.scope.organization_id
                {
                    continue;
                }
                if !role.allowed_actor_types.is_empty()
                    && !role.allowed_actor_types.contains(&req.actor.actor_type)
                {
                    continue;
                }
                if role.permissions.iter().any(|p| p.grants(&req.permission)) {
                    matched_role = Some(role.id.clone());
                    break;
                }
            }
        }

        let Some(role_id) = matched_role else {
            return AuthzDecision::deny(
                format!(
                    "default deny: actor '{}' lacks RBAC role permission for '{}'",
                    req.actor.actor_id, req.permission
                ),
                None,
                None,
                layers,
            );
        };

        // Layer 4: ABAC / Policy & Approval evaluation
        layers.push("abac_policy_approval".to_string());
        let matching_policies: Vec<&Policy> = self
            .policies
            .iter()
            .filter(|p| p.enabled)
            .filter(|p| {
                p.organization_id
                    .as_ref()
                    .is_none_or(|org| org == &req.scope.organization_id)
            })
            .filter(|p| {
                p.workspace_id
                    .as_ref()
                    .is_none_or(|ws| req.scope.workspace_id.as_ref() == Some(ws))
            })
            .filter(|p| {
                p.resource_types.is_empty()
                    || p.resource_types.contains("*")
                    || p.resource_types.contains(&req.scope.resource_type)
            })
            .filter(|p| p.permissions.iter().any(|perm| perm.grants(&req.permission)))
            .collect();

        // Explicit Deny policies take precedence
        for policy in matching_policies
            .iter()
            .filter(|p| p.effect == PolicyEffect::Deny)
        {
            if Self::policy_scope_matches(policy, req) {
                return AuthzDecision::deny(
                    format!("denied by policy '{}': {}", policy.name, policy.description),
                    Some(policy.id.clone()),
                    Some(role_id),
                    layers,
                );
            }
        }

        // Evaluate conditions on matching Allow policies (all matching allow policies enforce their guardrails)
        let mut matched_allow_policy: Option<String> = None;
        for policy in matching_policies
            .iter()
            .filter(|p| p.effect == PolicyEffect::Allow)
        {
            if let Some(actor_types) = &policy.condition.allowed_actor_types
                && !actor_types.contains(&req.actor.actor_type)
            {
                return AuthzDecision::deny(
                    format!(
                        "policy '{}' restricts actor_type '{}'",
                        policy.name, req.actor.actor_type
                    ),
                    Some(policy.id.clone()),
                    Some(role_id),
                    layers,
                );
            }
            if let Some(envs) = &policy.condition.allowed_environments
                && !envs.contains(&req.environment)
            {
                return AuthzDecision::deny(
                    format!(
                        "policy '{}' disallows environment '{:?}'",
                        policy.name, req.environment
                    ),
                    Some(policy.id.clone()),
                    Some(role_id),
                    layers,
                );
            }
            if let Some(max_risk) = policy.condition.max_risk_level
                && req.risk_level > max_risk
            {
                return AuthzDecision::deny(
                    format!(
                        "policy '{}' denies risk_level '{:?}' exceeding max '{:?}'",
                        policy.name, req.risk_level, max_risk
                    ),
                    Some(policy.id.clone()),
                    Some(role_id),
                    layers,
                );
            }
            if policy.condition.require_mfa && !req.actor.mfa_verified {
                return AuthzDecision::deny(
                    format!("policy '{}' requires verified MFA", policy.name),
                    Some(policy.id.clone()),
                    Some(role_id),
                    layers,
                );
            }
            if policy.condition.require_assigned_task {
                let assigned = req
                    .task_id
                    .as_ref()
                    .is_some_and(|tid| req.actor.assigned_task_ids.contains(tid));
                if !assigned {
                    return AuthzDecision::deny(
                        format!("policy '{}' requires an assigned task", policy.name),
                        Some(policy.id.clone()),
                        Some(role_id),
                        layers,
                    );
                }
            }
            for (k, expected) in &policy.condition.required_attributes {
                if req.attributes.get(k) != Some(expected) {
                    return AuthzDecision::deny(
                        format!("policy '{}' requires attribute '{k}={expected}'", policy.name),
                        Some(policy.id.clone()),
                        Some(role_id),
                        layers,
                    );
                }
            }
            if policy.condition.require_human_approval && !req.approval_granted {
                return AuthzDecision::require_approval(
                    format!("policy '{}' requires explicit human approval", policy.name),
                    Some(policy.id.clone()),
                    Some(role_id),
                    layers,
                );
            }
            if matched_allow_policy.is_none() {
                matched_allow_policy = Some(policy.id.clone());
            }
        }

        // High/critical risk actions always require human approval if not already approved
        if req.risk_level == RiskLevel::Critical && !req.approval_granted {
            return AuthzDecision::require_approval(
                "critical-risk action requires explicit human approval",
                matched_allow_policy,
                Some(role_id),
                layers,
            );
        }

        AuthzDecision::allow(
            format!(
                "allowed by role '{role_id}' for permission '{}' within scope '{}:{}'",
                req.permission, req.scope.organization_id, req.scope.resource_type
            ),
            matched_allow_policy,
            Some(role_id),
            layers,
        )
    }

    fn policy_scope_matches(policy: &Policy, req: &AuthzRequest) -> bool {
        if let Some(actor_types) = &policy.condition.allowed_actor_types
            && !actor_types.contains(&req.actor.actor_type)
        {
            return false;
        }
        if let Some(envs) = &policy.condition.allowed_environments
            && !envs.contains(&req.environment)
        {
            return false;
        }
        for (k, expected) in &policy.condition.required_attributes {
            if req.attributes.get(k) != Some(expected) {
                return false;
            }
        }
        true
    }

    pub fn authorize_or_err(&self, req: &AuthzRequest) -> CrayonResult<AuthzDecision> {
        let decision = self.evaluate(req);
        if decision.allowed {
            Ok(decision)
        } else {
            Err(CrayonError::authorization_with_policy(
                decision.reason,
                decision.matched_policy,
            ))
        }
    }
}
