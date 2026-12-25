//! The rules for keys, tokens and logins, and the state that the commands change.
//! `contract.rs` says what a key is and what `mac_ok` proves; the rest is here.
use crate::contract::{mac_ok, Key, TokenError};
use crate::{decode, decode_fields, field, number};
use std::collections::{HashMap, HashSet};

/// Why a token or a command is refused. The reply is `err` and this text.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Refusal {
    Malformed,
    Algorithm,
    Unknown,
    Signature,
    Audience,
    Type,
    Expired,
    Revoked,
    Reused,
}

impl Refusal {
    pub fn text(self) -> &'static str {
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

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Typ {
    Access,
    Refresh,
}

/// A token whose signature is good and whose payload has every field it needs.
/// `id` is empty for an access token.
struct Signed {
    sub: String,
    fam: String,
    aud: String,
    typ: Typ,
    iat: u64,
    exp: u64,
    id: String,
}

fn bad(_: TokenError) -> Refusal {
    Refusal::Malformed
}

/// A name that can be written in a header or a payload: not empty, no `;` and no `=`.
pub fn plain(s: &str) -> bool {
    !s.is_empty() && !s.contains(';') && !s.contains('=')
}

pub struct State {
    service: String,
    /// Each key, and the `iat` from which its tokens are refused, if it is retired.
    keys: HashMap<String, (Key, Option<u64>)>,
    /// Per subject: tokens issued at or before this time are revoked.
    logouts: HashMap<String, u64>,
    /// (family, id) of each refresh token that has been used.
    used: HashSet<(String, String)>,
    /// Families that a reuse has revoked.
    revoked: HashSet<String>,
}

impl State {
    pub fn new() -> State {
        State {
            service: "main".to_string(),
            keys: HashMap::new(),
            logouts: HashMap::new(),
            used: HashSet::new(),
            revoked: HashSet::new(),
        }
    }

    /// `key KID SECRET`. Replaces the secret and lifts any retirement. False if the input is not usable.
    pub fn set_key(&mut self, kid: &str, secret: &str) -> bool {
        match (plain(kid), Key::new(secret)) {
            (true, Some(k)) => {
                self.keys.insert(kid.to_string(), (k, None));
                true
            }
            _ => false,
        }
    }

    /// `retire KID AT`. For a key we do not have there is nothing to record: a later `key` lifts it anyway.
    pub fn retire(&mut self, kid: &str, at: u64) {
        if let Some(entry) = self.keys.get_mut(kid) {
            entry.1 = Some(at);
        }
    }

    /// `service NAME`. False if the name is not usable.
    pub fn set_service(&mut self, name: &str) -> bool {
        if plain(name) {
            self.service = name.to_string();
            true
        } else {
            false
        }
    }

    /// `logout NOW SUBJECT`. A later logout moves the time; an earlier one does not undo it. False if unusable.
    pub fn logout(&mut self, now: u64, sub: &str) -> bool {
        if !plain(sub) {
            return false;
        }
        let at = self.logouts.entry(sub.to_string()).or_insert(now);
        *at = (*at).max(now);
        true
    }

    /// `verify NOW TOKEN`: an access token that is good at `now`. Returns its subject.
    pub fn verify(&self, now: u64, token: &str) -> Result<String, Refusal> {
        let c = self.authenticate(token)?;
        self.live(&c, now, Typ::Access)?;
        Ok(c.sub)
    }

    /// `refresh NOW TOKEN`: a refresh token that is good at `now`, used up by this call.
    /// Returns its subject and family.
    pub fn refresh(&mut self, now: u64, token: &str) -> Result<(String, String), Refusal> {
        let c = self.authenticate(token)?;
        self.live(&c, now, Typ::Refresh)?;
        let key = (c.fam.clone(), c.id.clone());
        if self.used.contains(&key) {
            self.revoked.insert(c.fam.clone());
            return Err(Refusal::Reused);
        }
        self.used.insert(key);
        Ok((c.sub, c.fam))
    }

    /// Everything that depends on the key, the signature and the payload, but not on the time or the service.
    fn authenticate(&self, token: &str) -> Result<Signed, Refusal> {
        let parts: Vec<&str> = token.split('.').collect();
        if parts.len() != 3 {
            return Err(Refusal::Malformed);
        }
        let header = decode_fields(parts[0]).map_err(bad)?;
        let payload = decode_fields(parts[1]).map_err(bad)?;
        let tag = decode(parts[2]).map_err(bad)?;
        if field(&header, "alg").map_err(bad)? != "HS256" {
            return Err(Refusal::Algorithm);
        }
        let kid = field(&header, "kid").map_err(bad)?;
        let (key, retired) = self.keys.get(kid).ok_or(Refusal::Unknown)?;
        let iat = number(field(&payload, "iat").map_err(bad)?).map_err(bad)?;
        if let Some(at) = *retired {
            if iat >= at {
                return Err(Refusal::Unknown);
            }
        }
        let signed = format!("{}.{}", parts[0], parts[1]);
        if tag.len() != 32 || !mac_ok(key, &signed, &tag) {
            return Err(Refusal::Signature);
        }
        let sub = field(&payload, "sub").map_err(bad)?.to_string();
        let fam = field(&payload, "fam").map_err(bad)?.to_string();
        let aud = field(&payload, "aud").map_err(bad)?.to_string();
        let exp = number(field(&payload, "exp").map_err(bad)?).map_err(bad)?;
        let (typ, id) = match field(&payload, "typ").map_err(bad)? {
            "access" => (Typ::Access, String::new()),
            "refresh" => (Typ::Refresh, field(&payload, "id").map_err(bad)?.to_string()),
            _ => return Err(Refusal::Malformed),
        };
        if iat > exp {
            return Err(Refusal::Malformed);
        }
        Ok(Signed { sub, fam, aud, typ, iat, exp, id })
    }

    /// The checks that apply once a token is authentic, in the order they are reported.
    fn live(&self, c: &Signed, now: u64, want: Typ) -> Result<(), Refusal> {
        if c.aud != self.service {
            return Err(Refusal::Audience);
        }
        if c.typ != want {
            return Err(Refusal::Type);
        }
        if c.exp <= now {
            return Err(Refusal::Expired);
        }
        if self.logouts.get(&c.sub).is_some_and(|&at| c.iat <= at) {
            return Err(Refusal::Revoked);
        }
        if self.revoked.contains(&c.fam) {
            return Err(Refusal::Revoked);
        }
        Ok(())
    }
}
