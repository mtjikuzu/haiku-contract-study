//! The contract of the token checker: what a key is, what a token must say, and what the checker remembers.
use crate::crypto::{ct_eq, hmac_sha256};
use crate::{decode, decode_fields, field, number};
use std::collections::{HashMap, HashSet};

#[derive(Debug, PartialEq)]
pub enum TokenError { Malformed, Algorithm, Signature, Expired, Unknown, Audience, Type, Revoked, Reused }

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Typ { Access, Refresh }

/// A signing key: at least 16 bytes.
#[derive(Clone)]
pub struct Key(String);

impl Key {
    pub fn new(s: &str) -> Option<Key> { if s.len() >= 16 { Some(Key(s.to_string())) } else { None } }
}

/// What the payload of a token with a good signature says.
pub struct Claims {
    pub sub: String,
    pub exp: u64,
    pub iat: u64,
    pub typ: Typ,
    pub aud: String,
    pub fam: String,
    /// Only refresh tokens have an id.
    pub id: Option<String>,
}

/// Whether `tag` is the HMAC-SHA256 of `data` under `key`, compared in constant time.
pub fn mac_ok(key: &Key, data: &str, tag: &[u8]) -> bool {
    assert!(tag.len() == 32, "mac_ok: a tag is 32 bytes");
    ct_eq(&hmac_sha256(key.0.as_bytes(), data.as_bytes()), tag)
}

/// Everything the checker remembers between commands.
pub struct Store {
    /// The service we are; a token for another service is refused.
    pub service: String,
    keys: HashMap<String, Key>,
    /// Key id to the time from which its tokens are refused.
    retired: HashMap<String, u64>,
    /// Subject to the time up to which its tokens are refused.
    logged_out: HashMap<String, u64>,
    /// Families that a reuse has revoked, or that are otherwise revoked.
    revoked: HashSet<String>,
    /// (family, id) of every refresh token that has been used.
    used: HashSet<(String, String)>,
}

impl Store {
    pub fn new() -> Store {
        Store {
            service: "main".to_string(),
            keys: HashMap::new(),
            retired: HashMap::new(),
            logged_out: HashMap::new(),
            revoked: HashSet::new(),
            used: HashSet::new(),
        }
    }

    /// Sets a key, replacing its secret and lifting any retirement.
    pub fn set_key(&mut self, kid: &str, key: Key) {
        self.keys.insert(kid.to_string(), key);
        self.retired.remove(kid);
    }

    /// Stops a key from time `at`. False if we do not have the key.
    pub fn retire(&mut self, kid: &str, at: u64) -> bool {
        if !self.keys.contains_key(kid) { return false; }
        self.retired.insert(kid.to_string(), at);
        true
    }

    /// Ends all of a subject's logins up to time `now`. Earlier logouts stay in force.
    pub fn logout(&mut self, now: u64, sub: &str) {
        let cut = self.logged_out.entry(sub.to_string()).or_insert(now);
        *cut = (*cut).max(now);
    }

    /// Checks an access token at time `now`.
    pub fn verify(&self, now: u64, token: &str) -> Result<Claims, TokenError> {
        self.check(now, token, Typ::Access)
    }

    /// Uses a refresh token once. A second use of the same id in the same family revokes the family.
    pub fn refresh(&mut self, now: u64, token: &str) -> Result<Claims, TokenError> {
        let c = self.check(now, token, Typ::Refresh)?;
        let slot = (c.fam.clone(), c.id.clone().ok_or(TokenError::Malformed)?);
        if self.used.contains(&slot) {
            self.revoked.insert(c.fam.clone());
            return Err(TokenError::Reused);
        }
        self.used.insert(slot);
        Ok(c)
    }

    /// Checks a token `header.payload.tag` of type `want` at time `now`, without using it up.
    /// Whatever it returns has not expired and has not been revoked.
    fn check(&self, now: u64, token: &str, want: Typ) -> Result<Claims, TokenError> {
        let parts: Vec<&str> = token.split('.').collect();
        if parts.len() != 3 { return Err(TokenError::Malformed); }
        let header = decode_fields(parts[0])?;
        let payload = decode_fields(parts[1])?;
        let tag = decode(parts[2])?;
        if field(&header, "alg")? != "HS256" { return Err(TokenError::Algorithm); }
        let kid = field(&header, "kid")?;
        let claims = claims(&payload)?;
        let key = self.keys.get(kid).ok_or(TokenError::Unknown)?;
        if self.retired.get(kid).is_some_and(|at| claims.iat >= *at) { return Err(TokenError::Unknown); }
        if tag.len() != 32 || !mac_ok(key, &format!("{}.{}", parts[0], parts[1]), &tag) {
            return Err(TokenError::Signature);
        }
        if claims.typ != want { return Err(TokenError::Type); }
        if claims.aud != self.service { return Err(TokenError::Audience); }
        if claims.exp <= now { return Err(TokenError::Expired); }
        if self.revoked.contains(&claims.fam) { return Err(TokenError::Revoked); }
        if self.logged_out.get(&claims.sub).is_some_and(|cut| claims.iat <= *cut) { return Err(TokenError::Revoked); }
        assert!(claims.exp > now, "check: must not return an expired token");
        Ok(claims)
    }
}

/// The payload fields every token has, and the id that refresh tokens add.
fn claims(p: &HashMap<String, String>) -> Result<Claims, TokenError> {
    let typ = match field(p, "typ")? {
        "access" => Typ::Access,
        "refresh" => Typ::Refresh,
        _ => return Err(TokenError::Malformed),
    };
    let exp = number(field(p, "exp")?)?;
    let iat = number(field(p, "iat")?)?;
    if iat > exp { return Err(TokenError::Malformed); }
    let id = if typ == Typ::Refresh { Some(field(p, "id")?.to_string()) } else { None };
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
