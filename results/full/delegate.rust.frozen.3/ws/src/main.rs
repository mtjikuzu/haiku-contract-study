//! The access service's command loop: one command per stdin line, one reply per question.
mod contract;

use contract::{authorize, Action, Denied, Doc, Role, User};
use std::collections::{HashMap, HashSet};
use std::io::Read;

struct Session { user: String, expires: u64 }

/// A grant from user `from` to `to` (a user or a group) on `doc`, active while `now < until`.
/// `write` grants writing, which covers reading too; otherwise the grant is read only.
struct Delegation { from: String, to: String, doc: String, write: bool, until: u64 }

#[derive(Default)]
struct State {
    users: HashMap<String, User>,
    docs: HashMap<String, Doc>,
    sessions: HashMap<String, Session>,
    /// Group name -> tenant. Only defined groups have one.
    groups: HashMap<String, String>,
    /// Group name -> its members (users or groups), whether or not the group is defined yet.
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
/// and a suspended user's sessions are over.
fn session_user<'a>(st: &'a State, now: u64, sid: &str) -> Result<&'a User, Denied> {
    let s = st.sessions.get(sid).ok_or(Denied::Session)?;
    if now >= s.expires || st.suspended.contains(&s.user) { return Err(Denied::Session); }
    st.users.get(&s.user).ok_or(Denied::Session)
}

/// The tenant of a defined user or group.
fn tenant_of<'a>(st: &'a State, name: &str) -> Option<&'a str> {
    st.users.get(name).map(|u| u.tenant.as_str())
        .or_else(|| st.groups.get(name).map(|t| t.as_str()))
}

/// Everyone `who` stands for: `who` itself and every group `who` is in, directly or through
/// other groups. A member counts only while it has the same tenant as the group.
fn principals(st: &State, who: &str) -> HashSet<String> {
    let mut set = HashSet::from([who.to_string()]);
    loop {
        let mut grew = false;
        for (group, tenant) in &st.groups {
            if set.contains(group) { continue; }
            let inside = st.members.get(group).is_some_and(|ms| {
                ms.iter().any(|m| set.contains(m) && tenant_of(st, m) == Some(tenant.as_str()))
            });
            if inside {
                set.insert(group.clone());
                grew = true;
            }
        }
        if !grew { return set; }
    }
}

fn covers(write: bool, action: Action) -> bool { write || action == Action::Read }

/// Whether user `who` may do `action` on `doc` through access handed over to them.
/// `seen` holds the users already being checked, which stops cycles of delegations.
fn handed_over(st: &State, now: u64, who: &str, action: Action, doc: &Doc, seen: &mut HashSet<String>) -> bool {
    let mine = principals(st, who);
    for d in st.delegations.values() {
        if d.doc == doc.name && now < d.until && covers(d.write, action) && mine.contains(&d.to)
            && can(st, now, &d.from, action, doc, seen)
        {
            return true;
        }
    }
    false
}

/// Whether user `who` may do `action` on `doc` at `now`, by role, by ownership, or by access
/// handed over to them. A suspended user hands over nothing, so they can lend no access.
fn can(st: &State, now: u64, who: &str, action: Action, doc: &Doc, seen: &mut HashSet<String>) -> bool {
    if st.suspended.contains(who) || !seen.insert(who.to_string()) { return false; }
    let Some(user) = st.users.get(who) else { return false };
    if user.tenant == doc.tenant && authorize(user, doc, action).is_ok() { return true; }
    handed_over(st, now, who, action, doc, seen)
}

fn decide(st: &State, now: u64, sid: &str, action: Action, doc_name: &str) -> Result<(), Denied> {
    let user = session_user(st, now, sid)?;
    let doc = st.docs.get(doc_name).ok_or(Denied::Unknown)?;
    let own = if user.tenant == doc.tenant { authorize(user, doc, action) } else { Err(Denied::Tenant) };
    if own.is_ok() { return Ok(()); }
    if handed_over(st, now, &user.name, action, doc, &mut HashSet::new()) { return Ok(()); }
    own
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
            if let Some(ms) = st.members.get_mut(*group) { ms.remove(*member); }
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
