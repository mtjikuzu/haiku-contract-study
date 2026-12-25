//! The access service's command loop: one command per stdin line, one reply per question.
mod contract;

use contract::{authorize, Action, Denied, Doc, Role, User};
use std::collections::{HashMap, HashSet};
use std::io::Read;

struct Session { user: String, expires: u64 }

struct Group { tenant: String }

/// `from` lets `to` (a user or a group) act on `doc` with `level` until `until`.
struct Delegation { from: String, to: String, doc: String, level: Action, until: u64 }

#[derive(Default)]
struct State {
    users: HashMap<String, User>,
    docs: HashMap<String, Doc>,
    sessions: HashMap<String, Session>,
    groups: HashMap<String, Group>,
    /// Group name -> names of its members. Names are resolved when they are needed, not when added.
    members: HashMap<String, HashSet<String>>,
    suspended: HashSet<String>,
    delegations: HashMap<String, Delegation>,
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

/// Add to `out` the users counted as members of group `g`: direct members of the same tenant,
/// and, through groups that are members of the same tenant, their members too.
fn group_users(st: &State, g: &str, out: &mut HashSet<String>, seen: &mut HashSet<String>) {
    let Some(group) = st.groups.get(g) else { return };
    if !seen.insert(g.to_string()) { return; }
    let Some(members) = st.members.get(g) else { return };
    for m in members {
        if let Some(u) = st.users.get(m) {
            if u.tenant == group.tenant { out.insert(m.clone()); }
        } else if let Some(sub) = st.groups.get(m) {
            if sub.tenant == group.tenant { group_users(st, m, out, seen); }
        }
    }
}

/// The users a delegation target stands for: the user itself, or every user counted in the group.
fn reach(st: &State, target: &str) -> HashSet<String> {
    let mut out = HashSet::new();
    if st.users.contains_key(target) {
        out.insert(target.to_string());
    } else {
        group_users(st, target, &mut out, &mut HashSet::new());
    }
    out
}

/// Every user who may do `action` to `doc` at time `now`: by role or ownership in the document's
/// tenant, or through a delegation whose giver can do the action at that moment. Delegations are
/// followed until nothing new is added, so chains and cycles are handled.
fn capable(st: &State, doc: &Doc, action: Action, now: u64) -> HashSet<String> {
    let mut set: HashSet<String> = st.users.values()
        .filter(|u| u.tenant == doc.tenant && authorize(u, doc, action).is_ok())
        .map(|u| u.name.clone())
        .collect();
    loop {
        let mut grew = false;
        for d in st.delegations.values() {
            let covers = d.level == Action::Write || action == Action::Read;
            if !covers || d.doc != doc.name || now >= d.until { continue; }
            if st.suspended.contains(&d.from) || !set.contains(&d.from) { continue; }
            for u in reach(st, &d.to) { grew |= set.insert(u); }
        }
        if !grew { return set; }
    }
}

fn decide(st: &State, now: u64, sid: &str, action: Action, doc_name: &str) -> Result<(), Denied> {
    let user = session_user(st, now, sid)?;
    let doc = st.docs.get(doc_name).ok_or(Denied::Unknown)?;
    if capable(st, doc, action, now).contains(&user.name) { return Ok(()); }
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
            st.members.entry(group.to_string()).or_default().insert(member.to_string());
            Ok(String::new())
        }
        ["leave", group, member] => {
            if let Some(m) = st.members.get_mut(*group) { m.remove(*member); }
            Ok(String::new())
        }
        ["delegate", id, from, to, doc, verb @ ("read" | "write"), until] => {
            let level = if *verb == "read" { Action::Read } else { Action::Write };
            let d = Delegation { from: from.to_string(), to: to.to_string(), doc: doc.to_string(), level, until: number(until)? };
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
