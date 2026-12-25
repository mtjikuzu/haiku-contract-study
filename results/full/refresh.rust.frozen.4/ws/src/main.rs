//! The token checker's command loop: one command per stdin line, one reply per question.
mod checker;
mod contract;
mod crypto;

use checker::{Checker, Kind, Refusal};
use contract::{Key, TokenError};
use std::collections::HashMap;
use std::io::Read;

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

fn err(e: Refusal) -> String { format!("err {}", e.reason()) }

/// The reply to one command, or None when the command has no reply.
fn command(c: &mut Checker, w: &[&str]) -> Option<String> {
    match w {
        ["key", kid, secret] => match Key::new(secret) {
            Some(k) => { c.set_key(kid, k); None }
            None => Some("err command".to_string()),
        },
        ["retire", kid, at] => match number(at) {
            Ok(at) => { c.retire(kid, at); None }
            Err(_) => Some("err command".to_string()),
        },
        ["service", name] => { c.set_service(name); None }
        ["logout", now, sub] => match number(now) {
            Ok(now) => { c.logout(now, sub); None }
            Err(_) => Some("err command".to_string()),
        },
        ["verify", now, token] => Some(
            number(now).map_err(|e| Refusal::from(e))
                .and_then(|now| c.verify(now, token, Kind::Access))
                .map_or_else(err, |v| format!("ok {}", v.sub)),
        ),
        ["refresh", now, token] => Some(
            number(now).map_err(|e| Refusal::from(e))
                .and_then(|now| c.verify(now, token, Kind::Refresh))
                .map_or_else(err, |v| format!("ok {} {}", v.sub, v.fam)),
        ),
        _ => Some("err command".to_string()),
    }
}

fn run(input: &str) -> String {
    let mut c = Checker::new();
    let mut out = String::new();
    for line in input.lines().filter(|l| !l.is_empty()) {
        let w: Vec<&str> = line.split(' ').collect();
        if let Some(reply) = command(&mut c, &w) {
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
