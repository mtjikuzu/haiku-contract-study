//! The token checker's command loop: one command per stdin line, one reply per question.
mod contract;
mod crypto;
mod tokens;

use contract::TokenError;
use std::collections::HashMap;
use std::io::Read;
use tokens::{Refusal, State};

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

fn now_of(s: &str) -> Result<u64, Refusal> {
    number(s).map_err(|_| Refusal::Malformed)
}

/// The reply to one command, or `None` for a command that has no reply.
fn step(st: &mut State, w: &[&str]) -> Option<String> {
    let command_error = Some("err command".to_string());
    match w {
        ["key", kid, secret] => if st.set_key(kid, secret) { None } else { command_error },
        ["retire", kid, at] => match number(at) {
            Ok(at) => {
                st.retire(kid, at);
                None
            }
            Err(_) => command_error,
        },
        ["service", name] => if st.set_service(name) { None } else { command_error },
        ["logout", now, sub] => match number(now) {
            Ok(now) => if st.logout(now, sub) { None } else { command_error },
            Err(_) => command_error,
        },
        ["verify", now, token] => Some(match now_of(now).and_then(|now| st.verify(now, token)) {
            Ok(sub) => format!("ok {sub}"),
            Err(r) => format!("err {}", r.text()),
        }),
        ["refresh", now, token] => Some(match now_of(now).and_then(|now| st.refresh(now, token)) {
            Ok((sub, fam)) => format!("ok {sub} {fam}"),
            Err(r) => format!("err {}", r.text()),
        }),
        _ => command_error,
    }
}

fn run(input: &str) -> String {
    let mut st = State::new();
    let mut out = String::new();
    for line in input.lines().filter(|l| !l.is_empty()) {
        let w: Vec<&str> = line.split(' ').collect();
        if let Some(reply) = step(&mut st, &w) {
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
