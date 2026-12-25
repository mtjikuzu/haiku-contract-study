//! The token checker's command loop: one command per stdin line, one reply per question.
mod contract;
mod crypto;

use contract::{Claims, Store, TokenError, Typ};
use std::collections::HashMap;
use std::io::Read;

fn reason(e: TokenError) -> &'static str {
    match e {
        TokenError::Malformed => "malformed",
        TokenError::Algorithm => "algorithm",
        TokenError::Signature => "signature",
        TokenError::Expired => "expired",
        TokenError::Unknown => "unknown",
        TokenError::Audience => "audience",
        TokenError::Type => "type",
        TokenError::Reused => "reused",
        TokenError::Revoked => "revoked",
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

/// The reply to one command line, or nothing for commands that do not reply.
fn answer(store: &mut Store, line: &str) -> Option<String> {
    let w: Vec<&str> = line.split(' ').collect();
    let bad = || Some("err command".to_string());
    match w.as_slice() {
        ["key", kid, secret] => if store.set_key(kid, secret) { None } else { bad() },
        ["retire", kid, at] => match number(at) {
            Ok(at) => if store.retire(kid, at) { None } else { Some("err unknown".to_string()) },
            Err(_) => bad(),
        },
        ["service", name] => { store.service = name.to_string(); None }
        ["logout", now, sub] => match number(now) {
            Ok(now) => { store.logout(sub, now); None }
            Err(_) => bad(),
        },
        ["verify", now, token] => Some(match number(now).and_then(|now| store.check(now, token, Typ::Access)) {
            Ok(c) => format!("ok {}", c.sub),
            Err(e) => format!("err {}", reason(e)),
        }),
        ["refresh", now, token] => Some(match number(now).and_then(|now| store.refresh(now, token)) {
            Ok(Claims { sub, fam, .. }) => format!("ok {} {}", sub, fam),
            Err(e) => format!("err {}", reason(e)),
        }),
        _ => bad(),
    }
}

fn run(input: &str) -> String {
    let mut store = Store::new();
    let mut out = String::new();
    for line in input.lines().filter(|l| !l.is_empty()) {
        if let Some(reply) = answer(&mut store, line) {
            out.push_str(&reply);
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
