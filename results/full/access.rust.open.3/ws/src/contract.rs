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

/// Decide whether `user` may do `action` to `doc`. Only ever called for a user and a document
/// of the same tenant. `shared` says the document was shared with the user for writing.
/// Support staff in their own tenant are like viewers. This is a pure decision: no input or output.
pub fn authorize(user: &User, doc: &Doc, action: Action, shared: bool) -> Result<(), Denied> {
    assert!(user.tenant == doc.tenant, "authorize: user and document must share a tenant");
    if user.role == Role::Admin || user.name == doc.owner { return Ok(()); }
    if action == Action::Write && shared { return Ok(()); }
    match action {
        Action::Read => Ok(()),
        Action::Write if user.role == Role::Editor => Ok(()),
        Action::Write => Err(Denied::Role),
    }
}
