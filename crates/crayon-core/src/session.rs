use std::collections::{BTreeSet, HashMap};
use std::fmt;

use chrono::{DateTime, Duration, Utc};
use rand::RngCore;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::authz::Permission;
use crate::error::{CrayonError, CrayonResult};
use crate::identity::ActorType;

fn hash_secret_token(plaintext: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(plaintext.as_bytes());
    hex::encode(hasher.finalize())
}

fn generate_opaque_secret(prefix: &str) -> String {
    let mut bytes = [0u8; 32];
    rand::thread_rng().fill_bytes(&mut bytes);
    format!("{prefix}_{}", hex::encode(bytes))
}

fn constant_time_eq(a: &str, b: &str) -> bool {
    let ab = a.as_bytes();
    let bb = b.as_bytes();
    if ab.len() != bb.len() {
        return false;
    }
    let mut diff = 0u8;
    for (&x, &y) in ab.iter().zip(bb.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Session {
    pub id: String,
    pub user_id: String,
    pub organization_id: String,
    pub workspace_id: Option<String>,
    pub device_info: String,
    pub ip_address: Option<String>,
    pub mfa_verified: bool,
    pub refresh_token_hash: String,
    pub created_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
    pub last_seen_at: DateTime<Utc>,
    pub revoked_at: Option<DateTime<Utc>>,
    pub revocation_reason: Option<String>,
}

impl fmt::Debug for Session {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Session")
            .field("id", &self.id)
            .field("user_id", &self.user_id)
            .field("organization_id", &self.organization_id)
            .field("workspace_id", &self.workspace_id)
            .field("mfa_verified", &self.mfa_verified)
            .field("expires_at", &self.expires_at)
            .field("revoked_at", &self.revoked_at)
            .finish()
    }
}

#[derive(Clone)]
pub struct IssuedSession {
    pub session: Session,
    pub refresh_token: String,
}

impl fmt::Debug for IssuedSession {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("IssuedSession")
            .field("session", &self.session)
            .field("refresh_token", &"[REDACTED]")
            .finish()
    }
}

#[derive(Debug, Default)]
pub struct SessionManager {
    sessions: HashMap<String, Session>,
}

impl SessionManager {
    pub fn new() -> Self {
        Self::default()
    }

    #[allow(clippy::too_many_arguments)]
    pub fn create_session(
        &mut self,
        user_id: impl Into<String>,
        organization_id: impl Into<String>,
        workspace_id: Option<String>,
        device_info: impl Into<String>,
        ip_address: Option<String>,
        mfa_verified: bool,
        ttl: Duration,
        now: DateTime<Utc>,
    ) -> CrayonResult<IssuedSession> {
        if ttl <= Duration::zero() {
            return Err(CrayonError::validation_field(
                "ttl",
                "session TTL must be positive",
            ));
        }
        let refresh_token = generate_opaque_secret("cry_ref");
        let session = Session {
            id: format!("ses_{}", Uuid::new_v4().simple()),
            user_id: user_id.into(),
            organization_id: organization_id.into(),
            workspace_id,
            device_info: device_info.into(),
            ip_address,
            mfa_verified,
            refresh_token_hash: hash_secret_token(&refresh_token),
            created_at: now,
            expires_at: now + ttl,
            last_seen_at: now,
            revoked_at: None,
            revocation_reason: None,
        };
        self.sessions.insert(session.id.clone(), session.clone());
        Ok(IssuedSession {
            session,
            refresh_token,
        })
    }

    pub fn verify_session(&self, session_id: &str, now: DateTime<Utc>) -> CrayonResult<&Session> {
        let session = self
            .sessions
            .get(session_id)
            .ok_or_else(|| CrayonError::authentication("session not found"))?;
        if session.revoked_at.is_some() {
            return Err(CrayonError::authentication("session has been revoked"));
        }
        if now >= session.expires_at {
            return Err(CrayonError::authentication("session has expired"));
        }
        Ok(session)
    }

