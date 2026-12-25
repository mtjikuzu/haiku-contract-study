//! The contract of the token checker: which keys exist, what a verified token promises,
//! and what each kind of token may be used for.
use crate::crypto::{ct_eq, hmac_sha256};
use crate::{decode, decode_fields, field, number};
use std::collections::{HashMap, HashSet};

#[derive(Debug, PartialEq)]
pub enum TokenError { Malformed, Algorithm, Signature, Expired, Unknown, Audience, Type, Revoked, Reused }

/// What a token is for: `verify` takes access tokens, `refresh` takes refresh tokens.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Kind { Access, Refresh }

/// A signing key: at least 16 bytes. Tokens it signed with an `iat` at or after `retired_at` are unknown.
pub struct Key { secret: String, retired_at: Option<u64> }

impl Key {
    pub fn new(secret: &str) -> Option<Key> {
        if secret.len() >= 16 { Some(Key { secret: secret.to_string(), retired_at: None }) } else { None }
    }
}

pub struct Claims { pub sub: String, pub fam: String }

/// Whether `tag` is the HMAC-SHA256 of `data` under `key`, compared in constant time.
pub fn mac_ok(key: &Key, data: &str, tag: &[u8]) -> bool {
    assert!(tag.len() == 32, "mac_ok: a tag is 32 bytes");
    ct_eq(&hmac_sha256(key.secret.as_bytes(), data.as_bytes()), tag)
}

/// Everything the checker remembers between commands.
pub struct Checker {
    keys: HashMap<String, Key>,
    service: String,
    /// Latest logout time per subject: tokens of that subject issued at or before it are revoked.
    logouts: HashMap<String, u64>,
    /// Families that have been revoked.
    revoked: HashSet<String>,
    /// Refresh tokens already spent, as (family, id).
    used: HashSet<(String, String)>,
}

impl Checker {
    pub fn new() -> Checker {
        Checker {
            keys: HashMap::new(),
            service: "main".to_string(),
            logouts: HashMap::new(),
            revoked: HashSet::new(),
            used: HashSet::new(),
        }
    }

    /// Set the secret of `kid`, replacing any earlier secret and lifting its retirement.
    /// Returns false, changing nothing, if the kid is empty or the secret is too short.
    pub fn set_key(&mut self, kid: &str, secret: &str) -> bool {
        match Key::new(secret) {
            Some(k) if !kid.is_empty() => { self.keys.insert(kid.to_string(), k); true }
            _ => false,
        }
    }

    /// Stop `kid` for tokens issued at `at` or later. Retiring again moves `at`.
    pub fn retire(&mut self, kid: &str, at: u64) -> Result<(), TokenError> {
        let key = self.keys.get_mut(kid).ok_or(TokenError::Unknown)?;
        key.retired_at = Some(at);
        Ok(())
    }

    pub fn set_service(&mut self, name: &str) { self.service = name.to_string(); }

    /// End all logins of `sub` as of `now`.
    pub fn logout(&mut self, now: u64, sub: &str) {
        let latest = self.logouts.entry(sub.to_string()).or_insert(0);
        *latest = (*latest).max(now);
    }

    /// Check a token of kind `want` at time `now`. A refresh token that passes is spent;
    /// one that is presented again is reused, and its whole family is revoked.
    /// Whatever it returns has not expired.
    pub fn check(&mut self, now: u64, want: Kind, token: &str) -> Result<Claims, TokenError> {
        let parts: Vec<&str> = token.split('.').collect();
        if parts.len() != 3 { return Err(TokenError::Malformed); }
        let header = decode_fields(parts[0])?;
        let payload = decode_fields(parts[1])?;
        let tag = decode(parts[2])?;
        if field(&header, "alg")? != "HS256" { return Err(TokenError::Algorithm); }
        let key = self.keys.get(field(&header, "kid")?).ok_or(TokenError::Unknown)?;
        if tag.len() != 32 { return Err(TokenError::Signature); }
        if !mac_ok(key, &format!("{}.{}", parts[0], parts[1]), &tag) { return Err(TokenError::Signature); }

        let kind = match field(&payload, "typ")? {
            "access" => Kind::Access,
            "refresh" => Kind::Refresh,
            _ => return Err(TokenError::Malformed),
        };
        let sub = field(&payload, "sub")?.to_string();
        let fam = field(&payload, "fam")?.to_string();
        let aud = field(&payload, "aud")?;
        let iat = number(field(&payload, "iat")?)?;
        let exp = number(field(&payload, "exp")?)?;
        let id = match kind {
            Kind::Refresh => Some(field(&payload, "id")?.to_string()),
            Kind::Access => None,
        };
        if iat > exp { return Err(TokenError::Malformed); }
        if key.retired_at.is_some_and(|at| iat >= at) { return Err(TokenError::Unknown); }
        if exp <= now { return Err(TokenError::Expired); }
        if kind != want { return Err(TokenError::Type); }
        if aud != self.service { return Err(TokenError::Audience); }
        if self.revoked.contains(&fam) { return Err(TokenError::Revoked); }
        if self.logouts.get(&sub).is_some_and(|&at| iat <= at) { return Err(TokenError::Revoked); }
        if let Some(id) = id {
            if self.used.contains(&(fam.clone(), id.clone())) {
                self.revoked.insert(fam);
                return Err(TokenError::Reused);
            }
            self.used.insert((fam.clone(), id));
        }
        Ok(Claims { sub, fam })
    }
}
