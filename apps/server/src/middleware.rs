//! HTTP middleware for crayon-server (T47/T57/T70).
//! - RBAC role extraction from `x-crayon-role` header (Admin/Operator/Reader)
//! - HMAC-SHA256 bearer token signing & verification for mutating routes
//! - `x-request-id` UUID/counter propagation
//! - Security headers: `x-content-type-options: nosniff`, `x-frame-options: DENY`, `cache-control: no-store`
//! - CORS headers via state.cors_origin

use crate::state::AppState;
use axum::{
    extract::{Request, State},
    http::{HeaderMap, HeaderValue, StatusCode},
    middleware::Next,
    response::Response,
};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

static REQUEST_COUNTER: AtomicU64 = AtomicU64::new(0);

// ┌─────────────────────────────────────────────────────────────────────────┐
// │ Pure-Rust SHA-256 + HMAC-SHA256 (no external crypto crates)             │
// └─────────────────────────────────────────────────────────────────────────┘

const SHA256_BLOCK_SIZE: usize = 64;
const SHA256_DIGEST_SIZE: usize = 32;

const K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x27b70a4c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

fn rotr(x: u32, n: u32) -> u32 {
    x.rotate_right(n)
}

fn sha256_compress(state: &mut [u32; 8], block: &[u8; 64]) {
    let mut w = [0u32; 64];
    for i in 0..16 {
        w[i] = u32::from_be_bytes([block[i * 4], block[i * 4 + 1], block[i * 4 + 2], block[i * 4 + 3]]);
    }
    for i in 16..64 {
        let s0 = rotr(w[i - 15], 7) ^ rotr(w[i - 15], 18) ^ (w[i - 15] >> 3);
        let s1 = rotr(w[i - 2], 17) ^ rotr(w[i - 2], 19) ^ (w[i - 2] >> 10);
        w[i] = w[i - 16]
            .wrapping_add(s0)
            .wrapping_add(w[i - 7])
            .wrapping_add(s1);
    }
    let mut a = state[0];
    let mut b = state[1];
    let mut c = state[2];
    let mut d = state[3];
    let mut e = state[4];
    let mut f = state[5];
    let mut g = state[6];
    let mut h = state[7];

    for i in 0..64 {
        let s1 = rotr(e, 6) ^ rotr(e, 11) ^ rotr(e, 25);
        let ch = (e & f) ^ ((!e) & g);
        let temp1 = h
            .wrapping_add(s1)
            .wrapping_add(ch)
            .wrapping_add(K[i])
            .wrapping_add(w[i]);
        let s0 = rotr(a, 2) ^ rotr(a, 13) ^ rotr(a, 22);
        let maj = (a & b) ^ (a & c) ^ (b & c);
        let temp2 = s0.wrapping_add(maj);

        h = g;
        g = f;
        f = e;
        e = d.wrapping_add(temp1);
        d = c;
        c = b;
        b = a;
        a = temp1.wrapping_add(temp2);
    }

    state[0] = state[0].wrapping_add(a);
    state[1] = state[1].wrapping_add(b);
    state[2] = state[2].wrapping_add(c);
    state[3] = state[3].wrapping_add(d);
    state[4] = state[4].wrapping_add(e);
    state[5] = state[5].wrapping_add(f);
    state[6] = state[6].wrapping_add(g);
    state[7] = state[7].wrapping_add(h);
}

fn sha256(data: &[u8]) -> [u8; 32] {
    let mut state: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
    ];

    let bit_len = (data.len() as u64).wrapping_mul(8);
    let padded_len = data.len() + 1 + ((56 - ((data.len() + 1) % 64)) % 64) + 8;

    let mut padded = Vec::with_capacity(padded_len);
    padded.extend_from_slice(data);
    padded.push(0x80);
    while padded.len() % 64 != 56 {
        padded.push(0x00);
    }
    padded.extend_from_slice(&bit_len.to_be_bytes());

    for chunk in padded.chunks(64) {
        let mut block = [0u8; 64];
        block.copy_from_slice(chunk);
        sha256_compress(&mut state, &block);
    }

    let mut out = [0u8; 32];
    for i in 0..8 {
        out[i * 4..i * 4 + 4].copy_from_slice(&state[i].to_be_bytes());
    }
    out
}