    pub fn refresh_session(
        &mut self,
        session_id: &str,
        refresh_token: &str,
        ttl: Duration,
        now: DateTime<Utc>,
    ) -> CrayonResult<IssuedSession> {
        if ttl <= Duration::zero() {
            return Err(CrayonError::validation_field(
                "ttl",
                "session TTL must be positive",
            ));
        }
        let session = self
            .sessions
            .get_mut(session_id)
            .ok_or_else(|| CrayonError::authentication("session not found"))?;
        if session.revoked_at.is_some() {
            return Err(CrayonError::authentication("session has been revoked"));
        }
        if now >= session.expires_at {
            return Err(CrayonError::authentication("session has expired"));
        }
        let candidate_hash = hash_secret_token(refresh_token);
        if !constant_time_eq(&session.refresh_token_hash, &candidate_hash) {
            return Err(CrayonError::authentication("invalid refresh token"));
        }
        let next_refresh = generate_opaque_secret("cry_ref");
        session.refresh_token_hash = hash_secret_token(&next_refresh);
        session.last_seen_at = now;
        session.expires_at = now + ttl;
        Ok(IssuedSession {
            session: session.clone(),
            refresh_token: next_refresh,
        })
    }

    pub fn revoke_session(
        &mut self,
        session_id: &str,
        reason: impl Into<String>,
        now: DateTime<Utc>,
    ) -> CrayonResult<()> {
        let session = self
            .sessions
            .get_mut(session_id)
            .ok_or_else(|| CrayonError::not_found("session", session_id))?;
        if session.revoked_at.is_none() {
            session.revoked_at = Some(now);
            session.revocation_reason = Some(reason.into());
        }
        Ok(())
    }

    pub fn revoke_user_sessions(
        &mut self,
        user_id: &str,
        reason: impl Into<String>,
        now: DateTime<Utc>,
    ) -> usize {
        let reason = reason.into();
        let mut count = 0;
        for session in self.sessions.values_mut() {
            if session.user_id == user_id && session.revoked_at.is_none() {
                session.revoked_at = Some(now);
                session.revocation_reason = Some(reason.clone());
                count += 1;
            }
        }
        count
    }

    pub fn list_active_sessions(&self, user_id: &str, now: DateTime<Utc>) -> Vec<&Session> {
        self.sessions
            .values()
            .filter(|s| s.user_id == user_id && s.revoked_at.is_none() && now < s.expires_at)
            .collect()
    }
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApiToken {
    pub id: String,
    pub name: String,
    pub issuer: String,
    pub audience: String,
    pub actor_id: String,
    pub actor_type: ActorType,
    pub organization_id: String,
    pub workspace_id: Option<String>,
    pub scopes: BTreeSet<Permission>,
    pub token_prefix: String,
    pub token_hash: String,
    pub version: u32,
    pub created_at: DateTime<Utc>,
    pub expires_at: Option<DateTime<Utc>>,
    pub last_used_at: Option<DateTime<Utc>>,
    pub rotated_from: Option<String>,
    pub revoked_at: Option<DateTime<Utc>>,
    pub revocation_reason: Option<String>,
}

impl fmt::Debug for ApiToken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ApiToken")
            .field("id", &self.id)
            .field("name", &self.name)
            .field("actor_id", &self.actor_id)
            .field("actor_type", &self.actor_type)
            .field("organization_id", &self.organization_id)
            .field("workspace_id", &self.workspace_id)
            .field("token_prefix", &self.token_prefix)
            .field("version", &self.version)
            .field("revoked_at", &self.revoked_at)
            .finish()
    }
}

#[derive(Clone)]
pub struct IssuedApiToken {
    pub token: ApiToken,
    pub plaintext: String,
}

impl fmt::Debug for IssuedApiToken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("IssuedApiToken")
            .field("token", &self.token)
            .field("plaintext", &"[REDACTED]")
            .finish()
    }
}

#[derive(Debug, Clone)]
pub struct IssueTokenRequest {
    pub name: String,
    pub issuer: String,
    pub audience: String,
    pub actor_id: String,
    pub actor_type: ActorType,
    pub organization_id: String,
    pub workspace_id: Option<String>,
    pub scopes: BTreeSet<Permission>,
    pub expires_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Default)]
pub struct ApiTokenService {
    tokens_by_id: HashMap<String, ApiToken>,
    id_by_hash: HashMap<String, String>,
}

impl ApiTokenService {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn issue_token(
        &mut self,
        req: IssueTokenRequest,
        now: DateTime<Utc>,
    ) -> CrayonResult<IssuedApiToken> {
        if req.name.trim().is_empty() {
            return Err(CrayonError::validation_field(
                "name",
                "API token name must not be empty",
            ));
        }
        if let Some(exp) = req.expires_at
            && exp <= now
        {
            return Err(CrayonError::validation_field(
                "expires_at",
                "API token expiry must be in the future",
            ));
        }
        self.insert_token(req, 1, None, now)
    }

