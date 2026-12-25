//! The contract of the access service: who may do what to which document.
use std::collections::{HashMap, HashSet};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Role { Viewer, Editor, Admin, Support }

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Action { Read, Write }

#[derive(Clone, Debug)]
pub struct User { pub name: String, pub tenant: String, pub role: Role }

#[derive(Clone, Debug)]
pub struct Doc { pub name: String, pub tenant: String, pub owner: String }

#[derive(Debug)]
pub enum Denied { Session, Unknown, Tenant, Role }

pub struct Session { pub user: String, pub expires: u64 }

/// `from` lets `to` (a user or a group) act on `doc` with `action` until `until`.
pub struct Delegation { pub from: String, pub to: String, pub doc: String, pub action: Action, pub until: u64 }

/// Everything the service knows: names, memberships, suspensions, sessions and delegations.
#[derive(Default)]
pub struct Directory {
    pub users: HashMap<String, User>,
    /// Group name to its tenant.
    pub groups: HashMap<String, String>,
    /// Group name to the names (users or groups) joined to it. Membership is kept even when
    /// the names are not defined yet, and counts only once they are.
    pub members: HashMap<String, HashSet<String>>,
    pub suspended: HashSet<String>,
    pub docs: HashMap<String, Doc>,
    pub sessions: HashMap<String, Session>,
    pub delegations: HashMap<String, Delegation>,
}

/// What `user` may do to `doc` by its own tenant, role or ownership. Other tenants get nothing here.
fn own_access(user: &User, doc: &Doc, action: Action) -> bool {
    if user.tenant != doc.tenant { return false; }
    match action {
        Action::Read => true,
        Action::Write => user.role == Role::Admin || user.role == Role::Editor || user.name == doc.owner,
    }
}

impl Directory {
    fn tenant_of(&self, name: &str) -> Option<&str> {
        self.users.get(name).map(|u| u.tenant.as_str())
            .or_else(|| self.groups.get(name).map(|t| t.as_str()))
    }

    /// The users that `name` (a user, or a group) stands for. A member of a group counts only
    /// while it has the group's tenant; a group inside a group passes its members on the same way.
    fn recipients(&self, name: &str) -> HashSet<String> {
        let mut out = HashSet::new();
        if self.users.contains_key(name) {
            out.insert(name.to_string());
            return out;
        }
        let mut seen = HashSet::new();
        let mut stack = vec![name.to_string()];
        while let Some(g) = stack.pop() {
            if !seen.insert(g.clone()) { continue; }
            let Some(tenant) = self.groups.get(&g) else { continue };
            for m in self.members.get(&g).into_iter().flatten() {
                if self.tenant_of(m) != Some(tenant.as_str()) { continue; }
                if self.users.contains_key(m) { out.insert(m.clone()); } else { stack.push(m.clone()); }
            }
        }
        out
    }

    /// Whether `who` may do `action` to `doc` at `now`. Walks back over the delegations to `who`:
    /// a delegate may do only what its giver can do, so a write delegation carries a write only
    /// if the giver can write, and any delegation carries a read only if the giver can read.
    /// Delegations from suspended users do not count.
    fn reaches(&self, now: u64, who: &str, action: Action, doc: &Doc) -> bool {
        let mut seen = HashSet::new();
        let mut stack = vec![who.to_string()];
        while let Some(p) = stack.pop() {
            if !seen.insert(p.clone()) { continue; }
            if self.users.get(&p).is_some_and(|u| own_access(u, doc, action)) { return true; }
            for d in self.delegations.values() {
                if d.doc != doc.name || now >= d.until { continue; }
                if action == Action::Write && d.action != Action::Write { continue; }
                if self.suspended.contains(&d.from) { continue; }
                if self.recipients(&d.to).contains(&p) { stack.push(d.from.clone()); }
            }
        }
        false
    }

    /// Decide one question: the session must be live and its user not suspended, the document
    /// must exist, and then the user needs access through its own rights or a delegation.
    pub fn decide(&self, now: u64, sid: &str, action: Action, doc_name: &str) -> Result<(), Denied> {
        let s = self.sessions.get(sid).ok_or(Denied::Session)?;
        if now >= s.expires || self.suspended.contains(&s.user) { return Err(Denied::Session); }
        let user = self.users.get(&s.user).ok_or(Denied::Session)?;
        let doc = self.docs.get(doc_name).ok_or(Denied::Unknown)?;
        if self.reaches(now, &user.name, action, doc) { return Ok(()); }
        if user.tenant != doc.tenant { Err(Denied::Tenant) } else { Err(Denied::Role) }
    }
}
