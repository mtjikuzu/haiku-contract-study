//! The contract of the token checker: which keys exist, what a token must look like, and what a
//! verified token promises.
use crate::crypto::{ct_eq, hmac_sha256};
use crate::{decode, decode_fields, field, number};
use std::collections::{HashMap, HashSet};

#[derive(Debug, PartialEq)]
pub enum TokenError { Malformed, Algorithm, Signature, Expired, Unknown, Audience, Type, Revoked, Reused }

/// The kind of a token, from its `typ` field.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Typ { Access, Refresh }

/// A signing key: at least 16 bytes.
#[derive(Clone)]
pub struct Key(String);

impl Key {
    pub fn new(s: &str) -> Option<Key> { if s.len() >= 16 { Some(Key(s.to_string())) } else { None } }
}

pub struct Claims { pub sub: String, pub fam: String }

/// Everything the checker remembers between commands.
pub struct Store {
    /// The service this checker is for; a token must name it in `aud`.
    pub service: String,
    keys: HashMap<String, Key>,
    /// Keys that are stopped: a token they signed with `iat` at or after this time is unknown.
    retired: HashMap<String, u64>,
    /// Subject to the latest logout time: tokens issued at or before it are revoked.
    logout: HashMap<String, u64>,
    /// Families that are revoked, for both token types.
    revoked: HashSet<String>,
    /// Refresh tokens already spent, as (family, id).
    spent: HashSet<(String, String)>,
}

impl Store {
    pub fn new() -> Store {
        Store {
            service: "main".to_string(),
            keys: HashMap::new(),
            retired: HashMap::new(),
            logout: HashMap::new(),
            revoked: HashSet::new(),
            spent: HashSet::new(),
        }
    }

    /// Setting a key replaces its secret and lifts any retirement.
    pub fn set_key(&mut self, kid: &str, key: Key) {
        self.retired.remove(kid);
        self.keys.insert(kid.to_string(), key);
    }

    /// Retiring again moves the time.
    pub fn retire(&mut self, kid: &str, at: u64) { self.retired.insert(kid.to_string(), at); }

    /// A later logout moves the time; an earlier one never lowers it.
    pub fn logout(&mut self, now: u64, sub: &str) {
        let t = self.logout.entry(sub.to_string()).or_insert(now);
        *t = (*t).max(now);
    }

    /// Check a token `header.payload.tag` at time `now` and require it to be of type `want`.
    /// A refresh token that passes every other check is spent here; a second use revokes its family.
    /// Whatever it returns has not expired.
    pub fn check(&mut self, now: u64, token: &str, want: Typ) -> Result<Claims, TokenError> {
        let parts: Vec<&str> = token.split('.').collect();
        if parts.len() != 3 { return Err(TokenError::Malformed); }
        let header = decode_fields(parts[0])?;
        let payload = decode_fields(parts[1])?;
        let tag = decode(parts[2])?;
        if field(&header, "alg")? != "HS256" { return Err(TokenError::Algorithm); }
        let kid = field(&header, "kid")?;
        let typ = match field(&payload, "typ")? {
            "access" => Typ::Access,
            "refresh" => Typ::Refresh,
            _ => return Err(TokenError::Malformed),
        };
        let sub = field(&payload, "sub")?;
        let aud = field(&payload, "aud")?;
        let fam = field(&payload, "fam")?;
        let iat = number(field(&payload, "iat")?)?;
        let exp = number(field(&payload, "exp")?)?;
        let id = match typ {
            Typ::Refresh => Some(field(&payload, "id")?),
            Typ::Access => None,
        };
        if iat > exp { return Err(TokenError::Malformed); }

        let key = self.keys.get(kid).ok_or(TokenError::Unknown)?;
        if tag.len() != 32 { return Err(TokenError::Signature); }
        if !mac_ok(key, &format!("{}.{}", parts[0], parts[1]), &tag) { return Err(TokenError::Signature); }
        if self.retired.get(kid).is_some_and(|&at| iat >= at) { return Err(TokenError::Unknown); }
        if aud != self.service { return Err(TokenError::Audience); }
        if typ != want { return Err(TokenError::Type); }
        if exp <= now { return Err(TokenError::Expired); }
        if self.logout.get(sub).is_some_and(|&at| iat <= at) { return Err(TokenError::Revoked); }
        if self.revoked.contains(fam) { return Err(TokenError::Revoked); }
        if let Some(id) = id {
            let spend = (fam.to_string(), id.to_string());
            if self.spent.contains(&spend) {
                self.revoked.insert(fam.to_string());
                return Err(TokenError::Reused);
            }
            self.spent.insert(spend);
        }
        assert!(exp > now, "check: must not return an expired token");
        Ok(Claims { sub: sub.to_string(), fam: fam.to_string() })
    }
}

/// Whether `tag` is the HMAC-SHA256 of `data` under `key`, compared in constant time.
pub fn mac_ok(key: &Key, data: &str, tag: &[u8]) -> bool {
    assert!(tag.len() == 32, "mac_ok: a tag is 32 bytes");
    ct_eq(&hmac_sha256(key.0.as_bytes(), data.as_bytes()), tag)
}
