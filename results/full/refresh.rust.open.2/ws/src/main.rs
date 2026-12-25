//! The token checker's command loop: one command per stdin line, one reply per question.
mod contract;
mod crypto;

use contract::{Checker, Claims, Kind, TokenError};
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

/// Decimal digits only.
pub fn number(s: &str) -> Result<u64, TokenError> {
    if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()) { return Err(TokenError::Malformed); }
    s.parse().map_err(|_| TokenError::Malformed)
}

/// The reply to a check: `ok` plus what `show` picks from the claims, or `err` with the reason.
fn answer(r: Result<Claims, TokenError>, show: impl Fn(&Claims) -> String) -> String {
    match r {
        Ok(c) => format!("ok {}\n", show(&c)),
        Err(e) => format!("err {}\n", reason(e)),
    }
}

fn run(input: &str) -> String {
    let mut ck = Checker::new();
    let mut out = String::new();
    for line in input.lines().filter(|l| !l.is_empty()) {
        let w: Vec<&str> = line.split(' ').collect();
        match w.as_slice() {
            ["key", kid, secret] => {
                if !ck.set_key(kid, secret) { out.push_str("err command\n"); }
            }
            ["retire", kid, at] => match number(at) {
                Ok(at) => {
                    if let Err(e) = ck.retire(kid, at) { out.push_str(&format!("err {}\n", reason(e))); }
                }
                Err(_) => out.push_str("err command\n"),
            },
            ["service", name] => ck.set_service(name),
            ["logout", now, sub] => match number(now) {
                Ok(now) => ck.logout(now, sub),
                Err(_) => out.push_str("err command\n"),
            },
            ["verify", now, token] => {
                let r = number(now).and_then(|now| ck.check(now, Kind::Access, token));
                out.push_str(&answer(r, |c| c.sub.clone()));
            }
            ["refresh", now, token] => {
                let r = number(now).and_then(|now| ck.check(now, Kind::Refresh, token));
                out.push_str(&answer(r, |c| format!("{} {}", c.sub, c.fam)));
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