    fn insert_token(
        &mut self,
        req: IssueTokenRequest,
        version: u32,
        rotated_from: Option<String>,
        now: DateTime<Utc>,
    ) -> CrayonResult<IssuedApiToken> {
        let plaintext = generate_opaque_secret("cry_tok");
        let token_prefix = plaintext.chars().take(15).collect();
        let token_hash = hash_secret_token(&plaintext);
        let id = format!("tok_{}", Uuid::new_v4().simple());

        let token = ApiToken {
            id: id.clone(),
            name: req.name,
            issuer: req.issuer,
            audience: req.audience,
            actor_id: req.actor_id,
            actor_type: req.actor_type,
            organization_id: req.organization_id,
            workspace_id: req.workspace_id,
            scopes: req.scopes,
            token_prefix,
            token_hash: token_hash.clone(),
            version,
            created_at: now,
            expires_at: req.expires_at,
            last_used_at: None,
            rotated_from,
            revoked_at: None,
            revocation_reason: None,
        };

        self.id_by_hash.insert(token_hash, id.clone());
        self.tokens_by_id.insert(id, token.clone());
        Ok(IssuedApiToken { token, plaintext })
    }

    pub fn verify_token(
        &mut self,
        plaintext: &str,
        expected_audience: Option<&str>,
        now: DateTime<Utc>,
    ) -> CrayonResult<&ApiToken> {
        let candidate_hash = hash_secret_token(plaintext);
        let token_id = self
            .id_by_hash
            .get(&candidate_hash)
            .cloned()
            .ok_or_else(|| CrayonError::authentication("invalid API token"))?;

        let token = self
            .tokens_by_id
            .get_mut(&token_id)
            .ok_or_else(|| CrayonError::authentication("invalid API token"))?;

        if !constant_time_eq(&token.token_hash, &candidate_hash) {
            return Err(CrayonError::authentication("invalid API token"));
        }
        if token.revoked_at.is_some() {
            return Err(CrayonError::authentication("API token has been revoked"));
        }
        if let Some(exp) = token.expires_at
            && now >= exp
        {
            return Err(CrayonError::authentication("API token has expired"));
        }
        if let Some(aud) = expected_audience
            && token.audience != aud
        {
            return Err(CrayonError::authentication(format!(
                "API token audience mismatch: expected '{aud}'"
            )));
        }

        token.last_used_at = Some(now);
        Ok(token)
    }

    pub fn rotate_token(
        &mut self,
        token_id: &str,
        new_expires_at: Option<DateTime<Utc>>,
        now: DateTime<Utc>,
    ) -> CrayonResult<IssuedApiToken> {
        let existing = self
            .tokens_by_id
            .get(token_id)
            .cloned()
            .ok_or_else(|| CrayonError::not_found("api_token", token_id))?;

        if existing.revoked_at.is_some() {
            return Err(CrayonError::conflict("cannot rotate an already revoked token"));
        }

        self.revoke_token(token_id, "rotated", now)?;

        let req = IssueTokenRequest {
            name: existing.name,
            issuer: existing.issuer,
            audience: existing.audience,
            actor_id: existing.actor_id,
            actor_type: existing.actor_type,
            organization_id: existing.organization_id,
            workspace_id: existing.workspace_id,
            scopes: existing.scopes,
            expires_at: new_expires_at.or(existing.expires_at),
        };
        self.insert_token(req, existing.version + 1, Some(existing.id), now)
    }

    pub fn revoke_token(
        &mut self,
        token_id: &str,
        reason: impl Into<String>,
        now: DateTime<Utc>,
    ) -> CrayonResult<()> {
        let token = self
            .tokens_by_id
            .get_mut(token_id)
            .ok_or_else(|| CrayonError::not_found("api_token", token_id))?;
        if token.revoked_at.is_none() {
            token.revoked_at = Some(now);
            token.revocation_reason = Some(reason.into());
        }
        Ok(())
    }

    pub fn revoke_actor_tokens(
        &mut self,
        actor_id: &str,
        reason: impl Into<String>,
        now: DateTime<Utc>,
    ) -> usize {
        let reason = reason.into();
        let mut count = 0;
        for token in self.tokens_by_id.values_mut() {
            if token.actor_id == actor_id && token.revoked_at.is_none() {
                token.revoked_at = Some(now);
                token.revocation_reason = Some(reason.clone());
                count += 1;
            }
        }
        count
    }
}
