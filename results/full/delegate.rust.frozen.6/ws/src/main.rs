//! The access service's command loop: one command per stdin line, one reply per question.
mod contract;

use contract::{authorize, Action, Denied, Doc, Role, User};
use std::collections::{HashMap, HashSet};
use std::io::Read;

struct Session { user: String, expires: u64 }

/// A user's hand-over of `doc` to `to` (a user or a group). `write` also covers reading.
struct Delegation { from: String, to: String, doc: String, write: bool, until: u64 }

#[derive(Default)]
struct State {
    users: HashMap<String, User>,
    docs: HashMap<String, Doc>,
    sessions: HashMap<String, Session>,
    /// Group name -> tenant.
    groups: HashMap<String, String>,
    /// Group name -> its direct members (users or groups). Counts only while same tenant.
    members: HashMap<String, HashSet<String>>,
    delegations: HashMap<String, Delegation>,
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

/// The user behind session `sid` at time `now`. A session is over once `now` reaches `expires`.
/// A suspended user's sessions are denied.
fn session_user<'a>(st: &'a State, now: u64, sid: &str) -> Result<&'a User, Denied> {
    let s = st.sessions.get(sid).ok_or(Denied::Session)?;
    if now >= s.expires || st.suspended.contains(&s.user) { return Err(Denied::Session); }
    st.users.get(&s.user).ok_or(Denied::Session)
}

/// The tenant of a user or group name. Names are never both, so the order does not matter.
fn tenant_of<'a>(st: &'a State, name: &str) -> Option<&'a str> {
    match st.users.get(name) {
        Some(u) => Some(u.tenant.as_str()),
        None => st.groups.get(name).map(String::as_str),
    }
}

/// Whether user `who` is part of group `group`, directly or through groups that are members of
/// it. A member counts only while its tenant is the group's tenant.
fn part_of(st: &State, who: &str, group: &str, seen: &mut HashSet<String>) -> bool {
    let Some(tenant) = st.groups.get(group) else { return false; };
    let Some(members) = st.members.get(group) else { return false; };
    if !seen.insert(group.to_string()) { return false; }
    for m in members {
        if tenant_of(st, m) != Some(tenant.as_str()) { continue; }
        if m == who || (st.groups.contains_key(m) && part_of(st, who, m, seen)) { return true; }
    }
    false
}

/// Whether a delegation to `to` reaches user `who`: `to` is `who` itself, or a group `who` is in.
fn reaches(st: &State, who: &str, to: &str) -> bool {
    to == who || part_of(st, who, to, &mut HashSet::new())
}

/// Whether user `who` may do `action` to the document `doc` at time `now`: by role or ownership,
/// or through a delegation to them whose giver can do the same at `now`. A giver who is
/// suspended hands over nothing. `seen` holds the users already being searched, so cycles end.
fn can(st: &State, now: u64, who: &str, action: Action, doc: &Doc, seen: &mut HashSet<String>) -> bool {
    let Some(user) = st.users.get(who) else { return false; };
    if user.tenant == doc.tenant && authorize(user, doc, action).is_ok() { return true; }
    if !seen.insert(who.to_string()) { return false; }
    for d in st.delegations.values() {
        let covers = d.write || action == Action::Read;
        if d.doc != doc.name || now >= d.until || !covers { continue; }
        if st.suspended.contains(&d.from) || !reaches(st, who, &d.to) { continue; }
        if can(st, now, &d.from, action, doc, seen) { return true; }
    }
    false
}

fn decide(st: &State, now: u64, sid: &str, action: Action, doc_name: &str) -> Result<(), Denied> {
    let user = session_user(st, now, sid)?;
    let doc = st.docs.get(doc_name).ok_or(Denied::Unknown)?;
    if can(st, now, &user.name, action, doc, &mut HashSet::new()) { return Ok(()); }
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
            st.members.entry(group.to_string()).or_default().insert(member.to_string());
            Ok(String::new())
        }
        ["leave", group, member] => {
            if let Some(m) = st.members.get_mut(*group) { m.remove(*member); }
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
