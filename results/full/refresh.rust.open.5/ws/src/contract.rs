//! The contract of the token checker: what a key is, what a token is, and what a checked token promises.
use crate::crypto::{ct_eq, hmac_sha256};
use crate::{decode, decode_fields, field, number};
use std::collections::{HashMap, HashSet};

#[derive(Debug)]
pub enum TokenError { Malformed, Algorithm, Unknown, Signature, Expired, Type, Audience, Revoked, Reused }

/// A signing key: at least 16 bytes.
#[derive(Clone)]
pub struct Key(String);

impl Key {
    pub fn new(s: &str) -> Option<Key> { if s.len() >= 16 { Some(Key(s.to_string())) } else { None } }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Typ { Access, Refresh }

/// A token whose structure is sound. Its signature has not been checked yet.
pub struct Token {
    pub kid: String,
    pub typ: Typ,
    pub sub: String,
    pub iat: u64,
    pub exp: u64,
    pub aud: String,
    pub fam: String,
    /// Only refresh tokens have one.
    pub id: Option<String>,
    signed: String,
    tag: Vec<u8>,
}

/// Whether `tag` is the HMAC-SHA256 of `data` under `key`, compared in constant time.
pub fn mac_ok(key: &Key, data: &str, tag: &[u8]) -> bool {
    assert!(tag.len() == 32, "mac_ok: a tag is 32 bytes");
    ct_eq(&hmac_sha256(key.0.as_bytes(), data.as_bytes()), tag)
}

/// Split `header.payload.tag` and check its structure. Does not check the signature.
fn parse(token: &str) -> Result<Token, TokenError> {
    let parts: Vec<&str> = token.split('.').collect();
    if parts.len() != 3 { return Err(TokenError::Malformed); }
    let header = decode_fields(parts[0])?;
    let payload = decode_fields(parts[1])?;
    let tag = decode(parts[2])?;
    if field(&header, "alg")? != "HS256" { return Err(TokenError::Algorithm); }
    let kid = field(&header, "kid")?.to_string();
    let typ = match field(&payload, "typ")? {
        "access" => Typ::Access,
        "refresh" => Typ::Refresh,
        _ => return Err(TokenError::Malformed),
    };
    let iat = number(field(&payload, "iat")?)?;
    let exp = number(field(&payload, "exp")?)?;
    if iat > exp { return Err(TokenError::Malformed); }
    let sub = field(&payload, "sub")?.to_string();
    let aud = field(&payload, "aud")?.to_string();
    let fam = field(&payload, "fam")?.to_string();
    let id = match typ {
        Typ::Refresh => Some(field(&payload, "id")?.to_string()),
        Typ::Access => None,
    };
    Ok(Token { kid, typ, sub, iat, exp, aud, fam, id, signed: format!("{}.{}", parts[0], parts[1]), tag })
}

/// Everything the checker remembers between commands.
pub struct Store {
    keys: HashMap<String, Key>,
    /// KID to the `iat` from which its tokens are refused.
    retired: HashMap<String, u64>,
    service: String,
    /// Subject to the `NOW` of its latest logout.
    logouts: HashMap<String, u64>,
    /// Families that a reuse has revoked.
    revoked: HashSet<String>,
    /// (family, id) of every refresh token that has been used.
    used: HashSet<(String, String)>,
}

impl Store {
    pub fn new() -> Store {
        Store {
            keys: HashMap::new(),
            retired: HashMap::new(),
            service: "main".to_string(),
            logouts: HashMap::new(),
            revoked: HashSet::new(),
            used: HashSet::new(),
        }
    }

    /// Sets the secret of `kid`, replacing any earlier one and lifting its retirement.
    pub fn set_key(&mut self, kid: &str, key: Key) {
        self.keys.insert(kid.to_string(), key);
        self.retired.remove(kid);
    }

    /// Refuses tokens that `kid` signed with an `iat` of `at` or later. Retiring again moves `at`.
    pub fn retire(&mut self, kid: &str, at: u64) {
        self.retired.insert(kid.to_string(), at);
    }

    pub fn set_service(&mut self, name: &str) {
        self.service = name.to_string();
    }

    /// Refuses the subject's tokens with an `iat` of `now` or earlier. A later logout never undoes an earlier one.
    pub fn logout(&mut self, now: u64, sub: &str) {
        let at = self.logouts.entry(sub.to_string()).or_insert(now);
        *at = (*at).max(now);
    }

    fn key_for(&self, kid: &str, iat: u64) -> Result<&Key, TokenError> {
        let key = self.keys.get(kid).ok_or(TokenError::Unknown)?;
        match self.retired.get(kid) {
            Some(&at) if iat >= at => Err(TokenError::Unknown),
            _ => Ok(key),
        }
    }

    /// Checks a token of type `want` at time `now`. A refused token changes nothing.
    /// Whatever it returns is a token that has not expired, is for this service and is not revoked.
    /// A good refresh token is used up.
    pub fn accept(&mut self, now: u64, token: &str, want: Typ) -> Result<Token, TokenError> {
        let t = parse(token)?;
        if t.tag.len() != 32 { return Err(TokenError::Signature); }
        let signed = {
            let key = self.key_for(&t.kid, t.iat)?;
            mac_ok(key, &t.signed, &t.tag)
        };
        if !signed { return Err(TokenError::Signature); }
        if t.exp <= now { return Err(TokenError::Expired); }
        if t.typ != want { return Err(TokenError::Type); }
        if t.aud != self.service { return Err(TokenError::Audience); }
        let logged_out = self.logouts.get(&t.sub).is_some_and(|&at| t.iat <= at);
        if logged_out || self.revoked.contains(&t.fam) { return Err(TokenError::Revoked); }
        if let Some(id) = &t.id {
            let used = (t.fam.clone(), id.clone());
            if self.used.contains(&used) {
                self.revoked.insert(t.fam.clone());
                return Err(TokenError::Reused);
            }
            self.used.insert(used);
        }
        assert!(t.exp > now, "accept: must not return an expired token");
        Ok(t)
    }
}
