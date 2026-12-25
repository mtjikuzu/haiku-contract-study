//! What the checker remembers between commands, and the checks that use it.
use crate::contract::{mac_ok, Key};
use crate::token::{self, Kind, Refusal};
use std::collections::{HashMap, HashSet};

/// A token that passed every check.
pub struct Claims { pub sub: String, pub fam: String }

pub struct State {
    /// The service this checker is, for the `aud` of tokens.
    pub service: String,
    keys: HashMap<String, Key>,
    /// kid -> AT. Tokens the key signed with `iat` at or after AT are refused.
    retired: HashMap<String, u64>,
    /// subject -> the latest logout NOW. Tokens with `iat` at or before it are revoked.
    logged_out: HashMap<String, u64>,
    /// Families that a reuse has revoked.
    dead_families: HashSet<String>,
    /// (family, id) of every refresh token that has been spent.
    spent: HashSet<(String, String)>,
}

impl State {
    pub fn new() -> State {
        State {
            service: "main".to_string(),
            keys: HashMap::new(),
            retired: HashMap::new(),
            logged_out: HashMap::new(),
            dead_families: HashSet::new(),
            spent: HashSet::new(),
        }
    }

    /// Sets the secret of a key, and lifts any retirement of it.
    pub fn set_key(&mut self, kid: &str, key: Key) {
        self.retired.remove(kid);
        self.keys.insert(kid.to_string(), key);
    }

    pub fn retire(&mut self, kid: &str, at: u64) {
        self.retired.insert(kid.to_string(), at);
    }

    /// Never moves an earlier logout back: a later one only ever extends the cutoff.
    pub fn logout(&mut self, now: u64, sub: &str) {
        self.logged_out
            .entry(sub.to_string())
            .and_modify(|t| *t = (*t).max(now))
            .or_insert(now);
    }

    /// Checks a token of the wanted kind at time `now`. A refused token changes nothing.
    pub fn check(&mut self, want: Kind, now: u64, token: &str) -> Result<Claims, Refusal> {
        let t = token::parse(token)?;
        if t.alg != "HS256" { return Err(Refusal::Algorithm); }
        let key = self.keys.get(&t.kid).ok_or(Refusal::Unknown)?;
        if t.tag.len() != 32 || !mac_ok(key, &t.signed, &t.tag) { return Err(Refusal::Signature); }
        if self.retired.get(&t.kid).is_some_and(|&at| t.iat >= at) { return Err(Refusal::Unknown); }
        if t.aud != self.service { return Err(Refusal::Audience); }
        if t.kind != want { return Err(Refusal::Type); }
        if t.exp <= now { return Err(Refusal::Expired); }
        if self.logged_out.get(&t.sub).is_some_and(|&cut| t.iat <= cut) { return Err(Refusal::Revoked); }
        if self.dead_families.contains(&t.fam) { return Err(Refusal::Revoked); }
        if let Some(id) = &t.id {
            let spent = (t.fam.clone(), id.clone());
            if self.spent.contains(&spent) {
                self.dead_families.insert(t.fam.clone());
                return Err(Refusal::Reused);
            }
            self.spent.insert(spent);
        }
        Ok(Claims { sub: t.sub, fam: t.fam })
    }
}
