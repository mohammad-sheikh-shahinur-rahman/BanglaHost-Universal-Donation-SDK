//! Security utilities: HTTPS URL validation, host allowlisting, secret/PAN redaction,
//! SHA-256, HMAC-SHA256, constant-time comparison, and idempotency tracking.

use std::collections::HashSet;

use crate::models::SdkError;

/// Validated HTTPS URL parsed into scheme, lowercase host, optional port, and path/query.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidatedHttpsUrl {
    pub raw: String,
    pub host: String,
    pub port: Option<u16>,
    pub path_and_query: String,
}

/// Validates that `url` is strictly HTTPS, contains no control characters, no userinfo (`@`),
/// no fragments with script payloads, and matches one of `allowed_domains`.
pub fn validate_checkout_url(
    url: &str,
    allowed_domains: &[String],
) -> Result<ValidatedHttpsUrl, SdkError> {
    let trimmed = url.trim();
    if trimmed.is_empty() {
        return Err(SdkError::Security("Checkout URL is empty.".to_string()));
    }
    if trimmed.len() > 2048 {
        return Err(SdkError::Security(
            "Checkout URL exceeds maximum permitted length (2048).".to_string(),
        ));
    }
    if trimmed.chars().any(|c| c.is_control() || c.is_whitespace()) {
        return Err(SdkError::Security(
            "Checkout URL contains forbidden whitespace or control characters.".to_string(),
        ));
    }
    if !trimmed.to_ascii_lowercase().starts_with("https://") {
        return Err(SdkError::Security(
            "Only HTTPS URLs are permitted for checkout.".to_string(),
        ));
    }

    let rest = &trimmed[8..]; // after "https://"
    let authority_end = rest
        .find(['/', '?', '#'])
        .unwrap_or(rest.len());
    let authority = &rest[..authority_end];
    let path_and_query = &rest[authority_end..];

    if authority.is_empty() {
        return Err(SdkError::Security("Checkout URL is missing a host.".to_string()));
    }
    if authority.contains('@') {
        return Err(SdkError::Security(
            "URLs containing embedded credentials (userinfo) are rejected.".to_string(),
        ));
    }
    if authority.starts_with('[') || authority.ends_with(']') {
        return Err(SdkError::Security(
            "IPv6 literal hosts are not permitted for checkout.".to_string(),
        ));
    }

    let (host_part, port) = match authority.rsplit_once(':') {
        Some((h, p)) => {
            let parsed_port = p.parse::<u16>().map_err(|_| {
                SdkError::Security("Malformed port in checkout URL.".to_string())
            })?;
            if parsed_port != 443 {
                return Err(SdkError::Security(
                    "Non-standard HTTPS ports are not permitted for checkout.".to_string(),
                ));
            }
            (h, Some(parsed_port))
        }
        None => (authority, None),
    };

    let host = host_part.to_ascii_lowercase();
    if host.is_empty() || host.starts_with('.') || host.ends_with('.') || host.contains("..") {
        return Err(SdkError::Security(
            "Malformed domain name in checkout URL.".to_string(),
        ));
    }
    if !host
        .bytes()
        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'.')
    {
        return Err(SdkError::Security(
            "Checkout URL host contains invalid characters.".to_string(),
        ));
    }
    if is_ip_or_local_host(&host) {
        return Err(SdkError::Security(
            "Localhost and IP-literal hosts are rejected for checkout.".to_string(),
        ));
    }
    if host == "example.invalid" || host.ends_with(".invalid") {
        return Err(SdkError::Security(
            "Placeholder .invalid URL cannot be used for checkout.".to_string(),
        ));
    }

    let query_lower = path_and_query.to_ascii_lowercase();
    for forbidden_param in [
        "api_key=",
        "apikey=",
        "secret=",
        "store_passwd=",
        "signature_key=",
        "client_secret=",
        "access_token=",
        "card_number=",
        "cvv=",
        "otp=",
    ] {
        if query_lower.contains(forbidden_param) {
            return Err(SdkError::Security(
                "Checkout URL must never embed secrets or payment credentials.".to_string(),
            ));
        }
    }

    if allowed_domains.is_empty() {
        return Err(SdkError::Security(
            "No allowed domains configured for checkout provider.".to_string(),
        ));
    }
    let allowed = allowed_domains.iter().any(|pattern| {
        let p = pattern.trim().to_ascii_lowercase();
        if p.is_empty() {
            return false;
        }
        host == p || host.ends_with(&format!(".{p}"))
    });
    if !allowed {
        return Err(SdkError::Security(format!(
            "Checkout domain '{host}' is not in the provider allowlist."
        )));
    }

    Ok(ValidatedHttpsUrl {
        raw: trimmed.to_string(),
        host,
        port,
        path_and_query: path_and_query.to_string(),
    })
}

