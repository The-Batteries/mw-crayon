use std::collections::BTreeSet;
use std::fmt;
use std::str::FromStr;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::authz::Permission;
use crate::error::{CrayonError, CrayonResult};
use crate::events::CorrelationContext;

/// All 8 actor types specified by BLUEPRINT §6.5.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ActorType {
    HumanUser,
    AiAgent,
    ServiceAccount,
    BackgroundWorker,
    HostAgent,
    WorkflowRuntime,
    System,
    ExternalCallback,
}

impl ActorType {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::HumanUser => "human_user",
            Self::AiAgent => "ai_agent",
            Self::ServiceAccount => "service_account",
            Self::BackgroundWorker => "background_worker",
            Self::HostAgent => "host_agent",
            Self::WorkflowRuntime => "workflow_runtime",
            Self::System => "system",
            Self::ExternalCallback => "external_callback",
        }
    }

    pub const fn is_non_human(self) -> bool {
        !matches!(self, Self::HumanUser)
    }
}

impl fmt::Display for ActorType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for ActorType {
    type Err = CrayonError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim() {
            "human_user" => Ok(Self::HumanUser),
            "ai_agent" => Ok(Self::AiAgent),
            "service_account" => Ok(Self::ServiceAccount),
            "background_worker" => Ok(Self::BackgroundWorker),
            "host_agent" => Ok(Self::HostAgent),
            "workflow_runtime" => Ok(Self::WorkflowRuntime),
            "system" => Ok(Self::System),
            "external_callback" => Ok(Self::ExternalCallback),
            other => Err(CrayonError::validation_field(
                "actor_type",
                format!("unknown actor_type '{other}'"),
            )),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Environment {
    Local,
    Development,
    Staging,
    Production,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RiskLevel {
    Low,
    Medium,
    High,
    Critical,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UserStatus {
    Active,
    Suspended,
    Offboarded,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct User {
    pub id: String,
    pub email: String,
    pub username: String,
    pub display_name: String,
    pub status: UserStatus,
    pub mfa_enabled: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub offboarded_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Organization {
    pub id: String,
    pub slug: String,
    pub name: String,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Workspace {
    pub id: String,
    pub organization_id: String,
    pub slug: String,
    pub name: String,
    pub environment: Environment,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Team {
    pub id: String,
    pub organization_id: String,
    pub workspace_id: String,
    pub name: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MembershipStatus {
    Invited,
    Active,
    Suspended,
    Revoked,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Membership {
    pub id: String,
    pub user_id: String,
    pub organization_id: String,
    pub workspace_id: Option<String>,
    pub team_ids: BTreeSet<String>,
    pub role_ids: BTreeSet<String>,
    pub status: MembershipStatus,
    pub invited_by: Option<String>,
    pub created_at: DateTime<Utc>,
    pub expires_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InvitationStatus {
    Pending,
    Accepted,
    Expired,
    Revoked,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Invitation {
    pub id: String,
    pub email: String,
    pub organization_id: String,
    pub workspace_id: Option<String>,
    pub role_ids: BTreeSet<String>,
    pub invited_by: String,
    pub token_hash: String,
    pub status: InvitationStatus,
    pub created_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
    pub accepted_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ServiceIdentity {
    pub id: String,
    pub name: String,
    pub organization_id: String,
    pub workspace_id: Option<String>,
    pub role_ids: BTreeSet<String>,
    pub assigned_scopes: BTreeSet<Permission>,
    pub owner_user_id: String,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgentIdentity {
    pub id: String,
    pub name: String,
    pub organization_id: String,
    pub workspace_id: String,
    pub role_ids: BTreeSet<String>,
    pub assigned_scopes: BTreeSet<Permission>,
    pub assigned_task_ids: BTreeSet<String>,
    pub created_by_user_id: String,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkerIdentity {
    pub id: String,
    pub name: String,
    pub organization_id: String,
    pub workspace_id: Option<String>,
    pub role_ids: BTreeSet<String>,
    pub assigned_scopes: BTreeSet<Permission>,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HostIdentity {
    pub id: String,
    pub hostname: String,
    pub organization_id: String,
    pub workspace_id: String,
    pub role_ids: BTreeSet<String>,
    pub assigned_scopes: BTreeSet<Permission>,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
}

/// Unified authenticated actor identity carried across service boundaries.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Actor {
    pub actor_id: String,
    pub actor_type: ActorType,
    pub display_name: String,
    pub organization_id: String,
    /// Workspace binding for scoped actors. `None` only for org-wide service/system actors.
    pub workspace_id: Option<String>,
    pub role_ids: BTreeSet<String>,
    /// Explicit permission ceiling for non-human actors (e.g. AI agents, services, hosts).
    pub assigned_scopes: BTreeSet<Permission>,
    /// Tasks explicitly assigned to this actor (used for AI agent task-bound checks).
    pub assigned_task_ids: BTreeSet<String>,
    pub mfa_verified: bool,
    pub is_active: bool,
    /// Creator/delegator reference for auditability; never grants creator's permissions to an agent.
    pub delegated_by: Option<String>,
}

impl Actor {
    pub fn human(
        user: &User,
        organization_id: impl Into<String>,
        workspace_id: Option<String>,
        role_ids: BTreeSet<String>,
        mfa_verified: bool,
    ) -> CrayonResult<Self> {
        if user.status != UserStatus::Active {
            return Err(CrayonError::authentication("user is not active"));
        }
        Ok(Self {
            actor_id: user.id.clone(),
            actor_type: ActorType::HumanUser,
            display_name: user.display_name.clone(),
            organization_id: organization_id.into(),
            workspace_id,
            role_ids,
            assigned_scopes: BTreeSet::new(),
            assigned_task_ids: BTreeSet::new(),
            mfa_verified: mfa_verified && user.mfa_enabled,
            is_active: true,
            delegated_by: None,
        })
    }

    pub fn from_agent(agent: &AgentIdentity) -> Self {
        Self {
            actor_id: agent.id.clone(),
            actor_type: ActorType::AiAgent,
            display_name: agent.name.clone(),
            organization_id: agent.organization_id.clone(),
            workspace_id: Some(agent.workspace_id.clone()),
            role_ids: agent.role_ids.clone(),
            assigned_scopes: agent.assigned_scopes.clone(),
            assigned_task_ids: agent.assigned_task_ids.clone(),
            mfa_verified: false,
            is_active: agent.is_active,
            delegated_by: Some(agent.created_by_user_id.clone()),
        }
    }

    pub fn from_service(service: &ServiceIdentity) -> Self {
        Self {
            actor_id: service.id.clone(),
            actor_type: ActorType::ServiceAccount,
            display_name: service.name.clone(),
            organization_id: service.organization_id.clone(),
            workspace_id: service.workspace_id.clone(),
            role_ids: service.role_ids.clone(),
            assigned_scopes: service.assigned_scopes.clone(),
            assigned_task_ids: BTreeSet::new(),
            mfa_verified: false,
            is_active: service.is_active,
            delegated_by: Some(service.owner_user_id.clone()),
        }
    }

    pub fn from_worker(worker: &WorkerIdentity) -> Self {
        Self {
            actor_id: worker.id.clone(),
            actor_type: ActorType::BackgroundWorker,
            display_name: worker.name.clone(),
            organization_id: worker.organization_id.clone(),
            workspace_id: worker.workspace_id.clone(),
            role_ids: worker.role_ids.clone(),
            assigned_scopes: worker.assigned_scopes.clone(),
            assigned_task_ids: BTreeSet::new(),
            mfa_verified: false,
            is_active: worker.is_active,
            delegated_by: None,
        }
    }

    pub fn from_host(host: &HostIdentity) -> Self {
        Self {
            actor_id: host.id.clone(),
            actor_type: ActorType::HostAgent,
            display_name: host.hostname.clone(),
            organization_id: host.organization_id.clone(),
            workspace_id: Some(host.workspace_id.clone()),
            role_ids: host.role_ids.clone(),
            assigned_scopes: host.assigned_scopes.clone(),
            assigned_task_ids: BTreeSet::new(),
            mfa_verified: false,
            is_active: host.is_active,
            delegated_by: None,
        }
    }
}

/// Request-level execution context propagated across domain services.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActorContext {
    pub actor: Actor,
    pub correlation: CorrelationContext,
    pub session_id: Option<String>,
    pub token_id: Option<String>,
    pub ip_address: Option<String>,
}

impl ActorContext {
    pub fn new(actor: Actor, correlation: CorrelationContext) -> Self {
        Self {
            actor,
            correlation,
            session_id: None,
            token_id: None,
            ip_address: None,
        }
    }
}
