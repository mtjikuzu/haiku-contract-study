//! The access service's command loop: one command per stdin line, one reply per question.
mod contract;

use contract::{authorize, Action, Denied, Doc, Role, User};
use std::collections::{HashMap, HashSet};
use std::io::Read;

struct Session { user: String, expires: u64 }

/// A handover: user `from` lets `to` (a user or a group) act on `doc` until `until`.
struct Delegation { from: String, to: String, doc: String, write: bool, until: u64 }

#[derive(Default)]
struct State {
    users: HashMap<String, User>,
    docs: HashMap<String, Doc>,
    sessions: HashMap<String, Session>,
    /// Group name to its tenant.
    groups: HashMap<String, String>,
    /// Group name to its members, which are user or group names. Kept even when a member does not
    /// count (wrong tenant, or not defined yet).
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

/// The users who belong to group `g`, directly or through groups that are members of it. A member
/// counts only while it has the same tenant as the group it is in.
fn group_users(st: &State, g: &str) -> HashSet<String> {
    let mut users = HashSet::new();
    let mut seen = HashSet::from([g.to_string()]);
    let mut todo = vec![g.to_string()];
    while let Some(cur) = todo.pop() {
        let Some(tenant) = st.groups.get(&cur) else { continue };
        let Some(members) = st.members.get(&cur) else { continue };
        for m in members {
            if let Some(u) = st.users.get(m) {
                if &u.tenant == tenant { users.insert(m.clone()); }
            } else if let Some(t) = st.groups.get(m) {
                if t == tenant && seen.insert(m.clone()) { todo.push(m.clone()); }
            }
        }
    }
    users
}

/// The users a handover to `to` reaches: the user itself, or the members of the group.
fn targets(st: &State, to: &str) -> HashSet<String> {
    if st.users.contains_key(to) { HashSet::from([to.to_string()]) } else { group_users(st, to) }
}

/// Who may read and who may write `doc` at time `now`, as (read, write) sets of user names.
/// Everyone's own access comes from `authorize`, within the document's tenant. Handovers pass on
/// what the giver can do at that moment, so a handover never grants more than its giver has. The
/// sets are grown until nothing changes, which also settles handover cycles.
fn grants(st: &State, now: u64, doc: &Doc) -> (HashSet<String>, HashSet<String>) {
    let mut read = HashSet::new();
    let mut write = HashSet::new();
    for user in st.users.values() {
        if user.tenant != doc.tenant || st.suspended.contains(&user.name) { continue; }
        if authorize(user, doc, Action::Read).is_ok() { read.insert(user.name.clone()); }
        if authorize(user, doc, Action::Write).is_ok() { write.insert(user.name.clone()); }
    }
    // A suspended giver's handovers do not count, so they are left out here.
    let live: Vec<(&Delegation, HashSet<String>)> = st.delegations.values()
        .filter(|d| d.doc == doc.name && now < d.until && !st.suspended.contains(&d.from))
        .map(|d| (d, targets(st, &d.to)))
        .collect();
    loop {
        let mut changed = false;
        for (d, to) in &live {
            for t in to {
                if st.suspended.contains(t) { continue; }
                // Every level needs the giver to read. Write also needs the giver to write.
                let can_read = read.contains(&d.from);
                let can_write = d.write && write.contains(&d.from);
                if can_write && write.insert(t.clone()) { changed = true; }
                if (can_read || can_write) && read.insert(t.clone()) { changed = true; }
            }
        }
        if !changed { break; }
    }
    (read, write)
}

fn decide(st: &State, now: u64, sid: &str, action: Action, doc_name: &str) -> Result<(), Denied> {
    let user = session_user(st, now, sid)?;
    let doc = st.docs.get(doc_name).ok_or(Denied::Unknown)?;
    let (read, write) = grants(st, now, doc);
    let allowed = match action {
        Action::Read => read.contains(&user.name),
        Action::Write => write.contains(&user.name),
    };
    if allowed { return Ok(()); }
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
            if let Some(set) = st.members.get_mut(*group) { set.remove(*member); }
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