fn hmac_sha256(key: &[u8], message: &[u8]) -> [u8; 32] {
    let block_size = SHA256_BLOCK_SIZE;
    let mut padded_key = [0u8; SHA256_BLOCK_SIZE];
    if key.len() > block_size {
        let hashed = sha256(key);
        padded_key[..SHA256_DIGEST_SIZE].copy_from_slice(&hashed);
    } else {
        padded_key[..key.len()].copy_from_slice(key);
    }

    let mut ipad = [0u8; SHA256_BLOCK_SIZE];
    let mut opad = [0u8; SHA256_BLOCK_SIZE];
    for i in 0..block_size {
        ipad[i] = padded_key[i] ^ 0x36;
        opad[i] = padded_key[i] ^ 0x5c;
    }

    let mut inner = Vec::with_capacity(block_size + message.len());
    inner.extend_from_slice(&ipad);
    inner.extend_from_slice(message);
    let inner_hash = sha256(&inner);

    let mut outer = Vec::with_capacity(block_size + SHA256_DIGEST_SIZE);
    outer.extend_from_slice(&opad);
    outer.extend_from_slice(&inner_hash);
    sha256(&outer)
}

fn hex_encode(bytes: &[u8]) -> String {
    const CHARS: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(CHARS[(b >> 4) as usize] as char);
        out.push(CHARS[(b & 0x0f) as usize] as char);
    }
    out
}

/// Constant-time comparison of two byte slices.
/// Returns true if equal, without early-exit timing differences.
fn ct_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff: u8 = 0;
    for i in 0..a.len() {
        diff |= a[i] ^ b[i];
    }
    diff == 0
}

// ┌─────────────────────────────────────────────────────────────────────────┐
// │ RBAC roles                                                              │
// └─────────────────────────────────────────────────────────────────────────┘

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    Admin,
    Operator,
    Reader,
}

impl Role {
    pub fn can_mutate(&self) -> bool {
        matches!(self, Role::Admin | Role::Operator)
    }

    pub fn can_read(&self) -> bool {
        true // All roles can read
    }

    fn as_str(&self) -> &'static str {
        match self {
            Role::Admin => "Admin",
            Role::Operator => "Operator",
            Role::Reader => "Reader",
        }
    }
}

fn parse_role(s: &str) -> Option<Role> {
    match s {
        "Admin" => Some(Role::Admin),
        "Operator" => Some(Role::Operator),
        "Reader" => Some(Role::Reader),
        _ => None,
    }
}

// ┌─────────────────────────────────────────────────────────────────────────┐
// │ HMAC-SHA256 bearer token signing & verification                         │
// │ Token format: `<role>|<exp_unix>|<hmac_sha256_hex>`                     │
// │   hmac = HMAC-SHA256(secret, `<role>|<exp_unix>`)                       │
// └─────────────────────────────────────────────────────────────────────────┘

/// Sign a bearer token: HMAC-SHA256 over `role|exp` with the given secret.
pub fn sign_bearer_token(role: Role, exp_unix: u64, secret: &[u8]) -> String {
    let content = format!("{}|{}", role.as_str(), exp_unix);
    let sig = hmac_sha256(secret, content.as_bytes());
    format!("{}|{}", content, hex_encode(&sig))
}

/// Verify a bearer token: checks signature (constant-time), expiry, and role.
pub fn verify_bearer_token(
    token: &str,
    required_role: Role,
    secret: &[u8],
) -> Result<(), (StatusCode, &'static str)> {
    let parts: Vec<&str> = token.splitn(3, '|').collect();
    if parts.len() != 3 {
        return Err((StatusCode::UNAUTHORIZED, "Malformed bearer token"));
    }
    let role_str = parts[0];
    let exp_str = parts[1];
    let sig_hex = parts[2];

    let role = parse_role(role_str).ok_or((StatusCode::UNAUTHORIZED, "Invalid role in token"))?;
    if role != required_role {
        return Err((StatusCode::FORBIDDEN, "Insufficient role for operation"));
    }

    let exp_unix: u64 = exp_str
        .parse()
        .map_err(|_| (StatusCode::UNAUTHORIZED, "Invalid expiry in token"))?;

    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    if now >= exp_unix {
        return Err((StatusCode::UNAUTHORIZED, "Bearer token expired"));
    }

    let content = format!("{}|{}", role_str, exp_str);
    let expected = hmac_sha256(secret, content.as_bytes());
    let expected_hex = hex_encode(&expected);

    if !ct_eq(sig_hex.as_bytes(), expected_hex.as_bytes()) {
        return Err((StatusCode::UNAUTHORIZED, "Invalid bearer token signature"));
    }

    Ok(())
}

/// Extract and validate RBAC role from `x-crayon-role` header.
/// Returns the role if valid, or an error response.
pub fn extract_role(headers: &HeaderMap) -> Result<Role, (StatusCode, &'static str)> {
    let role_header = headers
        .get("x-crayon-role")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");

    match role_header {
        "Admin" => Ok(Role::Admin),
        "Operator" => Ok(Role::Operator),
        "Reader" => Ok(Role::Reader),
        "" => Err((StatusCode::FORBIDDEN, "Missing x-crayon-role header")),
        _ => Err((StatusCode::FORBIDDEN, "Invalid x-crayon-role value")),
    }
}

