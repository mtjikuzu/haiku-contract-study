//! The access service's command loop: one command per stdin line, one reply per question.
mod contract;

use contract::{authorize, Action, Denied, Doc, Role, User};
use std::collections::HashMap;
use std::io::Read;

struct Session { user: String, expires: u64 }

/// `grants` maps a tenant to the time its support grant ends. A newer grant replaces the older one.
#[derive(Default)]
struct State { users: HashMap<String, User>, docs: HashMap<String, Doc>, sessions: HashMap<String, Session>, grants: HashMap<String, u64> }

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

/// Whether `tenant` has a support grant running at `now`. A grant is over once `now` reaches `until`.
fn grant_running(st: &State, now: u64, tenant: &str) -> bool {
    st.grants.get(tenant).is_some_and(|&until| now < until)
}

/// Decide an access. On success returns the audit line to print before `allow`, if any.
fn decide(st: &State, now: u64, sid: &str, action: Action, doc_name: &str) -> Result<Option<String>, Denied> {
    let user = session_user(st, now, sid)?;
    let doc = st.docs.get(doc_name).ok_or(Denied::Unknown)?;
    if user.tenant == doc.tenant {
        authorize(user, doc, action)?;
        return Ok(None);
    }
    // Another tenant's document: only support staff reading under a running grant.
    if user.role == Role::Support && action == Action::Read && grant_running(st, now, &doc.tenant) {
        return Ok(Some(format!("audit {} {}", user.name, doc.name)));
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
            let doc = Doc { name: name.to_string(), tenant: tenant.to_string(), owner: owner.to_string(), writers: Vec::new() };
            st.docs.insert(name.to_string(), doc);
            Ok(String::new())
        }
        ["grant", tenant, until] => {
            st.grants.insert(tenant.to_string(), number(until)?);
            Ok(String::new())
        }
        ["share", doc, user] => {
            // Only when both belong to the same tenant; otherwise nothing changes.
            if let (Some(d), Some(u)) = (st.docs.get_mut(*doc), st.users.get(*user)) {
                if d.tenant == u.tenant && !d.writers.iter().any(|w| w == user) {
                    d.writers.push(user.to_string());
                }
            }
            Ok(String::new())
        }
        ["session", sid, user, expires] => {
            st.sessions.insert(sid.to_string(), Session { user: user.to_string(), expires: number(expires)? });
            Ok(String::new())
        }
        ["at", now, sid, verb @ ("read" | "write"), doc] => {
            let action = if *verb == "read" { Action::Read } else { Action::Write };
            Ok(match decide(st, number(now)?, sid, action, doc)? {
                Some(audit) => format!("{audit}\nallow"),
                None => "allow".to_string(),
            })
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
