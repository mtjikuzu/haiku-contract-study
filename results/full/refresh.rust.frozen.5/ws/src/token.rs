//! Reads a token's header and payload into fields. Structure is checked here; the signature and
//! the claims are checked by `state.rs`, after this has said what the token claims to be.
use crate::{decode, decode_fields, field, number};
use std::collections::HashMap;

/// Why a token is refused. When more than one thing is wrong, the first in this order is reported.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal { Malformed, Algorithm, Unknown, Signature, Audience, Type, Expired, Revoked, Reused }

impl Refusal {
    pub fn line(self) -> &'static str {
        match self {
            Refusal::Malformed => "err malformed",
            Refusal::Algorithm => "err algorithm",
            Refusal::Unknown => "err unknown",
            Refusal::Signature => "err signature",
            Refusal::Audience => "err audience",
            Refusal::Type => "err type",
            Refusal::Expired => "err expired",
            Refusal::Revoked => "err revoked",
            Refusal::Reused => "err reused",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind { Access, Refresh }

/// A token whose structure is sound. Nothing in it has been trusted yet.
pub struct Parsed {
    pub alg: String,
    pub kid: String,
    /// `header.payload`, the text the tag covers.
    pub signed: String,
    pub tag: Vec<u8>,
    pub kind: Kind,
    pub sub: String,
    pub exp: u64,
    pub iat: u64,
    pub aud: String,
    pub fam: String,
    /// Present on refresh tokens only.
    pub id: Option<String>,
}

fn text(m: &HashMap<String, String>, name: &str) -> Result<String, Refusal> {
    field(m, name).map(str::to_string).map_err(|_| Refusal::Malformed)
}

fn count(m: &HashMap<String, String>, name: &str) -> Result<u64, Refusal> {
    let s = field(m, name).map_err(|_| Refusal::Malformed)?;
    number(s).map_err(|_| Refusal::Malformed)
}

pub fn parse(token: &str) -> Result<Parsed, Refusal> {
    let parts: Vec<&str> = token.split('.').collect();
    if parts.len() != 3 { return Err(Refusal::Malformed); }
    let header = decode_fields(parts[0]).map_err(|_| Refusal::Malformed)?;
    let payload = decode_fields(parts[1]).map_err(|_| Refusal::Malformed)?;
    let tag = decode(parts[2]).map_err(|_| Refusal::Malformed)?;
    let kind = match text(&payload, "typ")?.as_str() {
        "access" => Kind::Access,
        "refresh" => Kind::Refresh,
        _ => return Err(Refusal::Malformed),
    };
    let iat = count(&payload, "iat")?;
    let exp = count(&payload, "exp")?;
    if iat > exp { return Err(Refusal::Malformed); }
    let id = match kind {
        Kind::Refresh => Some(text(&payload, "id")?),
        Kind::Access => None,
    };
    Ok(Parsed {
        alg: text(&header, "alg")?,
        kid: text(&header, "kid")?,
        signed: format!("{}.{}", parts[0], parts[1]),
        tag,
        kind,
        sub: text(&payload, "sub")?,
        exp,
        iat,
        aud: text(&payload, "aud")?,
        fam: text(&payload, "fam")?,
        id,
    })
}
