//! RADIUS packet primitives (RFC 2865 §3 + RFC 9765 transport selection).

use crayon_core::{CrayonError, CrayonResult};
use hmac::{Hmac, Mac};
use ipnet::IpNet;
use serde::{Deserialize, Serialize};
use sha2::Sha256;

type HmacSha256 = Hmac<Sha256>;

/// RADIUS packet code (RFC 2865 §4.1 / RFC 2866 / RFC 5176).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum RadiusCode {
    AccessRequest = 1,
    AccessAccept = 2,
    AccessReject = 3,
    AccountingRequest = 4,
    AccountingResponse = 5,
    DisconnectRequest = 40,
    CoaRequest = 43,
}

impl RadiusCode {
    /// RFC 2865 §4.2 — response code carried by a reply to this request.
    /// `None` for response codes and for CoA/Disconnect (RFC 5176 replies use
    /// dedicated Ack/Not-Ack codes outside this enum).
    pub fn reply_code(self) -> Option<RadiusCode> {
        match self {
            RadiusCode::AccessRequest => Some(RadiusCode::AccessAccept),
            RadiusCode::AccountingRequest => Some(RadiusCode::AccountingResponse),
            _ => None,
        }
    }

    /// Whether the code is a request (client -> server) code.
    pub fn is_request(self) -> bool {
        matches!(
            self,
            RadiusCode::AccessRequest
                | RadiusCode::AccountingRequest
                | RadiusCode::DisconnectRequest
                | RadiusCode::CoaRequest
        )
    }
}

/// Transport offered to a NAS (RFC 9765 standardizes RadSec/TLS over TCP).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TransportMode {
    UdpLegacy,
    RadSecTls9765,
}

/// A registered Network Access Server.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NasClient {
    pub nas_id: String,
    pub cidr: IpNet,
    pub transport: TransportMode,
    pub shared_secret: String,
}

/// Simplified RADIUS request/response envelope used by the AAA layer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RadiusPacket {
    pub code: RadiusCode,
    pub identifier: u8,
    pub authenticator: [u8; 16],
    pub username: String,
    pub session_id: String,
    pub vsa_vendor_id: Option<u32>,
}

impl RadiusPacket {
    /// Builds a request packet with a non-secret (zeroed) authenticator.
    pub fn request(code: RadiusCode, identifier: u8, username: &str, session_id: &str) -> Self {
        Self {
            code,
            identifier,
            authenticator: [0u8; 16],
            username: username.to_string(),
            session_id: session_id.to_string(),
            vsa_vendor_id: None,
        }
    }

    /// Reply code for this packet (RFC 2865 §4.2), if this is a request.
    pub fn reply_code(&self) -> Option<RadiusCode> {
        self.code.reply_code()
    }
}

/// Message-Authenticator style HMAC over the packet body (RFC 2865 §5.14
/// mandates an authenticator keyed with the shared secret; we derive 32 bytes
/// via HMAC-SHA256 for the RadSec-flavoured transport of RFC 9765).
pub fn sign_message_authenticator(secret: &[u8], body: &[u8]) -> CrayonResult<[u8; 32]> {
    let mut mac = HmacSha256::new_from_slice(secret)
        .map_err(|e| CrayonError::TransientInternal { message: e.to_string() })?;
    mac.update(body);
    let bytes = mac.finalize().into_bytes();
    let mut out = [0u8; 32];
    out.copy_from_slice(&bytes);
    Ok(out)
}
