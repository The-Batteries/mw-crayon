//! CRAYON Core Kernel (M02):
//! Identity, tenancy, layered authorization, sessions/API credentials,
//! AES-256-GCM secret vault, shared event/audit/correlation contracts,
//! error taxonomy, and decimal-only money primitives.

pub mod authz;
pub mod config;
pub mod error;
pub mod events;
pub mod identity;
pub mod money;
pub mod secrets;
pub mod session;

pub use authz::{
    AuthzDecision, AuthzRequest, AuthzService, DecisionOutcome, Permission, Policy,
    PolicyCondition, PolicyEffect, ResourceScope, Role,
};
pub use config::{ConfigRegistry, ConfigScope, ConfigValue, ConfigurationEntry, FeatureFlag};
pub use error::{CrayonError, CrayonResult, ErrorClass};
pub use events::{AuditEvent, AuditOutcome, CorrelationContext, EventActor, EventAggregate, EventEnvelope};
pub use identity::{
    Actor, ActorContext, ActorType, AgentIdentity, Environment, HostIdentity, Invitation,
    InvitationStatus, Membership, MembershipStatus, Organization, RiskLevel, ServiceIdentity, Team,
    User, UserStatus, WorkerIdentity, Workspace,
};
pub use money::{Currency, Money};
pub use secrets::{SecretRef, SecretValue, SecretVault};
pub use session::{ApiToken, ApiTokenService, IssueTokenRequest, IssuedApiToken, IssuedSession, Session, SessionManager};
