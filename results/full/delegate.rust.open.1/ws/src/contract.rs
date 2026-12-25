//! The contract of the access service: who may do what to which document.

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Role { Viewer, Editor, Admin, Support }

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Action { Read, Write }

/// What someone may do to a document. Ordered: a higher level includes the lower ones.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Level { None, Read, Write }

#[derive(Clone, Debug)]
pub struct User { pub name: String, pub tenant: String, pub role: Role }

#[derive(Clone, Debug)]
pub struct Doc { pub name: String, pub tenant: String, pub owner: String }

#[derive(Debug)]
pub enum Denied { Session, Unknown, Tenant, Role }

/// What `user` may do to `doc` on their own: by role or by owning the document. Only the user's
/// own tenant counts, so a user of another tenant gets nothing from this alone.
pub fn base_level(user: &User, doc: &Doc) -> Level {
    if user.tenant != doc.tenant { return Level::None; }
    let owns = user.name == doc.owner;
    if user.role == Role::Admin || user.role == Role::Editor || owns { Level::Write } else { Level::Read }
}

/// The level an action needs.
pub fn needed(action: Action) -> Level {
    match action { Action::Read => Level::Read, Action::Write => Level::Write }
}
