//! The token checker's command loop: one command per stdin line, one reply per question.
mod contract;
mod crypto;

use contract::{verify_token, Key, TokenError};
use std::collections::{HashMap, HashSet};
use std::io::Read;

/// Why a token is refused: a contract error, or one of the checks made by this loop.
enum Refusal {
    Token(TokenError),
    Unknown,
    Type,
    Audience,
    Revoked,
    Reused,
}

impl From<TokenError> for Refusal {
    fn from(e: TokenError) -> Self { Refusal::Token(e) }
}

impl Refusal {
    fn text(self) -> &'static str {
        match self {
            Refusal::Token(e) => reason(e),
            Refusal::Unknown => "unknown",
            Refusal::Type => "type",
            Refusal::Audience => "audience",
            Refusal::Revoked => "revoked",
            Refusal::Reused => "reused",
        }
    }
}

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

/// What a token that passed every check says about itself.
struct Verified {
    sub: String,
    fam: String,
}

/// The state the command loop keeps between lines.
struct Checker {
    keys: HashMap<String, Key>,
    /// Retired key id to the `iat` from which its tokens are refused.
    retired: HashMap<String, u64>,
    service: String,
    /// Subject to the time of its latest logout.
    logouts: HashMap<String, u64>,
    revoked_families: HashSet<String>,
    /// Refresh tokens already spent, as (family, id).
    spent: HashSet<(String, String)>,
}

impl Checker {
    fn new() -> Checker {
        Checker {
            keys: HashMap::new(),
            retired: HashMap::new(),
            service: "main".to_string(),
            logouts: HashMap::new(),
            revoked_families: HashSet::new(),
            spent: HashSet::new(),
        }
    }

    /// Check `token` at time `now` as a token of type `want` (`access` or `refresh`).
    /// A refused token changes nothing; a good refresh token is spent.
    fn check(&mut self, now: u64, token: &str, want: &str) -> Result<Verified, Refusal> {
        let parts: Vec<&str> = token.split('.').collect();
        if parts.len() != 3 { return Err(TokenError::Malformed.into()); }
        let header = decode_fields(parts[0])?;
        let payload = decode_fields(parts[1])?;
        if field(&header, "alg")? != "HS256" { return Err(TokenError::Algorithm.into()); }
        let kid = field(&header, "kid")?;

        let sub = field(&payload, "sub")?.to_string();
        let exp = number(field(&payload, "exp")?)?;
        let iat = number(field(&payload, "iat")?)?;
        let typ = field(&payload, "typ")?;
        if typ != "access" && typ != "refresh" { return Err(TokenError::Malformed.into()); }
        let aud = field(&payload, "aud")?;
        let fam = field(&payload, "fam")?.to_string();
        let id = if typ == "refresh" { Some(field(&payload, "id")?.to_string()) } else { None };
        if iat > exp { return Err(TokenError::Malformed.into()); }

        let key = self.keys.get(kid).ok_or(Refusal::Unknown)?;
        if self.retired.get(kid).is_some_and(|at| iat >= *at) { return Err(Refusal::Unknown); }
        verify_token(key, now, token)?;
        if typ != want { return Err(Refusal::Type); }
        if aud != self.service { return Err(Refusal::Audience); }
        if self.logouts.get(&sub).is_some_and(|at| iat <= *at) { return Err(Refusal::Revoked); }
        if self.revoked_families.contains(&fam) { return Err(Refusal::Revoked); }

        if let Some(id) = id {
            let spent = (fam.clone(), id);
            if self.spent.contains(&spent) {
                // A spent refresh token came back: someone has copied it. Revoke the whole login.
                self.revoked_families.insert(fam);
                return Err(Refusal::Reused);
            }
            self.spent.insert(spent);
        }
        Ok(Verified { sub, fam })
    }

    /// The reply to `verify` (`want` = `access`) or `refresh` (`want` = `refresh`).
    fn answer(&mut self, now: &str, token: &str, want: &str) -> String {
        let result = number(now)
            .map_err(Refusal::Token)
            .and_then(|now| self.check(now, token, want));
        match result {
            Ok(v) if want == "refresh" => format!("ok {} {}\n", v.sub, v.fam),
            Ok(v) => format!("ok {}\n", v.sub),
            Err(e) => format!("err {}\n", e.text()),
        }
    }
}

fn run(input: &str) -> String {
    let mut st = Checker::new();
    let mut out = String::new();
    for line in input.lines().filter(|l| !l.is_empty()) {
        let w: Vec<&str> = line.split(' ').collect();
        match w.as_slice() {
            ["key", kid, secret] => match Key::new(secret) {
                Some(k) => {
                    st.keys.insert(kid.to_string(), k);
                    st.retired.remove(*kid);
                }
                None => out.push_str("err command\n"),
            },
            ["retire", kid, at] => match number(at) {
                Ok(at) => { st.retired.insert(kid.to_string(), at); }
                Err(_) => out.push_str("err command\n"),
            },
            ["service", name] => st.service = name.to_string(),
            ["logout", now, sub] => match number(now) {
                Ok(now) => {
                    // A later logout moves the cut-off later; an earlier one never reopens anything.
                    let at = st.logouts.entry(sub.to_string()).or_insert(now);
                    *at = (*at).max(now);
                }
                Err(_) => out.push_str("err command\n"),
            },
            ["verify", now, token] => out.push_str(&st.answer(now, token, "access")),
            ["refresh", now, token] => out.push_str(&st.answer(now, token, "refresh")),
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
