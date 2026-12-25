//! The token checker's command loop: one command per stdin line, one reply per question.
mod contract;
mod crypto;

use contract::{verify_token, Key, TokenError};
use std::collections::HashMap;
use std::io::Read;

fn reason(e: TokenError) -> &'static str {
    match e {
        TokenError::Malformed => "malformed",
        TokenError::Algorithm => "algorithm",
        TokenError::Signature => "signature",
        TokenError::Expired => "expired",
        TokenError::Early => "early",
        TokenError::Unknown => "unknown",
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

fn run(input: &str) -> String {
    let mut key: Option<Key> = None;
    let mut out = String::new();
    for line in input.lines().filter(|l| !l.is_empty()) {
        let w: Vec<&str> = line.split(' ').collect();
        match (w.as_slice(), &key) {
            (["key", secret], _) if Key::new(secret).is_some() => key = Key::new(secret),
            (["verify", now, token], Some(k)) => {
                match number(now).and_then(|now| verify_token(k, now, token)) {
                    Ok(c) => out.push_str(&format!("ok {}\n", c.sub)),
                    Err(e) => out.push_str(&format!("err {}\n", reason(e))),
                }
            }
            _ => out.push_str("err command\n"),
        }
    }
    out
}

fn main() {
    let mut input = String::new();
    if std::io::stdin().read_to_string(&mut input).is_err() { std::process::exit(1); }
    print!("{}", run(&input));
}
