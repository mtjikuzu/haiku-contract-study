//! The access service's command loop: one command per stdin line, one reply per question.
mod contract;

use contract::{authorize, Action, Denied, Doc, Role, User};
use std::collections::{HashMap, HashSet};
use std::io::Read;

struct Session { user: String, expires: u64 }

/// A user FROM lets TO (a user or a group) act on `doc` at `level` until `until`.
struct Delegation { from: String, to: String, doc: String, level: Action, until: u64 }

#[derive(Default)]
struct State {
    users: HashMap<String, User>,
    docs: HashMap<String, Doc>,
    sessions: HashMap<String, Session>,
    /// Group name -> tenant.
    groups: HashMap<String, String>,
    /// (group, member) pairs; a member is a user or a group.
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

fn level_of(s: &str) -> Result<Action, Fault> {
    match s {
        "read" => Ok(Action::Read),
        "write" => Ok(Action::Write),
        _ => Err(Fault::Command),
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

/// The tenant a name belongs to: a user's tenant, or a group's tenant. None if the name is undefined.
fn tenant_of<'a>(st: &'a State, name: &str) -> Option<&'a str> {
    st.users.get(name).map(|u| u.tenant.as_str())
        .or_else(|| st.groups.get(name).map(|t| t.as_str()))
}

/// `who` together with every group it is part of, directly or through other groups. A member
/// counts for a group only while both belong to the same tenant.
fn principals_of(st: &State, who: &str) -> HashSet<String> {
    let mut set = HashSet::new();
    set.insert(who.to_string());
    let mut work = vec![who.to_string()];
    while let Some(m) = work.pop() {
        let Some(mt) = tenant_of(st, &m) else { continue };
        for (g, member) in &st.members {
            if *member != m || st.groups.get(g).map(|t| t.as_str()) != Some(mt) { continue; }
            if set.insert(g.clone()) { work.push(g.clone()); }
        }
    }
    set
}

/// Whether a user named `who` may do `action` to `doc` at `now`, by role or ownership in the
/// document's tenant, or through a live delegation whose giver may do the same at that moment.
/// `seen` holds the users already being examined, so cycles of delegations end.
fn can(st: &State, now: u64, who: &str, action: Action, doc: &Doc, seen: &mut HashSet<String>) -> bool {
    if !seen.insert(who.to_string()) { return false; }
    if let Some(u) = st.users.get(who) {
        if u.tenant == doc.tenant && authorize(u, doc, action).is_ok() { return true; }
    }
    let principals = principals_of(st, who);
    st.delegations.values().any(|d| {
        d.doc == doc.name
            && now < d.until
            && (d.level == Action::Write || action == Action::Read)
            && principals.contains(&d.to)
            && !st.suspended.contains(&d.from)
            && can(st, now, &d.from, action, doc, seen)
    })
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
            st.members.insert((group.to_string(), member.to_string()));
            Ok(String::new())
        }
        ["leave", group, member] => {
            st.members.remove(&(group.to_string(), member.to_string()));
            Ok(String::new())
        }
        ["delegate", id, from, to, doc, verb, until] => {
            let level = level_of(verb)?;
            let d = Delegation {
                from: from.to_string(), to: to.to_string(), doc: doc.to_string(),
                level, until: number(until)?,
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
