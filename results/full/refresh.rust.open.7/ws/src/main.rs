//! The token checker's command loop: one command per stdin line, one reply per question.
mod contract;
mod crypto;

use contract::{Key, Store, TokenError};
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

/// The reply to one command, or None for a command that has no reply.
fn step(store: &mut Store, w: &[&str]) -> Option<String> {
    let err = |e: TokenError| Some(format!("err {}", reason(e)));
    match w {
        ["key", kid, secret] => match Key::new(secret) {
            Some(k) => { store.set_key(kid, k); None }
            None => Some("err command".to_string()),
        },
        ["service", name] => { store.service = name.to_string(); None }
        ["retire", kid, at] => match number(at) {
            Ok(at) if store.retire(kid, at) => None,
            Ok(_) => Some("err unknown".to_string()),
            Err(_) => Some("err command".to_string()),
        },
        ["logout", now, sub] => match number(now) {
            Ok(now) => { store.logout(now, sub); None }
            Err(_) => Some("err command".to_string()),
        },
        ["verify", now, token] => match number(now).and_then(|now| store.verify(now, token)) {
            Ok(c) => Some(format!("ok {}", c.sub)),
            Err(e) => err(e),
        },
        ["refresh", now, token] => match number(now).and_then(|now| store.refresh(now, token)) {
            Ok(c) => Some(format!("ok {} {}", c.sub, c.fam)),
            Err(e) => err(e),
        },
        _ => Some("err command".to_string()),
    }
}

fn run(input: &str) -> String {
    let mut store = Store::new();
    let mut out = String::new();
    for line in input.lines().filter(|l| !l.is_empty()) {
        let w: Vec<&str> = line.split(' ').collect();
        if let Some(reply) = step(&mut store, &w) {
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
