//! The access service's command loop: one command per stdin line, one reply per question.
mod contract;

use contract::{authorize, Action, Denied, Doc, Role, User};
use std::collections::{HashMap, HashSet};
use std::io::Read;

struct Session { user: String, expires: u64 }

/// A handover of `doc` from user `from` to `to` (a user or a group), until time `until`.
struct Delegation { from: String, to: String, doc: String, write: bool, until: u64 }

#[derive(Default)]
struct State {
    users: HashMap<String, User>,
    docs: HashMap<String, Doc>,
    sessions: HashMap<String, Session>,
    /// Group name to its tenant.
    groups: HashMap<String, String>,
    /// (group, member) where the member is a user or another group.
    members: HashSet<(String, String)>,
    delegations: HashMap<String, Delegation>,
    /// Suspended user names. Kept by name, so it holds whether or not the user is defined yet.
    suspended: HashSet<String>,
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
        _ => Err(Denied::Unknown),
    }
}

fn number(s: &str) -> Result<u64, Fault> { s.parse().map_err(|_| Fault::Command) }

/// The user behind session `sid` at time `now`. A session is over once `now` reaches `expires`,
/// and a suspended user's sessions are denied.
fn session_user<'a>(st: &'a State, now: u64, sid: &str) -> Result<&'a User, Denied> {
    let s = st.sessions.get(sid).ok_or(Denied::Session)?;
    if now >= s.expires || st.suspended.contains(&s.user) { return Err(Denied::Session); }
    st.users.get(&s.user).ok_or(Denied::Session)
}

/// The tenant of the user or group called `name`, if one is defined.
fn tenant_of(st: &State, name: &str) -> Option<String> {
    st.users.get(name).map(|u| u.tenant.clone()).or_else(|| st.groups.get(name).cloned())
}

/// Every group `who` is part of: its groups, the groups those are in, and so on. A member counts
/// for a group only while the two belong to the same tenant.
fn groups_of(st: &State, who: &str) -> HashSet<String> {
    let mut found = HashSet::new();
    let mut todo = vec![who.to_string()];
    while let Some(m) = todo.pop() {
        let Some(mt) = tenant_of(st, &m) else { continue };
        for (g, _) in st.members.iter().filter(|(_, x)| *x == m) {
            if st.groups.get(g) == Some(&mt) && found.insert(g.clone()) {
                todo.push(g.clone());
            }
        }
    }
    found
}

/// Whether `who` may do `action` to `doc` at time `now`: by role or ownership in the document's
/// tenant, or through a live delegation to `who` (directly or via a group) from a user who may do
/// it at that moment. `seen` holds the users already asked about, so delegation cycles end.
fn can(st: &State, now: u64, who: &str, doc: &Doc, action: Action, seen: &mut HashSet<String>) -> bool {
    if st.suspended.contains(who) || !seen.insert(who.to_string()) { return false; }
    let Some(user) = st.users.get(who) else { return false };
    if user.tenant == doc.tenant && authorize(user, doc, action).is_ok() { return true; }
    let mine = groups_of(st, who);
    st.delegations.values().any(|d| {
        d.doc == doc.name
            && now < d.until
            && (d.write || action == Action::Read)
            && (d.to == who || mine.contains(&d.to))
            && can(st, now, &d.from, doc, action, seen)
    })
}

fn decide(st: &State, now: u64, sid: &str, action: Action, doc_name: &str) -> Result<(), Denied> {
    let user = session_user(st, now, sid)?;
    let doc = st.docs.get(doc_name).ok_or(Denied::Unknown)?;
    if can(st, now, &user.name, doc, action, &mut HashSet::new()) { return Ok(()); }
    if user.tenant != doc.tenant { return Err(Denied::Tenant); }
    Err(Denied::Role)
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
        ["group", name, tenant] => {
            st.groups.insert(name.to_string(), tenant.to_string());
            Ok(String::new())
        }
        ["join", group, member] => {
            st.members.insert((group.to_string(), member.to_string()));
            Ok(String::new())
        }
        ["leave", group, member] => {
            st.members.remove(&(group.to_string(), member.to_string()));
            Ok(String::new())
        }
        ["delegate", id, from, to, doc, verb @ ("read" | "write"), until] => {
            let d = Delegation {
                from: from.to_string(),
                to: to.to_string(),
                doc: doc.to_string(),
                write: *verb == "write",
                until: number(until)?,
            };
            st.delegations.insert(id.to_string(), d);
            Ok(String::new())
        }
        ["revoke", id] => {
            st.delegations.remove(*id);
            Ok(String::new())
        }
        ["suspend", user] => {
            st.suspended.insert(user.to_string());
            Ok(String::new())
        }
        ["resume", user] => {
            st.suspended.remove(*user);
            Ok(String::new())
        }
        ["at", now, sid, verb @ ("read" | "write"), doc] => {
            let action = if *verb == "read" { Action::Read } else { Action::Write };
            decide(st, number(now)?, sid, action, doc)?;
            Ok("allow".to_string())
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
