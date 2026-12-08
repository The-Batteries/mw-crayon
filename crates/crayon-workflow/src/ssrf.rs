//! SSRF-hardened outbound URL policy.
//!
//! Blocks non-HTTP schemes, loopback, link-local, RFC1918, CGNAT (100.64.0.0/10),
//! cloud metadata endpoints, IPv6 ULA/link-local/loopback, and internal-only TLDs.

use crayon_core::{CrayonError, CrayonResult};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

/// Hostname suffixes reserved for internal/private networks.
const INTERNAL_TLDS: &[&str] = &[
    ".local",
    ".localhost",
    ".internal",
    ".intranet",
    ".lan",
    ".home",
    ".corp",
    ".private",
    ".localdomain",
    ".ds",
    ".home.arpa",
];

/// Blocks loopback, link-local, RFC1918, cloud metadata, and non-HTTP schemes against SSRF.
pub fn validate_outbound_url(raw_url: &str) -> CrayonResult<()> {
    let lower = raw_url.trim().to_ascii_lowercase();
    if !(lower.starts_with("https://") || lower.starts_with("http://")) {
        return Err(CrayonError::authorization(format!(
            "disallowed URL scheme in workflow HTTP node: `{raw_url}`"
        )));
    }
    let after_scheme = raw_url
        .split_once("://")
        .map(|(_, rest)| rest)
        .unwrap_or_default();
    let host_port = after_scheme.split('/').next().unwrap_or_default();
    let host = if let Some(stripped) = host_port.strip_prefix('[') {
        stripped.split(']').next().unwrap_or_default()
    } else {
        host_port.split(':').next().unwrap_or_default()
    }
    .to_ascii_lowercase();
    let host = host.trim_end_matches('.');

    if host.is_empty() {
        return Err(CrayonError::authorization(
            "SSRF guard blocked URL with empty hostname".to_string(),
        ));
    }
    if host == "localhost" || INTERNAL_TLDS.iter().any(|tld| host.ends_with(tld)) {
        return Err(CrayonError::authorization(format!(
            "SSRF guard blocked internal/loopback hostname `{host}`"
        )));
    }
    if let Ok(ip) = host.parse::<IpAddr>() {
        if is_private_or_reserved_ip(ip) {
            return Err(CrayonError::authorization(format!(
                "SSRF guard blocked reserved IP address `{ip}`"
            )));
        }
    }
    Ok(())
}

/// True for any IPv4/IPv6 address that must never be reached from a workflow HTTP node:
/// loopback, unspecified, link-local, multicast, RFC1918 private, CGNAT, benchmarking,
/// documentation, cloud metadata, and IPv6 ULA/site-local.
pub fn is_private_or_reserved_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => is_private_v4(v4),
        IpAddr::V6(v6) => is_private_v6(v6),
    }
}

fn is_private_v4(v4: Ipv4Addr) -> bool {
    let o = v4.octets();
    v4.is_loopback()
        || v4.is_private()
        || v4.is_link_local()
        || v4.is_unspecified()
        || v4.is_multicast()
        || (o[0] == 100 && (o[1] & 0b1100_0000) == 64) // CGNAT 100.64.0.0/10
        || o == [169, 254, 169, 254] // cloud metadata (AWS/GCP/Azure)
        || o == [255, 255, 255, 255] // broadcast
        || o[0] == 0 // 0.0.0.0/8 "this network"
        || (o[0] == 192 && o[1] == 0 && o[2] == 0) // 192.0.0.0/24 IETF protocol assignments
        || (o[0] == 192 && o[1] == 0 && o[2] == 2) // 192.0.2.0/24 TEST-NET-1
        || (o[0] == 198 && (o[1] == 18 || o[1] == 19)) // 198.18.0.0/15 benchmarking
        || (o[0] == 198 && o[1] == 51 && o[2] == 100) // TEST-NET-2
        || (o[0] == 203 && o[1] == 0 && o[2] == 113) // TEST-NET-3
        || o[0] >= 240 // reserved / broadcast 240.0.0.0/4
}

fn is_private_v6(v6: Ipv6Addr) -> bool {
    let s = v6.segments();
    v6.is_loopback()
        || v6.is_unspecified()
        || v6.is_multicast()
        || (s[0] & 0xfe00) == 0xfc00 // ULA fc00::/7
        || (s[0] & 0xffc0) == 0xfe80 // link-local fe80::/10
        || (s[0] & 0xffc0) == 0xfec0 // site-local fec0::/10 (deprecated)
        || (s[0] == 0x2001 && s[1] == 0xdb8) // 2001:db8::/32 documentation
        || v6.to_ipv4_mapped().is_some_and(is_private_v4) // ::ffff:0:0/96 mapped
}
