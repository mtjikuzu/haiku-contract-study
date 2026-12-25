//! The token checker's command loop: one command per stdin line, one reply per question.
mod checker;
mod contract;
mod crypto;

use checker::{Checker, Kind, Refusal};
use std::collections::HashMap;
use std::io::Read;

/// Unpadded base64url to bytes.
pub fn decode(s: &str) -> Result<Vec<u8>, contract::TokenError> {
    crypto::base64url_decode(s).ok_or(contract::TokenError::Malformed)
}

/// `a=1;b=2` in base64url, as a map. A name that appears twice is malformed.
pub fn decode_fields(s: &str) -> Result<HashMap<String, String>, contract::TokenError> {
    let text = String::from_utf8(decode(s)?).map_err(|_| contract::TokenError::Malformed)?;
    let mut m = HashMap::new();
    for part in text.split(';') {
        let kv: Vec<&str> = part.split('=').collect();
        if kv.len() != 2 || m.contains_key(kv[0]) { return Err(contract::TokenError::Malformed); }
        m.insert(kv[0].to_string(), kv[1].to_string());
    }
    Ok(m)
}

pub fn field<'a>(m: &'a HashMap<String, String>, name: &str) -> Result<&'a str, contract::TokenError> {
    m.get(name).map(|s| s.as_str()).ok_or(contract::TokenError::Malformed)
}

pub fn number(s: &str) -> Result<u64, contract::TokenError> {
    s.parse().map_err(|_| contract::TokenError::Malformed)
}

/// A reply for a token question: `ok ...` or `err WORD`.
fn token_reply(r: Result<String, Refusal>) -> String {
    match r {
        Ok(text) => format!("ok {}\n", text),
        Err(e) => format!("err {}\n", e.name()),
    }
}

fn run(input: &str) -> String {
    let mut c = Checker::new();
    let mut out = String::new();
    for line in input.lines().filter(|l| !l.is_empty()) {
        let w: Vec<&str> = line.split(' ').collect();
        let reply: Option<String> = match w.as_slice() {
            ["key", kid, secret] => match c.set_key(kid, secret) {
                true => None,
                false => Some("err command\n".to_string()),
            },
            ["retire", kid, at] => match number(at) {
                Ok(at) => match c.retire(kid, at) {
                    Ok(()) => None,
                    Err(e) => Some(format!("err {}\n", e.name())),
                },
                Err(_) => Some("err command\n".to_string()),
            },
            ["service", name] => {
                c.set_service(name);
                None
            }
            ["verify", now, token] => Some(token_reply(
                number(now)
                    .map_err(Refusal::from)
                    .and_then(|now| c.accept(now, token, Kind::Access))
                    .map(|a| a.sub),
            )),
            ["refresh", now, token] => Some(token_reply(
                number(now)
                    .map_err(Refusal::from)
                    .and_then(|now| c.accept(now, token, Kind::Refresh))
                    .map(|a| format!("{} {}", a.sub, a.fam)),
            )),
            ["logout", now, subject] => match number(now) {
                Ok(now) => {
                    c.logout(now, subject);
                    None
                }
                Err(_) => Some("err command\n".to_string()),
            },
            _ => Some("err command\n".to_string()),
        };
        if let Some(text) = reply { out.push_str(&text); }
    }
    out
}

fn main() {
    let mut input = String::new();
    if std::io::stdin().read_to_string(&mut input).is_err() { std::process::exit(1); }
    print!("{}", run(&input));
}
