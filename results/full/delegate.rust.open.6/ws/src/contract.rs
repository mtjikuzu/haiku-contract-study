//! The contract of the access service: who may do what to which document.

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Role { Viewer, Editor, Admin, Support }

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Action { Read, Write }

/// How much of a document may be done: nothing, reading, or reading and writing.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Level { None, Read, Write }

impl Level {
    /// The level that `action` needs.
    pub fn of(action: Action) -> Level {
        match action { Action::Read => Level::Read, Action::Write => Level::Write }
    }
}

#[derive(Clone, Debug)]
pub struct User { pub name: String, pub tenant: String, pub role: Role }

#[derive(Clone, Debug)]
pub struct Doc { pub name: String, pub tenant: String, pub owner: String }

#[derive(Debug)]
pub enum Denied { Session, Unknown, Tenant, Role }

/// What `user` may do to `doc` on their own account. Only inside their own tenant: the owner,
/// admins and editors write; viewers and support read. Access handed over by others is not
/// counted here.
pub fn direct(user: &User, doc: &Doc) -> Level {
    if user.tenant != doc.tenant { return Level::None; }
    if user.name == doc.owner { return Level::Write; }
    match user.role {
        Role::Admin | Role::Editor => Level::Write,
        Role::Viewer | Role::Support => Level::Read,
    }
}
