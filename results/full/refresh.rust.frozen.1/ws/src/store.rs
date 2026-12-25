//! What the checker remembers between commands: keys and their retirement, the service name,
//! logouts, revoked families and spent refresh tokens. Every token check goes through here.
use crate::contract::{verify_token, Key, TokenError};
use crate::{decode_fields, field, number};
use std::collections::{HashMap, HashSet};

/// Why a token is refused: a contract error, or one of the rules kept here.
#[derive(Debug)]
pub enum Refusal { Token(TokenError), Type, Audience, Revoked, Reused }

impl From<TokenError> for Refusal {
    fn from(e: TokenError) -> Refusal { Refusal::Token(e) }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind { Access, Refresh }

/// A token that passed every check.
pub struct Good { pub sub: String, pub fam: String }

struct KeyEntry { key: Key, retired: Option<u64> }

pub struct Store {
    keys: HashMap<String, KeyEntry>,
    service: String,
    /// Subject -> the latest NOW of a logout; tokens issued at or before it are revoked.
    logouts: HashMap<String, u64>,
    revoked: HashSet<String>,
    /// (family, id) of refresh tokens already spent.
    spent: HashSet<(String, u64)>,
}

impl Store {
    pub fn new() -> Store {
        Store { keys: HashMap::new(), service: "main".to_string(), logouts: HashMap::new(), revoked: HashSet::new(), spent: HashSet::new() }
    }

    /// Sets the secret of `kid` and lifts any retirement. False if the secret is too short.
    pub fn set_key(&mut self, kid: &str, secret: &str) -> bool {
        match Key::new(secret) {
            Some(key) => { self.keys.insert(kid.to_string(), KeyEntry { key, retired: None }); true }
            None => false,
        }
    }

    /// Stops `kid` for tokens issued at `at` or later. False if there is no such key.
    pub fn retire(&mut self, kid: &str, at: u64) -> bool {
        match self.keys.get_mut(kid) {
            Some(e) => { e.retired = Some(at); true }
            None => false,
        }
    }

    pub fn set_service(&mut self, name: &str) { self.service = name.to_string(); }

    pub fn logout(&mut self, now: u64, sub: &str) {
        let c = self.logouts.entry(sub.to_string()).or_insert(now);
        *c = (*c).max(now);
    }

    /// Checks a token of kind `want` at time `now`. A refresh token that passes is spent;
    /// one that passes everything but was already spent revokes its family.
    pub fn check(&mut self, now: u64, token: &str, want: Kind) -> Result<Good, Refusal> {
        let parts: Vec<&str> = token.split('.').collect();
        if parts.len() != 3 { return Err(TokenError::Malformed.into()); }
        let header = decode_fields(parts[0])?;
        let payload = decode_fields(parts[1])?;
        let kid = field(&header, "kid")?;
        let kind = match field(&payload, "typ")? {
            "access" => Kind::Access,
            "refresh" => Kind::Refresh,
            _ => return Err(TokenError::Malformed.into()),
        };
        let sub = field(&payload, "sub")?;
        let aud = field(&payload, "aud")?;
        let fam = field(&payload, "fam")?;
        let iat = number(field(&payload, "iat")?)?;
        let exp = number(field(&payload, "exp")?)?;
        let id = if kind == Kind::Refresh { Some(number(field(&payload, "id")?)?) } else { None };
        if iat > exp { return Err(TokenError::Malformed.into()); }

        let entry = self.keys.get(kid).ok_or(TokenError::Unknown)?;
        if entry.retired.is_some_and(|at| iat >= at) { return Err(TokenError::Unknown.into()); }
        verify_token(&entry.key, now, token)?;

        if kind != want { return Err(Refusal::Type); }
        if aud != self.service { return Err(Refusal::Audience); }
        if self.logouts.get(sub).is_some_and(|&cut| iat <= cut) { return Err(Refusal::Revoked); }
        if self.revoked.contains(fam) { return Err(Refusal::Revoked); }
        if let Some(id) = id {
            let spent_key = (fam.to_string(), id);
            if self.spent.contains(&spent_key) {
                self.revoked.insert(fam.to_string());
                return Err(Refusal::Reused);
            }
            self.spent.insert(spent_key);
        }
        Ok(Good { sub: sub.to_string(), fam: fam.to_string() })
    }
}
