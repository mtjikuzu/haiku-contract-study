//! The token checker's command loop: one command per stdin line, one reply per question.
mod contract;
mod crypto;

use contract::{Store, TokenError};
use std::io::Read;

fn reason(e: TokenError) -> &'static str {
    match e {
        TokenError::Malformed => "malformed",
        TokenError::Algorithm => "algorithm",
        TokenError::Signature => "signature",
        TokenError::Expired => "expired",
        TokenError::Early => "early",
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
pub fn decode_fields(s: &str) -> Result<std::collections::HashMap<String, String>, TokenError> {
    let text = String::from_utf8(decode(s)?).map_err(|_| TokenError::Malformed)?;
    let mut m = std::collections::HashMap::new();
    for part in text.split(';') {
        let kv: Vec<&str> = part.split('=').collect();
        if kv.len() != 2 || m.contains_key(kv[0]) { return Err(TokenError::Malformed); }
        m.insert(kv[0].to_string(), kv[1].to_string());
    }
    Ok(m)
}

pub fn field<'a>(m: &'a std::collections::HashMap<String, String>, name: &str) -> Result<&'a str, TokenError> {
    m.get(name).map(|s| s.as_str()).ok_or(TokenError::Malformed)
}

pub fn number(s: &str) -> Result<u64, TokenError> { s.parse().map_err(|_| TokenError::Malformed) }

fn err(e: TokenError) -> String { format!("err {}\n", reason(e)) }

fn run(input: &str) -> String {
    let mut store = Store::new();
    let mut out = String::new();
    for line in input.lines().filter(|l| !l.is_empty()) {
        let w: Vec<&str> = line.split(' ').collect();
        let reply: Option<String> = match w.as_slice() {
            ["key", kid, secret] => {
                if store.set_key(kid, secret) { None } else { Some("err command\n".to_string()) }
            }
            ["retire", kid, at] => match number(at) {
                Ok(at) => store.retire(kid, at).err().map(err),
                Err(e) => Some(err(e)),
            },
            ["service", name] if !name.is_empty() => {
                store.set_service(name);
                None
            }
            ["logout", now, sub] => match number(now) {
                Ok(now) => {
                    store.logout(now, sub);
                    None
                }
                Err(e) => Some(err(e)),
            },
            ["verify", now, token] => Some(match number(now).and_then(|now| store.verify(now, token)) {
                Ok(c) => format!("ok {}\n", c.sub),
                Err(e) => err(e),
            }),
            ["refresh", now, token] => Some(match number(now).and_then(|now| store.refresh(now, token)) {
                Ok(c) => format!("ok {} {}\n", c.sub, c.fam),
                Err(e) => err(e),
            }),
            _ => Some("err command\n".to_string()),
        };
        if let Some(r) = reply { out.push_str(&r); }
    }
    out
}

fn main() {
    let mut input = String::new();
    if std::io::stdin().read_to_string(&mut input).is_err() { std::process::exit(1); }
    print!("{}", run(&input));
}
