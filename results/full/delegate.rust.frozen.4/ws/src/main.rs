//! The access service's command loop: one command per stdin line, one reply per question.
mod contract;

use contract::{authorize, Action, Denied, Doc, Role, User};
use std::collections::{HashMap, HashSet};
use std::io::Read;

struct Session { user: String, expires: u64 }

/// `from` lets `to` (a user or a group) act on `doc` with `action` until `until`.
struct Delegation { from: String, to: String, doc: String, action: Action, until: u64 }

#[derive(Default)]
struct State {
    users: HashMap<String, User>,
    docs: HashMap<String, Doc>,
    sessions: HashMap<String, Session>,
    /// Group name to the tenant it was created for.
    groups: HashMap<String, String>,
    /// (group, member) pairs. A member is a user or a group; it counts only in the group's tenant.
    members: HashSet<(String, String)>,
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

fn action_of(verb: &str) -> Action { if verb == "read" { Action::Read } else { Action::Write } }

/// A write grant covers reads too; a read grant covers only reads.
fn covers(grant: Action, asked: Action) -> bool { grant == Action::Write || asked == Action::Read }

fn number(s: &str) -> Result<u64, Fault> { s.parse().map_err(|_| Fault::Command) }

/// The tenant of a user or group, if defined.
fn tenant_of<'a>(st: &'a State, name: &str) -> Option<&'a str> {
    st.users.get(name).map(|u| u.tenant.as_str())
        .or_else(|| st.groups.get(name).map(|t| t.as_str()))
}

/// Whether `user` is in `group`, directly or through groups that are members of it. Every step
/// counts only while the member and the group it joins share a tenant.
fn in_group(st: &State, user: &str, group: &str) -> bool {
    let mut seen: HashSet<String> = HashSet::new();
    let mut todo: Vec<String> = vec![user.to_string()];
    while let Some(m) = todo.pop() {
        if !seen.insert(m.clone()) { continue; }
        let Some(t) = tenant_of(st, &m) else { continue };
        for (g, x) in &st.members {
            if *x != m { continue; }
            if let Some(gt) = st.groups.get(g) {
                if gt == t {
                    if g == group { return true; }
                    todo.push(g.clone());
                }
            }
        }
    }
    false
}

/// Whether `user` may do `action` to `doc` in any way: by its own role or ownership in the
/// document's tenant, or through a live delegation whose giver may do the same thing right now.
/// `seen` holds the users already being asked about, so cycles of delegations end.
fn holds(st: &State, now: u64, user: &str, doc: &Doc, action: Action, seen: &mut HashSet<String>) -> bool {
    if st.suspended.contains(user) || !seen.insert(user.to_string()) { return false; }
    if let Some(u) = st.users.get(user) {
        if u.tenant == doc.tenant && authorize(u, doc, action).is_ok() { return true; }
    }
    st.delegations.values().any(|d| {
        d.doc == doc.name
            && d.until > now
            && covers(d.action, action)
            && (d.to == user || in_group(st, user, &d.to))
            && holds(st, now, &d.from, doc, action, seen)
    })
}

/// The user behind session `sid` at time `now`. A session is over once `now` reaches `expires`,
/// and a suspended user's sessions are over.
fn decide(st: &State, now: u64, sid: &str, action: Action, doc_name: &str) -> Result<(), Denied> {
    let s = st.sessions.get(sid).ok_or(Denied::Session)?;
    if now >= s.expires || st.suspended.contains(&s.user) { return Err(Denied::Session); }
    let user = st.users.get(&s.user).ok_or(Denied::Session)?;
    let doc = st.docs.get(doc_name).ok_or(Denied::Unknown)?;
    if holds(st, now, &s.user, doc, action, &mut HashSet::new()) { return Ok(()); }
    if user.tenant != doc.tenant { Err(Denied::Tenant) } else { Err(Denied::Role) }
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
                action: action_of(verb),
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
            decide(st, number(now)?, sid, action_of(verb), doc)?;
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
