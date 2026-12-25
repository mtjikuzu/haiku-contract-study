//! The contract of the access service: who may do what to which document.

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

/// Whether `user` may do `action` to `doc` on their own strength: by role, or by owning the document.
/// Only a user of the document's tenant has such a right; anyone else needs a delegation.
/// This is a pure decision: it does no input or output.
pub fn own_right(user: &User, doc: &Doc, action: Action) -> bool {
    if user.tenant != doc.tenant { return false; }
    if user.role == Role::Admin || user.name == doc.owner { return true; }
    match action {
        Action::Read => true,
        Action::Write => user.role == Role::Editor,
    }
}
