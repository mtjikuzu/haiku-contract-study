//! The access service's command loop: one command per stdin line, one reply per question.
mod contract;

use contract::{Action, Delegation, Denied, Directory, Doc, Role, Session, User};
use std::io::Read;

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

fn action_of(verb: &str) -> Action { if verb == "read" { Action::Read } else { Action::Write } }

/// One command. Returns the reply line, or an empty string when there is nothing to say.
fn step(st: &mut Directory, line: &str) -> Result<String, Fault> {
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
            st.decide(number(now)?, sid, action_of(verb), doc)?;
            Ok("allow".to_string())
        }
        _ => Err(Fault::Command),
    }
}

fn run(input: &str) -> String {
    let mut st = Directory::default();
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
