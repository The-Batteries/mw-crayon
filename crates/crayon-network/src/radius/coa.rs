//! RADIUS CoA / Disconnect-Request (RFC 5176).

use serde::{Deserialize, Serialize};
use std::net::Ipv4Addr;

/// CoA-Request packet (RFC 5176, code 43).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CoaRequest {
    pub identifier: u8,
    pub authenticator: [u8; 16],
    pub username: String,
    pub session_id: String,
    pub nas_ip: Option<Ipv4Addr>,
}

/// CoA response disposition.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CoaResponseCode {
    Ack,
    Nak,
}

/// Disconnect-Request packet (RFC 5176, code 40).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DisconnectRequest {
    pub identifier: u8,
    pub authenticator: [u8; 16],
    pub username: String,
    pub session_id: String,
}