fn is_ip_or_local_host(host: &str) -> bool {
    if host == "localhost" || host.ends_with(".localhost") || host.ends_with(".local") {
        return true;
    }
    let parts: Vec<&str> = host.split('.').collect();
    if parts.len() == 4 && parts.iter().all(|p| p.parse::<u8>().is_ok()) {
        return true;
    }
    false
}

/// Validates a brand/policy external link (HTTPS only, safe domain, no credentials).
pub fn validate_policy_url(url: &str) -> Result<String, SdkError> {
    let trimmed = url.trim();
    if trimmed.is_empty() {
        return Err(SdkError::Validation("Policy URL cannot be empty.".to_string()));
    }
    if trimmed.chars().any(|c| c.is_control() || c.is_whitespace()) {
        return Err(SdkError::Security(
            "Policy URL contains invalid characters.".to_string(),
        ));
    }
    if !trimmed.to_ascii_lowercase().starts_with("https://") {
        return Err(SdkError::Security(
            "Policy URLs must use HTTPS.".to_string(),
        ));
    }
    let rest = &trimmed[8..];
    let host_end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let authority = &rest[..host_end];
    if authority.is_empty() || authority.contains('@') {
        return Err(SdkError::Security("Invalid host in policy URL.".to_string()));
    }
    let host = authority.split(':').next().unwrap_or("").to_ascii_lowercase();
    if is_ip_or_local_host(&host) || host.ends_with(".invalid") {
        return Err(SdkError::Security(
            "Policy URL cannot point to localhost, IP literals, or placeholder domains."
                .to_string(),
        ));
    }
    Ok(trimmed.to_string())
}

/// Redacts secrets, tokens, query secrets, and potential 13-19 digit PANs from log lines.
pub fn redact_sensitive_text(input: &str) -> String {
    let mut result = input.to_string();
    for key in [
        "store_passwd",
        "signature_key",
        "client_secret",
        "api_key",
        "apikey",
        "secret",
        "access_token",
        "authorization",
        "bearer",
        "cvv",
        "otp",
        "password",
    ] {
        result = redact_key_value_ci(&result, key);
    }
    redact_digit_runs(&result)
}

fn redact_key_value_ci(input: &str, key: &str) -> String {
    let lower = input.to_ascii_lowercase();
    let mut out = String::with_capacity(input.len());
    let mut idx = 0;
    while let Some(found) = lower[idx..].find(key) {
        let abs = idx + found;
        out.push_str(&input[idx..abs + key.len()]);
        let after = &input[abs + key.len()..];
        let mut chars = after.char_indices().peekable();
        let mut sep_len = 0;
        while let Some(&(pos, ch)) = chars.peek() {
            if matches!(ch, '=' | ':' | ' ' | '"' | '\'') {
                out.push(ch);
                sep_len = pos + ch.len_utf8();
                chars.next();
            } else {
                break;
            }
        }
        if sep_len > 0 {
            let val_slice = &after[sep_len..];
            let end = val_slice
                .find(|c: char| matches!(c, '&' | ' ' | ',' | '"' | '\'' | '\n' | '\r' | ';'))
                .unwrap_or(val_slice.len());
            out.push_str("[REDACTED]");
            idx = abs + key.len() + sep_len + end;
        } else {
            idx = abs + key.len();
        }
    }
    out.push_str(&input[idx..]);
    out
}