/// Check for bearer token authorization (for mutating routes).
/// Verifies HMAC-SHA256 signed tokens with role + expiry claims.
pub fn check_bearer_auth(
    headers: &HeaderMap,
    required_role: Role,
    secret: &[u8],
) -> Result<(), (StatusCode, &'static str)> {
    let auth_header = headers
        .get("authorization")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");

    if !auth_header.starts_with("Bearer ") {
        return Err((StatusCode::UNAUTHORIZED, "Missing or invalid Bearer token"));
    }
    let token = &auth_header[7..];
    verify_bearer_token(token, required_role, secret)
}

// ┌─────────────────────────────────────────────────────────────────────────┐
// │ Request ID / security headers                                           │
// └─────────────────────────────────────────────────────────────────────────┘

/// Generate or extract request ID from `x-request-id` header.
fn get_or_generate_request_id(headers: &HeaderMap) -> String {
    if let Some(id) = headers.get("x-request-id").and_then(|v| v.to_str().ok()) {
        if !id.is_empty() {
            return id.to_string();
        }
    }
    let counter = REQUEST_COUNTER.fetch_add(1, Ordering::Relaxed);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    format!("req-{nanos}-{counter:06}")
}

/// Add security headers to response.
fn add_security_headers(headers: &mut HeaderMap) {
    headers.insert(
        "x-content-type-options",
        HeaderValue::from_static("nosniff"),
    );
    headers.insert(
        "x-frame-options",
        HeaderValue::from_static("DENY"),
    );
    headers.insert(
        "cache-control",
        HeaderValue::from_static("no-store"),
    );
}

/// Add CORS headers to response.
fn add_cors_headers(headers: &mut HeaderMap, cors_origin: &str) {
    headers.insert(
        "access-control-allow-origin",
        HeaderValue::from_str(cors_origin).unwrap_or_else(|_| HeaderValue::from_static("*")),
    );
    headers.insert(
        "access-control-allow-methods",
        HeaderValue::from_static("GET, POST, PUT, PATCH, DELETE, OPTIONS"),
    );
    headers.insert(
        "access-control-allow-headers",
        HeaderValue::from_static("content-type, authorization, x-crayon-role, x-request-id"),
    );
}

/// Middleware to add request ID and security headers to all responses.
pub async fn request_id_and_security_headers(
    State(state): State<AppState>,
    mut request: Request,
    next: Next,
) -> Response {
    let request_id = get_or_generate_request_id(request.headers());
    
    // Safely insert request ID header - never panic on invalid ASCII
    let request_id_header = HeaderValue::from_str(&request_id)
        .unwrap_or_else(|_| HeaderValue::from_static("req-invalid"));
    request.headers_mut().insert("x-request-id", request_id_header);

    let mut response = next.run(request).await;
    add_security_headers(response.headers_mut());
    add_cors_headers(response.headers_mut(), &state.cors_origin);
    response.headers_mut().insert(
        "x-request-id",
        HeaderValue::from_str(&request_id).unwrap_or_else(|_| HeaderValue::from_static("req-invalid")),
    );
    response
}

/// Middleware for RBAC on mutating routes (POST, PUT, PATCH, DELETE).
pub async fn rbac_mutating_middleware(
    State(state): State<AppState>,
    request: Request,
    next: Next,
) -> Result<Response, (StatusCode, &'static str)> {
    let method = request.method().clone();
    let is_mutating = matches!(
        method.as_str(),
        "POST" | "PUT" | "PATCH" | "DELETE"
    );

    if is_mutating {
        // Check RBAC role
        let role = extract_role(request.headers())?;
        if !role.can_mutate() {
            return Err((StatusCode::FORBIDDEN, "Insufficient role for mutating operation"));
        }

        // Check Bearer token (HMAC-SHA256 signed, role + expiry bound)
        check_bearer_auth(request.headers(), role, &state.bearer_secret)?;
    }

    Ok(next.run(request).await)
}

/// Middleware for read-only routes (RBAC only, no bearer required).
pub async fn rbac_readonly_middleware(
    request: Request,
    next: Next,
) -> Result<Response, (StatusCode, &'static str)> {
    let role = extract_role(request.headers())?;
    if !role.can_read() {
        return Err((StatusCode::FORBIDDEN, "Insufficient role for read operation"));
    }
    Ok(next.run(request).await)
}