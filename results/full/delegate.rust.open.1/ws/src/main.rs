//! The access service's command loop: one command per stdin line, one reply per question.
mod contract;

use contract::{base_level, needed, Action, Denied, Doc, Level, Role, User};
use std::collections::{HashMap, HashSet};
use std::io::Read;

struct Session { user: String, expires: u64 }

/// `from` lets `to` (a user or a group) act on `doc` at up to `level`, until `until`.
struct Delegation { from: String, to: String, doc: String, level: Level, until: u64 }

#[derive(Default)]
struct State {
    users: HashMap<String, User>,
    docs: HashMap<String, Doc>,
    sessions: HashMap<String, Session>,
    /// group name -> tenant
    groups: HashMap<String, String>,
    /// (group, member) pairs; a member is a user or a group
    joins: HashSet<(String, String)>,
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
/// and a suspended user's sessions are denied.
fn session_user<'a>(st: &'a State, now: u64, sid: &str) -> Result<&'a User, Denied> {
    let s = st.sessions.get(sid).ok_or(Denied::Session)?;
    if now >= s.expires { return Err(Denied::Session); }
    if st.suspended.contains(&s.user) { return Err(Denied::Session); }
    st.users.get(&s.user).ok_or(Denied::Session)
}

/// Every group `user` is part of, directly or through other groups. A member counts only while it
/// has the same tenant as the group it is a member of.
fn groups_of(st: &State, user: &User) -> HashSet<String> {
    let mut found = HashSet::new();
    let mut todo = Vec::new();
    for (g, m) in &st.joins {
        if m == &user.name && st.groups.get(g) == Some(&user.tenant) && found.insert(g.clone()) {
            todo.push(g.clone());
        }
    }
    while let Some(g) = todo.pop() {
        for (p, m) in &st.joins {
            let same_tenant = st.groups.get(p).is_some() && st.groups.get(p) == st.groups.get(&g);
            if m == &g && same_tenant && found.insert(p.clone()) {
                todo.push(p.clone());
            }
        }
    }
    found
}

/// The level each user holds on `doc` at time `now`: their own role or ownership, plus whatever
/// has been handed to them, directly or through a group, by users who hold it at that moment.
/// A delegation can never give more than its giver holds, so this is the least fixed point.
fn levels(st: &State, now: u64, doc: &Doc) -> HashMap<String, Level> {
    let mut held: HashMap<String, Level> =
        st.users.values().map(|u| (u.name.clone(), base_level(u, doc))).collect();
    let grants: Vec<(String, Level, Vec<String>)> = st.delegations.values()
        .filter(|d| d.doc == doc.name && now < d.until && !st.suspended.contains(&d.from))
        .map(|d| {
            let covered = st.users.values()
                .filter(|u| d.to == u.name || groups_of(st, u).contains(&d.to))
                .map(|u| u.name.clone())
                .collect();
            (d.from.clone(), d.level, covered)
        })
        .collect();
    loop {
        let mut changed = false;
        for (from, level, covered) in &grants {
            let given = std::cmp::min(*level, held.get(from).copied().unwrap_or(Level::None));
            for u in covered {
                if let Some(h) = held.get_mut(u) {
                    if given > *h { *h = given; changed = true; }
                }
            }
        }
        if !changed { return held; }
    }
}

fn decide(st: &State, now: u64, sid: &str, action: Action, doc_name: &str) -> Result<(), Denied> {
    let user = session_user(st, now, sid)?;
    let doc = st.docs.get(doc_name).ok_or(Denied::Unknown)?;
    let held = levels(st, now, doc).get(&user.name).copied().unwrap_or(Level::None);
    if held >= needed(action) { return Ok(()); }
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
            st.joins.insert((group.to_string(), member.to_string()));
            Ok(String::new())
        }
        ["leave", group, member] => {
            st.joins.remove(&(group.to_string(), member.to_string()));
            Ok(String::new())
        }
        ["delegate", id, from, to, doc, verb @ ("read" | "write"), until] => {
            let level = if *verb == "read" { Level::Read } else { Level::Write };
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
