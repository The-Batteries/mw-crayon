//! RADIUS accounting session types (RFC 2866).

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::net::Ipv4Addr;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccountingSession {
    pub session_id: String,
    pub username: String,
    pub framed_ip: Ipv4Addr,
    pub input_octets: u64,
    pub output_octets: u64,
    pub active: bool,
    pub updated_at: DateTime<Utc>,
}
