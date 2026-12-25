//! The state and rules of the checker: keys, retirements, service name, refresh families and logouts.
use crate::contract::{mac_ok, Key, TokenError};
use crate::{decode, decode_fields, field, number};
use std::collections::{HashMap, HashSet};

/// Why a token or command is refused. `Malformed` also covers anything `TokenError` reports.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Refusal { Malformed, Algorithm, Signature, Expired, Unknown, Type, Audience, Revoked, Reused }

impl Refusal {
    pub fn name(self) -> &'static str {
        match self {
            Refusal::Malformed => "malformed",
            Refusal::Algorithm => "algorithm",
            Refusal::Signature => "signature",
            Refusal::Expired => "expired",
            Refusal::Unknown => "unknown",
            Refusal::Type => "type",
            Refusal::Audience => "audience",
            Refusal::Revoked => "revoked",
            Refusal::Reused => "reused",
        }
    }
}

impl From<TokenError> for Refusal {
    fn from(_: TokenError) -> Refusal { Refusal::Malformed }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Typ { Access, Refresh }

/// A token whose structure is sound. Its signature has not been checked yet.
pub struct Parsed {
    pub kid: String,
    pub alg_ok: bool,
    pub signed: String,
    pub tag: Vec<u8>,
    pub sub: String,
    pub typ: Typ,
    pub iat: u64,
    pub exp: u64,
    pub aud: String,
    pub fam: String,
    pub id: Option<u64>,
}

/// `header.payload.tag`, each part in unpadded base64url. Checks structure only.
pub fn parse(token: &str) -> Result<Parsed, Refusal> {
    let parts: Vec<&str> = token.split('.').collect();
    if parts.len() != 3 { return Err(Refusal::Malformed); }
    let header = decode_fields(parts[0])?;
    let payload = decode_fields(parts[1])?;
    let tag = decode(parts[2])?;
    let kid = field(&header, "kid")?.to_string();
    let alg_ok = field(&header, "alg")? == "HS256";
    let sub = field(&payload, "sub")?.to_string();
    let exp = number(field(&payload, "exp")?)?;
    let iat = number(field(&payload, "iat")?)?;
    let aud = field(&payload, "aud")?.to_string();
    let fam = field(&payload, "fam")?.to_string();
    let typ = match field(&payload, "typ")? {
        "access" => Typ::Access,
        "refresh" => Typ::Refresh,
        _ => return Err(Refusal::Malformed),
    };
    let id = match typ {
        Typ::Refresh => Some(number(field(&payload, "id")?)?),
        Typ::Access => None,
    };
    if iat > exp { return Err(Refusal::Malformed); }
    Ok(Parsed { kid, alg_ok, signed: format!("{}.{}", parts[0], parts[1]), tag, sub, typ, iat, exp, aud, fam, id })
}

struct KeyEntry { key: Key, retired_at: Option<u64> }

pub struct Checker {
    keys: HashMap<String, KeyEntry>,
    service: String,
    /// Refresh tokens already used, as (family, id).
    used: HashSet<(String, u64)>,
    revoked_families: HashSet<String>,
    /// Latest logout time per subject.
    logouts: HashMap<String, u64>,
}

impl Checker {
    pub fn new() -> Checker {
        Checker {
            keys: HashMap::new(),
            service: "main".to_string(),
            used: HashSet::new(),
            revoked_families: HashSet::new(),
            logouts: HashMap::new(),
        }
    }

    /// Set a key, replacing its secret and lifting any retirement.
    pub fn set_key(&mut self, kid: &str, key: Key) {
        self.keys.insert(kid.to_string(), KeyEntry { key, retired_at: None });
    }

    /// Stop a key for tokens issued at `at` or later. False if the key is unknown.
    pub fn retire(&mut self, kid: &str, at: u64) -> bool {
        match self.keys.get_mut(kid) {
            Some(entry) => { entry.retired_at = Some(at); true }
            None => false,
        }
    }

    pub fn set_service(&mut self, name: &str) { self.service = name.to_string(); }

    pub fn logout(&mut self, now: u64, sub: &str) {
        let latest = self.logouts.entry(sub.to_string()).or_insert(now);
        if *latest < now { *latest = now; }
    }

    /// Everything that can be wrong with a token, except that a refresh token may already be used.
    fn check(&self, now: u64, token: &str, want: Typ) -> Result<Parsed, Refusal> {
        let t = parse(token)?;
        if !t.alg_ok { return Err(Refusal::Algorithm); }
        let entry = self.keys.get(&t.kid).ok_or(Refusal::Unknown)?;
        if entry.retired_at.is_some_and(|at| t.iat >= at) { return Err(Refusal::Unknown); }
        if t.tag.len() != 32 { return Err(Refusal::Signature); }
        if !mac_ok(&entry.key, &t.signed, &t.tag) { return Err(Refusal::Signature); }
        if t.aud != self.service { return Err(Refusal::Audience); }
        if t.typ != want { return Err(Refusal::Type); }
        if t.exp <= now { return Err(Refusal::Expired); }
        if self.revoked_families.contains(&t.fam) { return Err(Refusal::Revoked); }
        if self.logouts.get(&t.sub).is_some_and(|&cut| t.iat <= cut) { return Err(Refusal::Revoked); }
        assert!(t.exp > now, "check: must not accept an expired token");
        Ok(t)
    }

    /// Subject of a valid access token.
    pub fn verify(&self, now: u64, token: &str) -> Result<String, Refusal> {
        Ok(self.check(now, token, Typ::Access)?.sub)
    }

    /// Subject and family of a valid refresh token, which is then used up.
    pub fn refresh(&mut self, now: u64, token: &str) -> Result<(String, String), Refusal> {
        let t = self.check(now, token, Typ::Refresh)?;
        let id = t.id.ok_or(Refusal::Malformed)?;
        if self.used.contains(&(t.fam.clone(), id)) {
            self.revoked_families.insert(t.fam);
            return Err(Refusal::Reused);
        }
        self.used.insert((t.fam.clone(), id));
        Ok((t.sub, t.fam))
    }
}
