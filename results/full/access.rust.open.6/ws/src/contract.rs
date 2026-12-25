//! The contract of the access service: who may do what to which document.

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Role { Viewer, Editor, Admin, Support }

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Action { Read, Write }

#[derive(Clone, Debug)]
pub struct User { pub name: String, pub tenant: String, pub role: Role }

#[derive(Clone, Debug)]
pub struct Doc { pub name: String, pub tenant: String, pub owner: String, pub shared: Vec<String> }

#[derive(Debug)]
pub enum Denied { Session, Unknown, Tenant, Role }

/// Decide whether `user` may do `action` to `doc`. Only ever called for a user and a document
/// of the same tenant. Support staff in their own tenant are treated as viewers.
/// This is a pure decision: it does no input or output.
pub fn authorize(user: &User, doc: &Doc, action: Action) -> Result<(), Denied> {
    assert!(user.tenant == doc.tenant, "authorize: user and document must share a tenant");
    if user.role == Role::Admin || user.name == doc.owner { return Ok(()); }
    match action {
        Action::Read => Ok(()),
        Action::Write if user.role == Role::Editor || doc.shared.contains(&user.name) => Ok(()),
        Action::Write => Err(Denied::Role),
    }
}
