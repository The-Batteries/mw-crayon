//! RADIUS AAA implementation (RFC 2865, 2866, 5176, 9765) re-exported cleanly from crate root.

use crayon_core::{CrayonError, CrayonResult};
use hmac::{Hmac, Mac};
use chrono::Utc;
use ipnet::Ipv4Net;
use sha2::Sha256;
use std::collections::{BTreeMap, BTreeSet};
use std::net::Ipv4Addr;

pub mod accounting;
pub mod coa;
pub mod ipam;
pub mod packet;
pub mod vsa;

pub use accounting::*;
pub use coa::*;
pub use ipam::*;
pub use packet::*;
pub use vsa::*;

/// Central RADIUS AAA server: NAS registration, message signing, IPAM, and accounting.
#[derive(Debug, Default)]
pub struct RadiusServer {
    clients: BTreeMap<String, packet::NasClient>,
    sessions: BTreeMap<String, accounting::AccountingSession>,
    allocated_ips: BTreeSet<Ipv4Addr>,
}

impl RadiusServer {
    pub fn register_nas(&mut self, client: packet::NasClient) -> CrayonResult<()> {
        // RFC 9765 recommends explicit TLS transport; UDP requires strong >=16 char secret.
        if client.transport == packet::TransportMode::UdpLegacy
            && client.shared_secret.len() < 16
        {
            return Err(CrayonError::validation_field(
                "shared_secret",
                "RADIUS shared secret for UDP NAS must be >= 16 bytes",
            ));
        }
        self.clients.insert(client.nas_id.clone(), client);
        Ok(())
    }

    pub fn sign_message_authenticator(secret: &[u8], body: &[u8]) -> CrayonResult<[u8; 32]> {
        let mut mac = Hmac::<Sha256>::new_from_slice(secret)
            .map_err(|e| CrayonError::TransientInternal { message: e.to_string() })?;
        mac.update(body);
        let bytes = mac.finalize().into_bytes();
        let mut out = [0u8; 32];
        out.copy_from_slice(&bytes);
        Ok(out)
    }

    pub fn allocate_ip(&mut self, pool: Ipv4Net) -> CrayonResult<Ipv4Addr> {
        for ip in pool.hosts() {
            if !self.allocated_ips.contains(&ip) {
                self.allocated_ips.insert(ip);
                return Ok(ip);
            }
        }
        Err(CrayonError::QuotaExhausted {
            message: format!("IPAM pool {pool} exhausted"),
        })
    }

    pub fn ingest_accounting(
        &mut self,
        session_id: &str,
        username: &str,
        framed_ip: Ipv4Addr,
        in_octets: u64,
        out_octets: u64,
        stop: bool,
    ) {
        if stop {
            self.allocated_ips.remove(&framed_ip);
        }
        self.sessions.insert(
            session_id.to_string(),
            accounting::AccountingSession {
                session_id: session_id.to_string(),
                username: username.to_string(),
                framed_ip,
                input_octets: in_octets,
                output_octets: out_octets,
                active: !stop,
                updated_at: Utc::now(),
            },
        );
    }

    pub fn session(&self, session_id: &str) -> Option<&accounting::AccountingSession> {
        self.sessions.get(session_id)
    }
}
