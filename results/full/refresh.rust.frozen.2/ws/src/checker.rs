//! The checker's state (keys, service, logouts, families, spent refresh tokens) and the rules
//! that decide whether a token is accepted.
use crate::contract::{mac_ok, Key, TokenError};
use crate::{decode, decode_fields, field, number};
use std::collections::{HashMap, HashSet};

/// Why a token or command was refused. Each variant is one reply word after `err`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal { Malformed, Algorithm, Unknown, Signature, Audience, Type, Expired, Revoked, Reused }

impl Refusal {
    pub fn name(self) -> &'static str {
        match self {
            Refusal::Malformed => "malformed",
            Refusal::Algorithm => "algorithm",
            Refusal::Unknown => "unknown",
            Refusal::Signature => "signature",
            Refusal::Audience => "audience",
            Refusal::Type => "type",
            Refusal::Expired => "expired",
            Refusal::Revoked => "revoked",
            Refusal::Reused => "reused",
        }
    }
}

impl From<TokenError> for Refusal {
    fn from(e: TokenError) -> Refusal {
        match e {
            TokenError::Algorithm => Refusal::Algorithm,
            TokenError::Signature => Refusal::Signature,
            TokenError::Expired => Refusal::Expired,
            TokenError::Unknown => Refusal::Unknown,
            TokenError::Malformed | TokenError::Early => Refusal::Malformed,
        }
    }
}

/// The two kinds of token: `typ=access` and `typ=refresh`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind { Access, Refresh }

/// A token that was accepted: its subject and its login (family).
pub struct Accepted { pub sub: String, pub fam: String }

struct KeyEntry { key: Key, retired_at: Option<u64> }

/// Everything a token is checked against, parsed out of `header.payload.tag`.
struct Parsed {
    signed: String,
    tag: Vec<u8>,
    kid: String,
    kind: Kind,
    sub: String,
    fam: String,
    aud: String,
    iat: u64,
    exp: u64,
    id: Option<String>,
}

pub struct Checker {
    service: String,
    keys: HashMap<String, KeyEntry>,
    /// Latest logout time per subject: tokens of the subject issued at or before it are revoked.
    logouts: HashMap<String, u64>,
    /// Families that were revoked after a reused refresh token.
    revoked: HashSet<String>,
    /// (family, id) of refresh tokens that have been spent.
    spent: HashSet<(String, String)>,
}

impl Checker {
    pub fn new() -> Checker {
        Checker {
            service: "main".to_string(),
            keys: HashMap::new(),
            logouts: HashMap::new(),
            revoked: HashSet::new(),
            spent: HashSet::new(),
        }
    }

    pub fn set_service(&mut self, name: &str) { self.service = name.to_string(); }

    /// Sets the secret of `kid` and lifts any retirement. Returns false, changing nothing, if the
    /// secret is too short.
    pub fn set_key(&mut self, kid: &str, secret: &str) -> bool {
        match Key::new(secret) {
            Some(key) => {
                self.keys.insert(kid.to_string(), KeyEntry { key, retired_at: None });
                true
            }
            None => false,
        }
    }

    /// Stops `kid` for tokens issued at `at` or later. Retiring again moves `at`.
    pub fn retire(&mut self, kid: &str, at: u64) -> Result<(), Refusal> {
        let entry = self.keys.get_mut(kid).ok_or(Refusal::Unknown)?;
        entry.retired_at = Some(at);
        Ok(())
    }

    /// Revokes the subject's tokens issued at or before `now`. An earlier logout never undoes a later one.
    pub fn logout(&mut self, now: u64, subject: &str) {
        let cut = self.logouts.entry(subject.to_string()).or_insert(0);
        *cut = (*cut).max(now);
    }

    /// Accepts a token of kind `want` at time `now`. A refresh token is spent when accepted; a
    /// refused token is not.
    pub fn accept(&mut self, now: u64, token: &str, want: Kind) -> Result<Accepted, Refusal> {
        let p = parse(token)?;
        let entry = self.keys.get(&p.kid).ok_or(Refusal::Unknown)?;
        if entry.retired_at.is_some_and(|at| p.iat >= at) { return Err(Refusal::Unknown); }
        if p.tag.len() != 32 || !mac_ok(&entry.key, &p.signed, &p.tag) { return Err(Refusal::Signature); }
        if p.aud != self.service { return Err(Refusal::Audience); }
        if p.kind != want { return Err(Refusal::Type); }
        if p.exp <= now { return Err(Refusal::Expired); }
        if self.logouts.get(&p.sub).is_some_and(|&cut| p.iat <= cut) { return Err(Refusal::Revoked); }
        if self.revoked.contains(&p.fam) { return Err(Refusal::Revoked); }
        if let Some(id) = &p.id {
            let spent = (p.fam.clone(), id.clone());
            if self.spent.contains(&spent) {
                self.revoked.insert(p.fam.clone());
                return Err(Refusal::Reused);
            }
            self.spent.insert(spent);
        }
        Ok(Accepted { sub: p.sub, fam: p.fam })
    }
}

/// Splits and decodes a token. Everything wrong with the structure is `malformed`; the algorithm
/// is checked here too, before any key is looked up.
fn parse(token: &str) -> Result<Parsed, Refusal> {
    let parts: Vec<&str> = token.split('.').collect();
    if parts.len() != 3 { return Err(Refusal::Malformed); }
    let header = decode_fields(parts[0])?;
    let payload = decode_fields(parts[1])?;
    let tag = decode(parts[2])?;
    let alg = field(&header, "alg")?;
    let kid = field(&header, "kid")?;
    let kind = match field(&payload, "typ")? {
        "access" => Kind::Access,
        "refresh" => Kind::Refresh,
        _ => return Err(Refusal::Malformed),
    };
    let sub = field(&payload, "sub")?.to_string();
    let fam = field(&payload, "fam")?.to_string();
    let aud = field(&payload, "aud")?.to_string();
    let iat = number(field(&payload, "iat")?)?;
    let exp = number(field(&payload, "exp")?)?;
    if iat > exp { return Err(Refusal::Malformed); }
    let id = match kind {
        Kind::Refresh => Some(field(&payload, "id")?.to_string()),
        Kind::Access => None,
    };
    if alg != "HS256" { return Err(Refusal::Algorithm); }
    Ok(Parsed {
        signed: format!("{}.{}", parts[0], parts[1]),
        tag,
        kid: kid.to_string(),
        kind,
        sub,
        fam,
        aud,
        iat,
        exp,
        id,
    })
}