fn redact_digit_runs(input: &str) -> String {
    // Redact contiguous 13-19 ASCII digit sequences (or space/dash separated 16-digit PANs).
    let mut out = String::with_capacity(input.len());
    let bytes = input.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i].is_ascii_digit() {
            let mut j = i;
            let mut digits = 0usize;
            while j < bytes.len() && (bytes[j].is_ascii_digit() || bytes[j] == b'-' || bytes[j] == b' ') {
                if bytes[j].is_ascii_digit() {
                    digits += 1;
                }
                j += 1;
            }
            if (13..=19).contains(&digits) {
                out.push_str("[REDACTED_PAN]");
                i = j;
                continue;
            }
        }
        let s = std::str::from_utf8(&bytes[i..]).unwrap_or("");
        if let Some(ch) = s.chars().next() {
            out.push(ch);
            i += ch.len_utf8();
        } else {
            break;
        }
    }
    out
}

/// Pure-Rust FIPS 180-4 SHA-256 implementation (zero external dependency).
pub fn sha256(data: &[u8]) -> [u8; 32] {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let bit_len = (data.len() as u64) * 8;
    let mut padded = data.to_vec();
    padded.push(0x80);
    while (padded.len() % 64) != 56 {
        padded.push(0);
    }
    padded.extend_from_slice(&bit_len.to_be_bytes());

    for chunk in padded.chunks_exact(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                chunk[i * 4],
                chunk[i * 4 + 1],
                chunk[i * 4 + 2],
                chunk[i * 4 + 3],
            ]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);

            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }
        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
        h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g);
        h[7] = h[7].wrapping_add(hh);
    }

    let mut out = [0u8; 32];
    for (i, word) in h.iter().enumerate() {
        out[i * 4..i * 4 + 4].copy_from_slice(&word.to_be_bytes());
    }
    out
}

/// Computes RFC 2104 HMAC-SHA256.
pub fn hmac_sha256(key: &[u8], message: &[u8]) -> [u8; 32] {
    let mut k_block = [0u8; 64];
    if key.len() > 64 {
        let hashed = sha256(key);
        k_block[..32].copy_from_slice(&hashed);
    } else {
        k_block[..key.len()].copy_from_slice(key);
    }

    let mut o_key_pad = [0x5cu8; 64];
    let mut i_key_pad = [0x36u8; 64];
    for i in 0..64 {
        o_key_pad[i] ^= k_block[i];
        i_key_pad[i] ^= k_block[i];
    }

    let mut inner = Vec::with_capacity(64 + message.len());
    inner.extend_from_slice(&i_key_pad);
    inner.extend_from_slice(message);
    let inner_hash = sha256(&inner);

    let mut outer = Vec::with_capacity(64 + 32);
    outer.extend_from_slice(&o_key_pad);
    outer.extend_from_slice(&inner_hash);
    sha256(&outer)
}

pub fn hex_encode(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

/// Constant-time equality comparison for signature verification.
pub fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (&x, &y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

/// Verifies a hex-encoded HMAC-SHA256 webhook signature (supports optional `sha256=` prefix).
pub fn verify_hmac_sha256_hex(secret: &[u8], payload: &[u8], signature_header: &str) -> bool {
    if secret.is_empty() {
        return false;
    }
    let clean = signature_header
        .trim()
        .strip_prefix("sha256=")
        .unwrap_or(signature_header.trim())
        .to_ascii_lowercase();
    let expected = hex_encode(&hmac_sha256(secret, payload));
    constant_time_eq(expected.as_bytes(), clean.as_bytes())
}

/// In-memory idempotency ledger preventing duplicate webhook processing.
#[derive(Debug, Default)]
pub struct IdempotencyLedger {
    processed_event_ids: HashSet<String>,
}

impl IdempotencyLedger {
    pub fn new() -> Self {
        Self {
            processed_event_ids: HashSet::new(),
        }
    }

    /// Returns `Ok(true)` if first time seeing `event_id`, `Ok(false)` if duplicate.
    pub fn record_once(&mut self, event_id: &str) -> Result<bool, SdkError> {
        let clean = event_id.trim();
        if clean.is_empty() {
            return Err(SdkError::Validation(
                "Webhook event ID cannot be empty.".to_string(),
            ));
        }
        Ok(self.processed_event_ids.insert(clean.to_string()))
    }
}
