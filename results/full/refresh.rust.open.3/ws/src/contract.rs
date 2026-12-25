//! The contract of the token checker: what a key is, what a token must carry, and what the
//! checker remembers between commands (keys, retirements, service, logouts, refresh use).
use crate::crypto::{ct_eq, hmac_sha256};
use crate::{decode, decode_fields, field, number};
use std::collections::{HashMap, HashSet};

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum TokenError { Malformed, Algorithm, Signature, Expired, Unknown, Audience, Type, Reused, Revoked }

/// A signing secret: at least 16 bytes.
#[derive(Clone)]
pub struct Key(String);

impl Key {
    pub fn new(s: &str) -> Option<Key> { if s.len() >= 16 { Some(Key(s.to_string())) } else { None } }
}

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Typ { Access, Refresh }

pub struct Claims {
    pub typ: Typ,
    pub sub: String,
    pub exp: u64,
    pub iat: u64,
    pub aud: String,
    pub fam: String,
    /// Only refresh tokens carry an id.
    pub id: Option<String>,
}

struct KeyEntry {
    key: Key,
    /// Tokens signed by this key with `iat` at or after this time are unknown.
    retired_at: Option<u64>,
}

/// Everything the checker remembers between commands.
pub struct Store {
    pub service: String,
    keys: HashMap<String, KeyEntry>,
    /// Per subject: tokens issued at or before this time are revoked.
    logouts: HashMap<String, u64>,
    /// Families whose tokens are all revoked.
    revoked: HashSet<String>,
    /// (family, id) of every refresh token that has been used.
    used: HashSet<(String, String)>,
}

/// Whether `tag` is the HMAC-SHA256 of `data` under `key`, compared in constant time.
pub fn mac_ok(key: &Key, data: &str, tag: &[u8]) -> bool {
    assert!(tag.len() == 32, "mac_ok: a tag is 32 bytes");
    ct_eq(&hmac_sha256(key.0.as_bytes(), data.as_bytes()), tag)
}

/// The payload fields every token must have, with the id that only refresh tokens carry.
fn read_claims(p: &HashMap<String, String>) -> Result<Claims, TokenError> {
    let typ = match field(p, "typ")? {
        "access" => Typ::Access,
        "refresh" => Typ::Refresh,
        _ => return Err(TokenError::Malformed),
    };
    let sub = field(p, "sub")?.to_string();
    let exp = number(field(p, "exp")?)?;
    let iat = number(field(p, "iat")?)?;
    let aud = field(p, "aud")?.to_string();
    let fam = field(p, "fam")?.to_string();
    let id = match typ {
        Typ::Refresh => Some(field(p, "id")?.to_string()),
        Typ::Access => None,
    };
    if iat > exp { return Err(TokenError::Malformed); }
    Ok(Claims { typ, sub, exp, iat, aud, fam, id })
}

impl Store {
    pub fn new() -> Store {
        Store {
            service: "main".to_string(),
            keys: HashMap::new(),
            logouts: HashMap::new(),
            revoked: HashSet::new(),
            used: HashSet::new(),
        }
    }

    /// Sets or replaces a key and lifts its retirement. False if the secret is too short.
    pub fn set_key(&mut self, kid: &str, secret: &str) -> bool {
        match Key::new(secret) {
            Some(key) => {
                self.keys.insert(kid.to_string(), KeyEntry { key, retired_at: None });
                true
            }
            None => false,
        }
    }

    /// Retires a key from time `at`. Retiring again moves the time. False if we have no such key.
    pub fn retire(&mut self, kid: &str, at: u64) -> bool {
        match self.keys.get_mut(kid) {
            Some(entry) => { entry.retired_at = Some(at); true }
            None => false,
        }
    }

    /// Ends all of a subject's logins as of `now`. A later logout never lets an earlier one back in.
    pub fn logout(&mut self, sub: &str, now: u64) {
        let t = self.logouts.entry(sub.to_string()).or_insert(0);
        *t = (*t).max(now);
    }

    /// Checks a token of type `want` at time `now`. Whatever it returns has not expired.
    pub fn check(&self, now: u64, token: &str, want: Typ) -> Result<Claims, TokenError> {
        let parts: Vec<&str> = token.split('.').collect();
        if parts.len() != 3 { return Err(TokenError::Malformed); }
        let header = decode_fields(parts[0])?;
        let payload = decode_fields(parts[1])?;
        let tag = decode(parts[2])?;
        let alg = field(&header, "alg")?;
        let kid = field(&header, "kid")?;
        let claims = read_claims(&payload)?;
        if alg != "HS256" { return Err(TokenError::Algorithm); }
        let entry = self.keys.get(kid).ok_or(TokenError::Unknown)?;
        if let Some(at) = entry.retired_at {
            if claims.iat >= at { return Err(TokenError::Unknown); }
        }
        if tag.len() != 32 { return Err(TokenError::Signature); }
        if !mac_ok(&entry.key, &format!("{}.{}", parts[0], parts[1]), &tag) {
            return Err(TokenError::Signature);
        }
        if claims.typ != want { return Err(TokenError::Type); }
        if claims.aud != self.service { return Err(TokenError::Audience); }
        if claims.exp <= now { return Err(TokenError::Expired); }
        if let Some(&t) = self.logouts.get(&claims.sub) {
            if claims.iat <= t { return Err(TokenError::Revoked); }
        }
        if self.revoked.contains(&claims.fam) { return Err(TokenError::Revoked); }
        assert!(claims.exp > now, "check: must not return an expired token");
        Ok(claims)
    }

    /// Spends a refresh token. A token whose id was already spent in its family revokes the family.
    pub fn refresh(&mut self, now: u64, token: &str) -> Result<Claims, TokenError> {
        let claims = self.check(now, token, Typ::Refresh)?;
        let id = claims.id.clone().ok_or(TokenError::Malformed)?;
        let slot = (claims.fam.clone(), id);
        if self.used.contains(&slot) {
            self.revoked.insert(claims.fam.clone());
            return Err(TokenError::Reused);
        }
        self.used.insert(slot);
        Ok(claims)
    }
}
