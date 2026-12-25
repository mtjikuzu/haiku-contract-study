//! What the checker remembers and what it accepts: keys by KID, retirement, the service's audience,
//! token types, logouts, and refresh token families.
use crate::contract::{mac_ok, Key, TokenError};
use crate::{decode, decode_fields, field, number};
use std::collections::{HashMap, HashSet};

/// Why a token or a refresh was refused. Printed as `err REASON`.
#[derive(Debug)]
pub enum Refusal {
    Token(TokenError),
    Audience,
    Type,
    Revoked,
    Reused,
}

impl From<TokenError> for Refusal {
    fn from(e: TokenError) -> Refusal { Refusal::Token(e) }
}

impl Refusal {
    pub fn reason(&self) -> &'static str {
        match self {
            Refusal::Token(TokenError::Malformed) => "malformed",
            Refusal::Token(TokenError::Algorithm) => "algorithm",
            Refusal::Token(TokenError::Signature) => "signature",
            Refusal::Token(TokenError::Expired) => "expired",
            Refusal::Token(TokenError::Early) => "early",
            Refusal::Token(TokenError::Unknown) => "unknown",
            Refusal::Audience => "audience",
            Refusal::Type => "type",
            Refusal::Revoked => "revoked",
            Refusal::Reused => "reused",
        }
    }
}

/// The `typ` of a token.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind { Access, Refresh }

/// What a good token says about its login.
pub struct Verified { pub sub: String, pub fam: String }

struct KeyState { key: Key, retired_at: Option<u64> }

pub struct Checker {
    keys: HashMap<String, KeyState>,
    service: String,
    /// Per subject: tokens issued at or before this time are revoked.
    logouts: HashMap<String, u64>,
    /// Families in which a refresh token was reused. Every token of such a family is revoked.
    revoked: HashSet<String>,
    /// Refresh tokens already used, as (family, id).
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

    /// Set a key's secret. This replaces the secret and lifts any retirement.
    pub fn set_key(&mut self, kid: &str, key: Key) {
        self.keys.insert(kid.to_string(), KeyState { key, retired_at: None });
    }

    /// Tokens that key signed with `iat` at or after `at` stop working. Retiring again moves `at`.
    /// A KID we do not have is left alone.
    pub fn retire(&mut self, kid: &str, at: u64) {
        if let Some(k) = self.keys.get_mut(kid) { k.retired_at = Some(at); }
    }

    pub fn set_service(&mut self, name: &str) { self.service = name.to_string(); }

    /// Revoke the subject's tokens issued at or before `now`. A later logout keeps the later time.
    pub fn logout(&mut self, now: u64, sub: &str) {
        let t = self.logouts.entry(sub.to_string()).or_insert(0);
        *t = (*t).max(now);
    }

    /// Check a token of the wanted kind at time `now`. A good refresh token is used up; a refused one is not.
    pub fn verify(&mut self, now: u64, token: &str, want: Kind) -> Result<Verified, Refusal> {
        let parts: Vec<&str> = token.split('.').collect();
        if parts.len() != 3 { return Err(TokenError::Malformed.into()); }
        let header = decode_fields(parts[0])?;
        let payload = decode_fields(parts[1])?;
        let tag = decode(parts[2])?;
        if field(&header, "alg")? != "HS256" { return Err(TokenError::Algorithm.into()); }

        // The key comes first: a retired key refuses tokens by their iat.
        let kid = field(&header, "kid")?;
        let iat = number(field(&payload, "iat")?)?;
        let (key, retired_at) = match self.keys.get(kid) {
            Some(k) => (k.key.clone(), k.retired_at),
            None => return Err(TokenError::Unknown.into()),
        };
        if let Some(at) = retired_at {
            if iat >= at { return Err(TokenError::Unknown.into()); }
        }
        if tag.len() != 32 || !mac_ok(&key, &format!("{}.{}", parts[0], parts[1]), &tag) {
            return Err(TokenError::Signature.into());
        }

        let sub = field(&payload, "sub")?;
        let fam = field(&payload, "fam")?;
        let aud = field(&payload, "aud")?;
        let exp = number(field(&payload, "exp")?)?;
        let kind = match field(&payload, "typ")? {
            "access" => Kind::Access,
            "refresh" => Kind::Refresh,
            _ => return Err(TokenError::Malformed.into()),
        };
        let id = if kind == Kind::Refresh { Some(field(&payload, "id")?) } else { None };
        if iat > exp { return Err(TokenError::Malformed.into()); }

        if aud != self.service { return Err(Refusal::Audience); }
        if kind != want { return Err(Refusal::Type); }
        if exp <= now { return Err(TokenError::Expired.into()); }
        if let Some(&cut) = self.logouts.get(sub) {
            if iat <= cut { return Err(Refusal::Revoked); }
        }
        if self.revoked.contains(fam) { return Err(Refusal::Revoked); }
        if let Some(id) = id {
            let slot = (fam.to_string(), id.to_string());
            if self.used.contains(&slot) {
                self.revoked.insert(fam.to_string());
                return Err(Refusal::Reused);
            }
            self.used.insert(slot);
        }
        Ok(Verified { sub: sub.to_string(), fam: fam.to_string() })
    }
}
