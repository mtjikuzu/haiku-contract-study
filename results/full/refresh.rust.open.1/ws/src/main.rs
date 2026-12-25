//! The token checker's command loop: one command per stdin line, one reply per question.
mod contract;
mod crypto;

use contract::{authenticate, valid_secret, Claims, Key, TokenError, Typ};
use std::collections::{HashMap, HashSet};
use std::io::Read;

fn reason(e: TokenError) -> &'static str {
    match e {
        TokenError::Malformed => "malformed",
        TokenError::Algorithm => "algorithm",
        TokenError::Signature => "signature",
        TokenError::Unknown => "unknown",
        TokenError::Expired => "expired",
        TokenError::Type => "type",
        TokenError::Audience => "audience",
        TokenError::Revoked => "revoked",
        TokenError::Reused => "reused",
    }
}

/// Unpadded base64url to bytes.
pub fn decode(s: &str) -> Result<Vec<u8>, TokenError> {
    crypto::base64url_decode(s).ok_or(TokenError::Malformed)
}

/// `a=1;b=2` in base64url, as a map. A name that appears twice is malformed.
pub fn decode_fields(s: &str) -> Result<HashMap<String, String>, TokenError> {
    let text = String::from_utf8(decode(s)?).map_err(|_| TokenError::Malformed)?;
    let mut m = HashMap::new();
    for part in text.split(';') {
        let kv: Vec<&str> = part.split('=').collect();
        if kv.len() != 2 || m.contains_key(kv[0]) { return Err(TokenError::Malformed); }
        m.insert(kv[0].to_string(), kv[1].to_string());
    }
    Ok(m)
}

pub fn field<'a>(m: &'a HashMap<String, String>, name: &str) -> Result<&'a str, TokenError> {
    m.get(name).map(|s| s.as_str()).ok_or(TokenError::Malformed)
}

pub fn number(s: &str) -> Result<u64, TokenError> { s.parse().map_err(|_| TokenError::Malformed) }

/// Everything the checker remembers between commands.
struct State {
    keys: HashMap<String, Key>,
    service: String,
    /// Per subject: tokens issued at or before this time are revoked.
    logouts: HashMap<String, u64>,
    /// Families whose tokens are all revoked.
    revoked: HashSet<String>,
    /// (family, id) of every refresh token that has been used.
    spent: HashSet<(String, String)>,
}

impl State {
    fn new() -> State {
        State {
            keys: HashMap::new(),
            service: "main".to_string(),
            logouts: HashMap::new(),
            revoked: HashSet::new(),
            spent: HashSet::new(),
        }
    }

    /// Check a token at `now`: an access token if `refresh` is false, a refresh token if true.
    fn check(&self, refresh: bool, now: u64, token: &str) -> Result<Claims, TokenError> {
        let c = authenticate(&self.keys, token)?;
        if c.aud != self.service { return Err(TokenError::Audience); }
        if matches!(c.typ, Typ::Refresh { .. }) != refresh { return Err(TokenError::Type); }
        if c.exp <= now { return Err(TokenError::Expired); }
        if self.logouts.get(&c.sub).is_some_and(|&cut| c.iat <= cut) { return Err(TokenError::Revoked); }
        if self.revoked.contains(&c.fam) { return Err(TokenError::Revoked); }
        Ok(c)
    }

    fn verify(&self, now: u64, token: &str) -> Result<String, TokenError> {
        let c = self.check(false, now, token)?;
        Ok(format!("ok {}", c.sub))
    }

    fn refresh(&mut self, now: u64, token: &str) -> Result<String, TokenError> {
        let c = self.check(true, now, token)?;
        let Typ::Refresh { id } = &c.typ else { return Err(TokenError::Type) };
        // A refused token is not checked here, so it is not used up. A second use of an id is a copy.
        if !self.spent.insert((c.fam.clone(), id.clone())) {
            self.revoked.insert(c.fam.clone());
            return Err(TokenError::Reused);
        }
        Ok(format!("ok {} {}", c.sub, c.fam))
    }
}

/// The reply to a question: `ok ...` or `err REASON`.
fn reply(r: Result<String, TokenError>) -> String {
    match r {
        Ok(s) => s,
        Err(e) => format!("err {}", reason(e)),
    }
}

fn run(input: &str) -> String {
    let mut st = State::new();
    let mut out = String::new();
    for line in input.lines().filter(|l| !l.is_empty()) {
        let w: Vec<&str> = line.split(' ').collect();
        let answer: Option<String> = match w.as_slice() {
            ["key", kid, secret] if !kid.is_empty() && valid_secret(secret) => {
                st.keys.insert(kid.to_string(), Key::new(secret));
                None
            }
            ["retire", kid, at] => match (number(at), st.keys.get_mut(*kid)) {
                (Ok(at), Some(k)) => { k.retired_at = Some(at); None }
                (Ok(_), None) => Some("err unknown".to_string()),
                (Err(_), _) => Some("err command".to_string()),
            },
            ["logout", now, sub] => match number(now) {
                Ok(n) => {
                    st.logouts.entry(sub.to_string()).and_modify(|cut| *cut = (*cut).max(n)).or_insert(n);
                    None
                }
                Err(_) => Some("err command".to_string()),
            },
            ["service", name] => { st.service = name.to_string(); None }
            ["verify", now, token] => Some(reply(number(now).and_then(|n| st.verify(n, token)))),
            ["refresh", now, token] => Some(reply(number(now).and_then(|n| st.refresh(n, token)))),
            _ => Some("err command".to_string()),
        };
        if let Some(a) = answer {
            out.push_str(&a);
            out.push('\n');
        }
    }
    out
}

fn main() {
    let mut input = String::new();
    if std::io::stdin().read_to_string(&mut input).is_err() { std::process::exit(1); }
    print!("{}", run(&input));
}
