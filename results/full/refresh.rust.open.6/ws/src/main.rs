//! The token checker's command loop: one command per stdin line, one reply per question.
mod contract;
mod crypto;

use contract::{Claims, Key, Store, TokenError, Typ};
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

/// The reply to a token question: `ok SUBJECT` for an access token, `ok SUBJECT FAMILY` for a refresh.
fn answer(st: &mut Store, now: &str, token: &str, want: Typ) -> String {
    match number(now).and_then(|now| st.check(now, token, want)) {
        Ok(Claims { sub, fam }) => match want {
            Typ::Access => format!("ok {sub}"),
            Typ::Refresh => format!("ok {sub} {fam}"),
        },
        Err(e) => format!("err {}", reason(e)),
    }
}

/// The reply to one line, or None for a command that has no reply.
fn step(st: &mut Store, line: &str) -> Option<String> {
    let w: Vec<&str> = line.split(' ').collect();
    let command_error = || Some("err command".to_string());
    match w.as_slice() {
        ["key", kid, secret] => match Key::new(secret) {
            Some(key) if !kid.is_empty() => { st.set_key(kid, key); None }
            _ => command_error(),
        },
        ["retire", kid, at] => match number(at) {
            Ok(at) if !kid.is_empty() => { st.retire(kid, at); None }
            _ => command_error(),
        },
        ["logout", now, sub] => match number(now) {
            Ok(now) => { st.logout(now, sub); None }
            Err(_) => command_error(),
        },
        ["service", name] if !name.is_empty() => { st.service = name.to_string(); None }
        ["verify", now, token] => Some(answer(st, now, token, Typ::Access)),
        ["refresh", now, token] => Some(answer(st, now, token, Typ::Refresh)),
        _ => command_error(),
    }
}

fn run(input: &str) -> String {
    let mut st = Store::new();
    let mut out = String::new();
    for line in input.lines().filter(|l| !l.is_empty()) {
        if let Some(reply) = step(&mut st, line) {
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
