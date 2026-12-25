//! The contract of the token checker: what a key is, and what a verified token promises.
use crate::crypto::{ct_eq, hmac_sha256};
use crate::{decode, decode_fields, field, number};

#[derive(Debug)]
pub enum TokenError { Malformed, Algorithm, Signature, Expired, Early, Unknown }

/// A signing key: at least 16 bytes.
#[derive(Clone)]
pub struct Key(String);

impl Key {
    pub fn new(s: &str) -> Option<Key> { if s.len() >= 16 { Some(Key(s.to_string())) } else { None } }
}

pub struct Claims { pub sub: String, pub exp: u64 }

/// Whether `tag` is the HMAC-SHA256 of `data` under `key`, compared in constant time.
pub fn mac_ok(key: &Key, data: &str, tag: &[u8]) -> bool {
    assert!(tag.len() == 32, "mac_ok: a tag is 32 bytes");
    ct_eq(&hmac_sha256(key.0.as_bytes(), data.as_bytes()), tag)
}

/// Check a token `header.payload.tag` at time `now`. Whatever it returns has not expired.
pub fn verify_token(key: &Key, now: u64, token: &str) -> Result<Claims, TokenError> {
    let parts: Vec<&str> = token.split('.').collect();
    if parts.len() != 3 { return Err(TokenError::Malformed); }
    let header = decode_fields(parts[0])?;
    let payload = decode_fields(parts[1])?;
    let tag = decode(parts[2])?;
    if field(&header, "alg")? != "HS256" { return Err(TokenError::Algorithm); }
    if tag.len() != 32 { return Err(TokenError::Signature); }
    if !mac_ok(key, &format!("{}.{}", parts[0], parts[1]), &tag) { return Err(TokenError::Signature); }
    let exp = number(field(&payload, "exp")?)?;
    if exp <= now { return Err(TokenError::Expired); }
    let claims = Claims { sub: field(&payload, "sub")?.to_string(), exp };
    assert!(claims.exp > now, "verify_token: must not return an expired token");
    Ok(claims)
}
