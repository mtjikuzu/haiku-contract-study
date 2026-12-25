//! The token checker's command loop: one command per stdin line, one reply per question.
mod contract;
mod crypto;
mod state;
mod token;

use contract::{Key, TokenError};
use state::{Claims, State};
use std::collections::HashMap;
use std::io::Read;
use token::{Kind, Refusal};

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

/// Checks a token and says what came of it.
fn answer(r: Result<Claims, Refusal>, good: impl FnOnce(Claims) -> String) -> String {
    match r {
        Ok(c) => good(c),
        Err(e) => e.line().to_string(),
    }
}

/// One command. `None` for the commands that have no reply.
fn step(st: &mut State, line: &str) -> Option<String> {
    let w: Vec<&str> = line.split(' ').collect();
    let reply = match w.as_slice() {
        ["key", kid, secret] => match Key::new(secret) {
            Some(k) if !kid.is_empty() => {
                st.set_key(kid, k);
                return None;
            }
            _ => "err command".to_string(),
        },
        ["retire", kid, at] => match number(at) {
            Ok(at) if !kid.is_empty() => {
                st.retire(kid, at);
                return None;
            }
            _ => "err command".to_string(),
        },
        ["service", name] if !name.is_empty() => {
            st.service = name.to_string();
            return None;
        }
        ["logout", now, sub] => match number(now) {
            Ok(now) => {
                st.logout(now, sub);
                return None;
            }
            Err(_) => "err command".to_string(),
        },
        ["verify", now, token] => match number(now) {
            Ok(now) => answer(st.check(Kind::Access, now, token), |c| format!("ok {}", c.sub)),
            Err(_) => "err malformed".to_string(),
        },
        ["refresh", now, token] => match number(now) {
            Ok(now) => answer(st.check(Kind::Refresh, now, token), |c| format!("ok {} {}", c.sub, c.fam)),
            Err(_) => "err malformed".to_string(),
        },
        _ => "err command".to_string(),
    };
    Some(reply)
}

fn run(input: &str) -> String {
    let mut st = State::new();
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
