//! The contract of the token checker: what a key is, what a token must carry, and what the
//! store remembers between commands (retired keys, logouts, revoked and used refresh tokens).
use crate::crypto::{ct_eq, hmac_sha256};
use crate::{decode, decode_fields, field, number};
use std::collections::{HashMap, HashSet};

#[derive(Debug, PartialEq, Eq)]
pub enum TokenError { Malformed, Algorithm, Signature, Expired, Early, Unknown, Audience, Type, Revoked, Reused }

/// A signing key: at least 16 bytes.
#[derive(Clone)]
pub struct Key(String);

impl Key {
    pub fn new(s: &str) -> Option<Key> { if s.len() >= 16 { Some(Key(s.to_string())) } else { None } }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Typ { Access, Refresh }

/// What a token that passed every check promises.
pub struct Claims {
    pub sub: String,
    pub exp: u64,
    pub iat: u64,
    pub typ: Typ,
    pub aud: String,
    pub fam: String,
    pub id: Option<String>,
}

impl Claims {
    /// The payload fields every token needs, and `id` for refresh tokens. Anything else is malformed.
    fn parse(p: &HashMap<String, String>) -> Result<Claims, TokenError> {
        let typ = match field(p, "typ")? {
            "access" => Typ::Access,
            "refresh" => Typ::Refresh,
            _ => return Err(TokenError::Malformed),
        };
        let id = match typ {
            Typ::Refresh => Some(field(p, "id")?.to_string()),
            Typ::Access => None,
        };
        let exp = number(field(p, "exp")?)?;
        let iat = number(field(p, "iat")?)?;
        if iat > exp { return Err(TokenError::Malformed); }
        Ok(Claims {
            sub: field(p, "sub")?.to_string(),
            exp,
            iat,
            typ,
            aud: field(p, "aud")?.to_string(),
            fam: field(p, "fam")?.to_string(),
            id,
        })
    }
}

/// Whether `tag` is the HMAC-SHA256 of `data` under `key`, compared in constant time.
pub fn mac_ok(key: &Key, data: &str, tag: &[u8]) -> bool {
    assert!(tag.len() == 32, "mac_ok: a tag is 32 bytes");
    ct_eq(&hmac_sha256(key.0.as_bytes(), data.as_bytes()), tag)
}

/// Everything the checker remembers between commands.
pub struct Store {
    keys: HashMap<String, Key>,
    /// KID -> AT: tokens signed by that key with `iat >= AT` are refused.
    retired: HashMap<String, u64>,
    /// The service this checker speaks for; tokens must name it in `aud`.
    service: String,
    /// Subject -> NOW of the latest logout: tokens with `iat <= NOW` are revoked.
    logged_out: HashMap<String, u64>,
    /// Families whose refresh token was copied; every token of them is revoked.
    revoked_families: HashSet<String>,
    /// (family, id) of refresh tokens that have been used up.
    used: HashSet<(String, String)>,
}

impl Store {
    pub fn new() -> Store {
        Store {
            keys: HashMap::new(),
            retired: HashMap::new(),
            service: "main".to_string(),
            logged_out: HashMap::new(),
            revoked_families: HashSet::new(),
            used: HashSet::new(),
        }
    }

    /// Set the secret of `kid`, replacing any old one and lifting its retirement.
    /// Returns false, changing nothing, if the KID is empty or the secret is too short.
    pub fn set_key(&mut self, kid: &str, secret: &str) -> bool {
        if kid.is_empty() { return false; }
        match Key::new(secret) {
            Some(k) => {
                self.keys.insert(kid.to_string(), k);
                self.retired.remove(kid);
                true
            }
            None => false,
        }
    }

    /// Stop `kid` from signing tokens with `iat >= at`. Retiring again moves `at`.
    pub fn retire(&mut self, kid: &str, at: u64) -> Result<(), TokenError> {
        if !self.keys.contains_key(kid) { return Err(TokenError::Unknown); }
        self.retired.insert(kid.to_string(), at);
        Ok(())
    }

    pub fn set_service(&mut self, name: &str) { self.service = name.to_string(); }

    /// End all logins of `sub` that were issued at `now` or earlier.
    pub fn logout(&mut self, now: u64, sub: &str) {
        let e = self.logged_out.entry(sub.to_string()).or_insert(now);
        *e = (*e).max(now);
    }

    /// Check an access token at time `now`.
    pub fn verify(&self, now: u64, token: &str) -> Result<Claims, TokenError> {
        self.check(now, token, Typ::Access)
    }

    /// Check a refresh token at time `now` and use it up. A refresh token that comes back
    /// after it was used up revokes its whole family.
    pub fn refresh(&mut self, now: u64, token: &str) -> Result<Claims, TokenError> {
        let c = self.check(now, token, Typ::Refresh)?;
        let id = c.id.clone().expect("refresh claims carry an id");
        let slot = (c.fam.clone(), id);
        if self.used.contains(&slot) {
            self.revoked_families.insert(c.fam.clone());
            return Err(TokenError::Reused);
        }
        self.used.insert(slot);
        Ok(c)
    }

    /// Every check except refresh-token reuse, which only `refresh` looks at.
    fn check(&self, now: u64, token: &str, want: Typ) -> Result<Claims, TokenError> {
        let parts: Vec<&str> = token.split('.').collect();
        if parts.len() != 3 { return Err(TokenError::Malformed); }
        let header = decode_fields(parts[0])?;
        let payload = decode_fields(parts[1])?;
        let tag = decode(parts[2])?;
        if field(&header, "alg")? != "HS256" { return Err(TokenError::Algorithm); }
        let kid = field(&header, "kid")?;
        let key = self.keys.get(kid).ok_or(TokenError::Unknown)?;
        if tag.len() != 32 { return Err(TokenError::Signature); }
        if !mac_ok(key, &format!("{}.{}", parts[0], parts[1]), &tag) { return Err(TokenError::Signature); }
        let c = Claims::parse(&payload)?;
        if let Some(at) = self.retired.get(kid) {
            if c.iat >= *at { return Err(TokenError::Unknown); }
        }
        if c.aud != self.service { return Err(TokenError::Audience); }
        if c.typ != want { return Err(TokenError::Type); }
        if c.exp <= now { return Err(TokenError::Expired); }
        if let Some(&t) = self.logged_out.get(&c.sub) {
            if c.iat <= t { return Err(TokenError::Revoked); }
        }
        if self.revoked_families.contains(&c.fam) { return Err(TokenError::Revoked); }
        assert!(c.exp > now, "check: must not pass an expired token");
        Ok(c)
    }
}
