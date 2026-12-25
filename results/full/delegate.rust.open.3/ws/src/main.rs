//! The access service's command loop: one command per stdin line, one reply per question.
mod contract;

use contract::{own_right, Action, Denied, Doc, Role, User};
use std::collections::{HashMap, HashSet};
use std::io::Read;

struct Session { user: String, expires: u64 }

struct Group { tenant: String }

/// `from` lets `to` (a user or a group) act on `doc` until `until`. `write` also covers reading.
struct Delegation { from: String, to: String, doc: String, write: bool, until: u64 }

#[derive(Default)]
struct State {
    users: HashMap<String, User>,
    docs: HashMap<String, Doc>,
    sessions: HashMap<String, Session>,
    groups: HashMap<String, Group>,
    /// (group, member). Kept even while the member is in another tenant, so it counts again if that changes.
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

fn number(s: &str) -> Result<u64, Fault> { s.parse().map_err(|_| Fault::Command) }

/// The user behind session `sid` at time `now`. A session is over once `now` reaches `expires`,
/// and a suspended user's sessions are over.
fn session_user<'a>(st: &'a State, now: u64, sid: &str) -> Result<&'a User, Denied> {
    let s = st.sessions.get(sid).ok_or(Denied::Session)?;
    if now >= s.expires || st.suspended.contains(&s.user) { return Err(Denied::Session); }
    st.users.get(&s.user).ok_or(Denied::Session)
}

/// The users in group `g`. A member counts only while it has the same tenant as the group it is
/// directly in; a member group brings its own members along.
fn group_users(st: &State, g: &str) -> HashSet<String> {
    let mut users = HashSet::new();
    let mut seen = HashSet::new();
    let mut todo = vec![g.to_string()];
    while let Some(cur) = todo.pop() {
        if !seen.insert(cur.clone()) { continue; }
        let Some(tenant) = st.groups.get(&cur).map(|x| &x.tenant) else { continue };
        for (_, m) in st.members.iter().filter(|(c, _)| *c == cur) {
            if let Some(u) = st.users.get(m) {
                if &u.tenant == tenant { users.insert(m.clone()); }
            } else if let Some(sub) = st.groups.get(m) {
                if &sub.tenant == tenant { todo.push(m.clone()); }
            }
        }
    }
    users
}

/// Every user who may do `action` to `doc` at time `now`: by role or ownership, or through a
/// delegation from someone who may do it themselves. Suspended users are never in the result,
/// so what they hand over does not count.
fn holders(st: &State, now: u64, doc: &Doc, action: Action) -> HashSet<String> {
    let mut have: HashSet<String> = st.users.values()
        .filter(|u| !st.suspended.contains(&u.name) && own_right(u, doc, action))
        .map(|u| u.name.clone())
        .collect();
    loop {
        let mut grew = false;
        for d in st.delegations.values() {
            if d.doc != doc.name || now >= d.until || (action == Action::Write && !d.write) { continue; }
            if !have.contains(&d.from) { continue; }
            let targets = if st.users.contains_key(&d.to) {
                HashSet::from([d.to.clone()])
            } else {
                group_users(st, &d.to)
            };
            for t in targets {
                if !st.suspended.contains(&t) && have.insert(t) { grew = true; }
            }
        }
        if !grew { return have; }
    }
}

fn decide(st: &State, now: u64, sid: &str, action: Action, doc_name: &str) -> Result<(), Denied> {
    let user = session_user(st, now, sid)?;
    let doc = st.docs.get(doc_name).ok_or(Denied::Unknown)?;
    if holders(st, now, doc, action).contains(&user.name) { return Ok(()); }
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
        ["join", g, m] => {
            st.members.insert((g.to_string(), m.to_string()));
            Ok(String::new())
        }
        ["leave", g, m] => {
            st.members.remove(&(g.to_string(), m.to_string()));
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
        ["suspend", u] => {
            st.suspended.insert(u.to_string());
            Ok(String::new())
        }
        ["resume", u] => {
            st.suspended.remove(*u);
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
