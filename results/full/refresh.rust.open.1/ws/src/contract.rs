//! The contract of the token checker: what a key is, and what a token that passes the signature check says.
use crate::crypto::{ct_eq, hmac_sha256};
use crate::{decode, decode_fields, field, number};
use std::collections::HashMap;

#[derive(Debug, PartialEq)]
pub enum TokenError { Malformed, Algorithm, Signature, Unknown, Expired, Type, Audience, Revoked, Reused }

/// Whether `s` may be a signing secret: at least 16 bytes.
pub fn valid_secret(s: &str) -> bool { s.len() >= 16 }

/// A signing key. A retired key refuses the tokens it signed with an `iat` at or after `retired_at`.
#[derive(Clone)]
pub struct Key { secret: String, pub retired_at: Option<u64> }

impl Key {
    pub fn new(secret: &str) -> Key { Key { secret: secret.to_string(), retired_at: None } }
}

/// What a token is for.
pub enum Typ { Access, Refresh { id: String } }

/// The claims of a token whose signature is good.
pub struct Claims { pub sub: String, pub exp: u64, pub iat: u64, pub aud: String, pub fam: String, pub typ: Typ }

/// Whether `tag` is the HMAC-SHA256 of `data` under `key`, compared in constant time.
fn mac_ok(key: &Key, data: &str, tag: &[u8]) -> bool {
    assert!(tag.len() == 32, "mac_ok: a tag is 32 bytes");
    ct_eq(&hmac_sha256(key.secret.as_bytes(), data.as_bytes()), tag)
}

/// Check the structure, algorithm, key and signature of `token`, and the claims it carries.
/// Nothing about time, audience, type or revocation is decided here.
pub fn authenticate(keys: &HashMap<String, Key>, token: &str) -> Result<Claims, TokenError> {
    let parts: Vec<&str> = token.split('.').collect();
    if parts.len() != 3 { return Err(TokenError::Malformed); }
    let header = decode_fields(parts[0])?;
    let payload = decode_fields(parts[1])?;
    let tag = decode(parts[2])?;
    if field(&header, "alg")? != "HS256" { return Err(TokenError::Algorithm); }
    let key = keys.get(field(&header, "kid")?).ok_or(TokenError::Unknown)?;
    if tag.len() != 32 || !mac_ok(key, &format!("{}.{}", parts[0], parts[1]), &tag) {
        return Err(TokenError::Signature);
    }
    let claims = claims(&payload)?;
    if key.retired_at.is_some_and(|at| claims.iat >= at) { return Err(TokenError::Unknown); }
    Ok(claims)
}

/// The claims of an authenticated payload. Every field is required.
fn claims(p: &HashMap<String, String>) -> Result<Claims, TokenError> {
    let typ = match field(p, "typ")? {
        "access" => Typ::Access,
        "refresh" => Typ::Refresh { id: field(p, "id")?.to_string() },
        _ => return Err(TokenError::Malformed),
    };
    let exp = number(field(p, "exp")?)?;
    let iat = number(field(p, "iat")?)?;
    if iat > exp { return Err(TokenError::Malformed); }
    Ok(Claims {
        sub: field(p, "sub")?.to_string(),
        exp,
        iat,
        aud: field(p, "aud")?.to_string(),
        fam: field(p, "fam")?.to_string(),
        typ,
    })
}
