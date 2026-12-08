//! Human approval gate for workflow runs.
//!
//! Emits a signed, single-use resume token when a run reaches an `ApprovalGate` node;
//! the token is redeemed (idempotently) to resume execution with the approver's decision.

use chrono::{DateTime, Utc};
use crayon_core::{CrayonError, CrayonResult};
use hmac::{Hmac, Mac};
use serde::{Deserialize, Serialize};
use sha2::Sha256;
use uuid::Uuid;

type HmacSha256 = Hmac<Sha256>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ApprovalDecision {
    Approved,
    Rejected,
}

/// Single-use token handed to the human approver; redeeming it resumes the run.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApprovalResumeToken {
    pub token_id: Uuid,
    pub run_id: Uuid,
    pub node_id: String,
    pub expires_at: DateTime<Utc>,
    pub signature: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApprovalRecord {
    pub token_id: Uuid,
    pub run_id: Uuid,
    pub node_id: String,
    pub decision: ApprovalDecision,
    pub decided_by: String,
    pub decided_at: DateTime<Utc>,
}

/// Issues a signed resume token for a pending approval gate. Tokens are bound to the
/// specific run+node and expire after `ttl_secs`.
pub fn issue_resume_token(
    run_id: Uuid,
    node_id: &str,
    secret: &[u8],
    ttl_secs: i64,
) -> CrayonResult<ApprovalResumeToken> {
    if node_id.is_empty() {
        return Err(CrayonError::validation_field("node_id", "approval node id required"));
    }
    if secret.is_empty() {
        return Err(CrayonError::validation_field("secret", "approval signing secret required"));
    }
    let token_id = Uuid::new_v4();
    let expires_at = Utc::now() + chrono::Duration::seconds(ttl_secs.max(0));
    let payload = payload_str(&token_id, &run_id, node_id, &expires_at);
    Ok(ApprovalResumeToken {
        token_id,
        run_id,
        node_id: node_id.to_string(),
        expires_at,
        signature: sign(secret, payload.as_bytes()),
    })
}

/// Verifies and redeems an approval token: checks the signature, the binding to the
/// run/node, expiry, and (optionally) that the token was already consumed.
///
/// `decision` is the approver's decision and `decided_by` is the explicit actor
/// attribution (must be non-empty).
pub fn redeem_resume_token_with_decision(
    token: &ApprovalResumeToken,
    expected_run_id: Uuid,
    expected_node_id: &str,
    secret: &[u8],
    consumed: &std::collections::BTreeSet<Uuid>,
    decision: ApprovalDecision,
    decided_by: &str,
) -> CrayonResult<ApprovalRecord> {
    if decided_by.is_empty() {
        return Err(CrayonError::validation_field(
            "decided_by",
            "approval decider attribution required",
        ));
    }
    if token.run_id != expected_run_id || token.node_id != expected_node_id {
        return Err(CrayonError::authorization("approval token bound to a different run/node"));
    }
    if consumed.contains(&token.token_id) {
        return Err(CrayonError::conflict("approval resume token already used"));
    }
    if Utc::now() > token.expires_at {
        return Err(CrayonError::authorization("approval resume token expired"));
    }
    let payload = payload_str(&token.token_id, &token.run_id, &token.node_id, &token.expires_at);
    let expected = sign(secret, payload.as_bytes());
    if !constant_time_eq(expected.as_bytes(), token.signature.as_bytes()) {
        return Err(CrayonError::authorization("approval resume token signature mismatch"));
    }
    Ok(ApprovalRecord {
        token_id: token.token_id,
        run_id: token.run_id,
        node_id: token.node_id.clone(),
        decision,
        decided_by: decided_by.to_string(),
        decided_at: Utc::now(),
    })
}

/// Verifies and redeems an approval token with an implicit Approved/"human"
/// decision. Delegates to [`redeem_resume_token_with_decision`].
pub fn redeem_resume_token(
    token: &ApprovalResumeToken,
    expected_run_id: Uuid,
    expected_node_id: &str,
    secret: &[u8],
    consumed: &std::collections::BTreeSet<Uuid>,
) -> CrayonResult<ApprovalRecord> {
    redeem_resume_token_with_decision(
        token,
        expected_run_id,
        expected_node_id,
        secret,
        consumed,
        ApprovalDecision::Approved,
        "human",
    )
}

fn payload_str(token_id: &Uuid, run_id: &Uuid, node_id: &str, expires_at: &DateTime<Utc>) -> String {
    format!("{token_id}:{run_id}:{node_id}:{}", expires_at.timestamp())
}

fn sign(secret: &[u8], msg: &[u8]) -> String {
    let mut mac = HmacSha256::new_from_slice(secret).expect("HMAC accepts any key length");
    mac.update(msg);
    hex::encode(mac.finalize().into_bytes())
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn token_roundtrip_and_single_use() {
        let secret = b"approval-secret";
        let run_id = Uuid::new_v4();
        let tok = issue_resume_token(run_id, "gate", secret, 600).unwrap();
        let mut consumed = std::collections::BTreeSet::new();
        let rec = redeem_resume_token(&tok, run_id, "gate", secret, &consumed).unwrap();
        assert_eq!(rec.decision, ApprovalDecision::Approved);
        consumed.insert(tok.token_id);
        assert!(redeem_resume_token(&tok, run_id, "gate", secret, &consumed).is_err());
        assert!(redeem_resume_token(&tok, Uuid::new_v4(), "gate", secret, &consumed).is_err());
        assert!(redeem_resume_token(&tok, run_id, "gate", b"wrong", &consumed).is_err());
    }

    #[test]
    fn rejected_decision_and_explicit_actor_attribution() {
        let secret = b"approval-secret";
        let run_id = Uuid::new_v4();
        let tok = issue_resume_token(run_id, "gate", secret, 600).unwrap();
        let mut consumed = std::collections::BTreeSet::new();

        // Explicit rejection with an actor.
        let rec = redeem_resume_token_with_decision(
            &tok,
            run_id,
            "gate",
            secret,
            &consumed,
            ApprovalDecision::Rejected,
            "alice",
        )
        .unwrap();
        assert_eq!(rec.decision, ApprovalDecision::Rejected);
        assert_eq!(rec.decided_by, "alice");
        assert_eq!(rec.node_id, "gate");
        assert_eq!(rec.run_id, run_id);
        consumed.insert(tok.token_id);

        // Single-use replay rejection.
        assert!(redeem_resume_token_with_decision(
            &tok,
            run_id,
            "gate",
            secret,
            &consumed,
            ApprovalDecision::Approved,
            "bob",
        )
        .is_err());

        // Empty decided_by is rejected.
        let fresh = issue_resume_token(run_id, "gate", secret, 600).unwrap();
        assert!(redeem_resume_token_with_decision(
            &fresh,
            run_id,
            "gate",
            secret,
            &std::collections::BTreeSet::new(),
            ApprovalDecision::Approved,
            "",
        )
        .is_err());
    }
}
