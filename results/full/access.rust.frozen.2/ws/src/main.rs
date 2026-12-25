//! The access service's command loop: one command per stdin line, one reply per question.
mod contract;

use contract::{authorize, Action, Denied, Doc, Role, User};
use std::collections::{HashMap, HashSet};
use std::io::Read;

struct Session { user: String, expires: u64 }

#[derive(Default)]
struct State {
    users: HashMap<String, User>,
    docs: HashMap<String, Doc>,
    sessions: HashMap<String, Session>,
    /// Tenant -> the time its support grant runs until (exclusive). A newer grant replaces it.
    grants: HashMap<String, u64>,
    /// Document -> users who may write it besides the usual rules.
    shares: HashMap<String, HashSet<String>>,
}

enum Fault { Denied(Denied), Command }

impl From<Denied> for Fault { fn from(d: Denied) -> Fault { Fault::Denied(d) } }

fn reason(e: Denied) -> &'static str {
    match e {
        Denied::Session => "session",
        Denied::Unknown => "unknown",
        Denied::Tenant => "tenant",
        Denied::Role => "role",
    }
}

fn role_of(s: &str) -> Result<Role, Denied> {
    match s {
        "viewer" => Ok(Role::Viewer),
        "editor" => Ok(Role::Editor),
        "admin" => Ok(Role::Admin),
        "support" => Ok(Role::Support),
        _ => Err(Denied::Unknown),
    }
}

fn number(s: &str) -> Result<u64, Fault> { s.parse().map_err(|_| Fault::Command) }

/// The user behind session `sid` at time `now`. A session is over once `now` reaches `expires`.
fn session_user<'a>(st: &'a State, now: u64, sid: &str) -> Result<&'a User, Denied> {
    let s = st.sessions.get(sid).ok_or(Denied::Session)?;
    if now >= s.expires { return Err(Denied::Session); }
    st.users.get(&s.user).ok_or(Denied::Session)
}

/// Decide one access. `Ok(Some(name))` means allowed by a support grant, so the caller must audit it.
fn decide(st: &State, now: u64, sid: &str, action: Action, doc_name: &str) -> Result<Option<String>, Denied> {
    let user = session_user(st, now, sid)?;
    let doc = st.docs.get(doc_name).ok_or(Denied::Unknown)?;
    if user.tenant == doc.tenant {
        let shared = st.shares.get(doc_name).is_some_and(|who| who.contains(&user.name));
        if action == Action::Write && shared { return Ok(None); }
        authorize(user, doc, action)?;
        return Ok(None);
    }
    // Another tenant: only support staff, only reads, only while the tenant's grant runs.
    if user.role == Role::Support && action == Action::Read {
        if st.grants.get(&doc.tenant).is_some_and(|&until| now < until) {
            return Ok(Some(user.name.clone()));
        }
    }
    Err(Denied::Tenant)
}

/// One command. Returns the reply line, or an empty string when there is nothing to say.
fn step(st: &mut State, line: &str) -> Result<String, Fault> {
    let w: Vec<&str> = line.split(' ').collect();
    match w.as_slice() {
        ["user", name, tenant, role] => {
            let user = User { name: name.to_string(), tenant: tenant.to_string(), role: role_of(role)? };
            st.users.insert(name.to_string(), user);
            Ok(String::new())
        }
        ["doc", name, tenant, owner] => {
            let doc = Doc { name: name.to_string(), tenant: tenant.to_string(), owner: owner.to_string() };
            st.docs.insert(name.to_string(), doc);
            Ok(String::new())
        }
        ["session", sid, user, expires] => {
            st.sessions.insert(sid.to_string(), Session { user: user.to_string(), expires: number(expires)? });
            Ok(String::new())
        }
        ["at", now, sid, verb @ ("read" | "write"), doc] => {
            let action = if *verb == "read" { Action::Read } else { Action::Write };
            match decide(st, number(now)?, sid, action, doc)? {
                Some(who) => Ok(format!("audit {} {}\nallow", who, doc)),
                None => Ok("allow".to_string()),
            }
        }
        ["grant", tenant, until] => {
            st.grants.insert(tenant.to_string(), number(until)?);
            Ok(String::new())
        }
        ["share", doc, user] => {
            // Only within one tenant; anything else changes nothing.
            let same = matches!((st.docs.get(*doc), st.users.get(*user)), (Some(d), Some(u)) if d.tenant == u.tenant);
            if same {
                st.shares.entry(doc.to_string()).or_default().insert(user.to_string());
            }
            Ok(String::new())
        }
        _ => Err(Fault::Command),
    }
}

fn run(input: &str) -> String {
    let mut st = State::default();
    let mut out = String::new();
    for line in input.lines().filter(|l| !l.is_empty()) {
        let reply = match step(&mut st, line) {
            Ok(r) => r,
            Err(Fault::Denied(d)) => format!("deny {}", reason(d)),
            Err(Fault::Command) => "err command".to_string(),
        };
        if !reply.is_empty() {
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
