//! The contract of the access service: who may do what to which document.

use std::collections::HashSet;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Role { Viewer, Editor, Admin, Support }

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Action { Read, Write }

#[derive(Clone, Debug)]
pub struct User { pub name: String, pub tenant: String, pub role: Role }

#[derive(Clone, Debug)]
pub struct Doc { pub name: String, pub tenant: String, pub owner: String, pub writers: HashSet<String> }

#[derive(Debug)]
pub enum Denied { Session, Unknown, Tenant, Role }

/// Decide whether `user` may do `action` to `doc`. Only ever called for a user and a document
/// of the same tenant. This is a pure decision: it does no input or output.
/// Support staff are viewers here: they read, and they write only when shared in.
pub fn authorize(user: &User, doc: &Doc, action: Action) -> Result<(), Denied> {
    assert!(user.tenant == doc.tenant, "authorize: user and document must share a tenant");
    if user.role == Role::Admin || user.name == doc.owner { return Ok(()); }
    match action {
        Action::Read => Ok(()),
        Action::Write if user.role == Role::Editor || doc.writers.contains(&user.name) => Ok(()),
        Action::Write => Err(Denied::Role),
    }
}

/// Decide `user`'s `action` on `doc` when they belong to another tenant. Only support staff may
/// read across tenants, and only while the document's tenant has a running grant (`granted`).
/// Writes across tenants are always denied.
pub fn authorize_across(user: &User, doc: &Doc, action: Action, granted: bool) -> Result<(), Denied> {
    assert!(user.tenant != doc.tenant, "authorize_across: user and document must differ in tenant");
    if user.role == Role::Support && action == Action::Read && granted { Ok(()) } else { Err(Denied::Tenant) }
}
