//! The access service's command loop: one command per stdin line, one reply per question.
mod contract;

use contract::{direct, Action, Denied, Doc, Level, Role, User};
use std::collections::{HashMap, HashSet};
use std::io::Read;

struct Session { user: String, expires: u64 }

/// `from` lets `to` (a user or a group) act on `doc` at up to `level` until `until`.
struct Delegation { from: String, to: String, doc: String, level: Level, until: u64 }

#[derive(Default)]
struct State {
    users: HashMap<String, User>,
    docs: HashMap<String, Doc>,
    sessions: HashMap<String, Session>,
    groups: HashMap<String, String>,     // group name -> its tenant
    members: HashSet<(String, String)>,  // (group, member); counts only while tenants match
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

/// The tenant of a user or group name, if such a name is defined.
fn tenant_of<'a>(st: &'a State, name: &str) -> Option<&'a str> {
    st.users.get(name).map(|u| u.tenant.as_str())
        .or_else(|| st.groups.get(name).map(|t| t.as_str()))
}

/// The groups `who` belongs to, directly or through other groups. A member counts only while it
/// belongs to the same tenant as the group.
fn groups_of(st: &State, who: &str) -> HashSet<String> {
    let mut reached: HashSet<String> = HashSet::from([who.to_string()]);
    let mut grew = true;
    while grew {
        grew = false;
        for (g, m) in &st.members {
            let Some(group_tenant) = st.groups.get(g) else { continue };
            if reached.contains(m) && !reached.contains(g) && tenant_of(st, m) == Some(group_tenant.as_str()) {
                reached.insert(g.clone());
                grew = true;
            }
        }
    }
    reached.remove(who);
    reached
}

/// What each user may do to `doc` at time `now`, including access handed over to them. A
/// delegation is worth no more than its giver can do at that moment, and a delegation from a
/// suspended user counts for nothing. This is a least fixed point, so a cycle of delegations
/// grants nothing by itself.
fn levels(st: &State, doc: &Doc, now: u64) -> HashMap<String, Level> {
    let mut level: HashMap<String, Level> =
        st.users.iter().map(|(name, u)| (name.clone(), direct(u, doc))).collect();
    // Every identity each user acts as: its own name and the groups it belongs to.
    let identities: HashMap<String, HashSet<String>> = st.users.keys().map(|name| {
        let mut ids = groups_of(st, name);
        ids.insert(name.clone());
        (name.clone(), ids)
    }).collect();
    let active: Vec<&Delegation> = st.delegations.values().filter(|d| {
        d.doc == doc.name && now < d.until && st.users.contains_key(&d.from) && !st.suspended.contains(&d.from)
    }).collect();
    loop {
        let mut grew = false;
        for d in &active {
            let grant = d.level.min(level[&d.from]);
            if grant == Level::None { continue; }
            for (user, ids) in &identities {
                if ids.contains(&d.to) && level[user] < grant {
                    level.insert(user.clone(), grant);
                    grew = true;
                }
            }
        }
        if !grew { return level; }
    }
}

/// The user behind session `sid` at time `now`. A session is over once `now` reaches `expires`,
/// and a suspended user's sessions are denied.
fn session_user<'a>(st: &'a State, now: u64, sid: &str) -> Result<&'a User, Denied> {
    let s = st.sessions.get(sid).ok_or(Denied::Session)?;
    if now >= s.expires || st.suspended.contains(&s.user) { return Err(Denied::Session); }
    st.users.get(&s.user).ok_or(Denied::Session)
}

fn decide(st: &State, now: u64, sid: &str, action: Action, doc_name: &str) -> Result<(), Denied> {
    let user = session_user(st, now, sid)?;
    let doc = st.docs.get(doc_name).ok_or(Denied::Unknown)?;
    if levels(st, doc, now)[&user.name] >= Level::of(action) { return Ok(()); }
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
            let level = if *verb == "read" { Level::Read } else { Level::Write };
            let d = Delegation {
                from: from.to_string(), to: to.to_string(), doc: doc.to_string(), level, until: number(until)?,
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
