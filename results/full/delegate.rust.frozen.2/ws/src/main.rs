//! The access service's command loop: one command per stdin line, one reply per question.
mod contract;

use contract::{authorize, Action, Denied, Doc, Role, User};
use std::collections::{HashMap, HashSet};
use std::io::Read;

struct Session { user: String, expires: u64 }

struct Group { tenant: String }

/// User `from` lets `to` (a user or a group) act on `doc` until `until`. `write` also covers reading.
struct Grant { from: String, to: String, doc: String, write: bool, until: u64 }

#[derive(Default)]
struct State {
    users: HashMap<String, User>,
    docs: HashMap<String, Doc>,
    sessions: HashMap<String, Session>,
    groups: HashMap<String, Group>,
    /// (group, member) pairs. A pair counts only while the member has the group's tenant.
    joins: HashSet<(String, String)>,
    grants: HashMap<String, Grant>,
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

/// The tenant of the user or group called `name`.
fn tenant_of<'a>(st: &'a State, name: &str) -> Option<&'a str> {
    st.users.get(name).map(|u| u.tenant.as_str())
        .or_else(|| st.groups.get(name).map(|g| g.tenant.as_str()))
}

/// Every group `who` belongs to, directly or through groups that are members of groups.
/// Each membership counts only while the member has the tenant of the group it is in.
fn groups_of(st: &State, who: &str) -> HashSet<String> {
    let mut found = HashSet::new();
    let mut todo = vec![who.to_string()];
    while let Some(member) = todo.pop() {
        let Some(tenant) = tenant_of(st, &member) else { continue };
        for (group, m) in &st.joins {
            if *m != member || found.contains(group) { continue; }
            if st.groups.get(group).map_or(false, |g| g.tenant == tenant) {
                found.insert(group.clone());
                todo.push(group.clone());
            }
        }
    }
    found
}

/// The user behind session `sid` at time `now`. A session is over once `now` reaches `expires`,
/// and a suspended user's sessions are denied.
fn session_user<'a>(st: &'a State, now: u64, sid: &str) -> Result<&'a User, Denied> {
    let s = st.sessions.get(sid).ok_or(Denied::Session)?;
    if now >= s.expires || st.suspended.contains(&s.user) { return Err(Denied::Session); }
    st.users.get(&s.user).ok_or(Denied::Session)
}

/// Whether user `name` may do `action` to `doc` at time `now`: by role or ownership, or through a
/// grant handed to them, directly or via a group, by someone who may do it at that moment.
/// `seen` holds the users already explored, so cycles of grants end.
fn allowed(st: &State, now: u64, name: &str, doc: &Doc, action: Action, seen: &mut HashSet<String>) -> bool {
    if !seen.insert(name.to_string()) { return false; }
    let Some(user) = st.users.get(name) else { return false };
    if st.suspended.contains(name) { return false; }
    if user.tenant == doc.tenant && authorize(user, doc, action).is_ok() { return true; }
    let mine = groups_of(st, name);
    st.grants.values().any(|g| {
        g.doc == doc.name
            && now < g.until
            && (g.write || action == Action::Read)
            && (g.to == name || mine.contains(&g.to))
            && allowed(st, now, &g.from, doc, action, seen)
    })
}

fn decide(st: &State, now: u64, sid: &str, action: Action, doc_name: &str) -> Result<(), Denied> {
    let user = session_user(st, now, sid)?;
    let doc = st.docs.get(doc_name).ok_or(Denied::Unknown)?;
    if allowed(st, now, &user.name, doc, action, &mut HashSet::new()) { return Ok(()); }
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
            st.groups.insert(name.to_string(), Group { tenant: tenant.to_string() });
            Ok(String::new())
        }
        ["join", group, member] => {
            st.joins.insert((group.to_string(), member.to_string()));
            Ok(String::new())
        }
        ["leave", group, member] => {
            st.joins.remove(&(group.to_string(), member.to_string()));
            Ok(String::new())
        }
        ["delegate", id, from, to, doc, level @ ("read" | "write"), until] => {
            let grant = Grant {
                from: from.to_string(),
                to: to.to_string(),
                doc: doc.to_string(),
                write: *level == "write",
                until: number(until)?,
            };
            st.grants.insert(id.to_string(), grant);
            Ok(String::new())
        }
        ["revoke", id] => {
            st.grants.remove(*id);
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
