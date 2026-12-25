package main

import "errors"

// The contract of the access service: who may do what to which document.

type Role int

const (
	Viewer Role = iota
	Editor
	Admin
	Support
)

type Action int

const (
	Read Action = iota
	Write
)

type User struct {
	Name, Tenant string
	Role         Role
}

type Doc struct {
	Name, Tenant, Owner string
	Shared              map[string]bool // users who may also write the document (set by share)
}

var (
	ErrSession = errors.New("session")
	ErrUnknown = errors.New("unknown")
	ErrTenant  = errors.New("tenant")
	ErrRole    = errors.New("role")
)

// Authorize decides whether user may do action to doc. Only ever called for a user and a
// document of the same tenant. This is a pure decision: it does no input or output.
// Support staff in their own tenant are treated like viewers.
func Authorize(user User, doc Doc, action Action) error {
	if user.Tenant != doc.Tenant {
		panic("Authorize: user and document must share a tenant")
	}
	if user.Role == Admin || user.Name == doc.Owner {
		return nil
	}
	if action == Read || user.Role == Editor || doc.Shared[user.Name] {
		return nil
	}
	return ErrRole
}

// Cross decides whether user may do action to doc when they belong to another tenant. Only
// support staff may do this, and only read, and only while the document's tenant has a running
// grant (granted). Everything else is ErrTenant. Only ever called for a user and a document of
// different tenants. This is a pure decision: it does no input or output.
func Cross(user User, doc Doc, action Action, granted bool) error {
	if user.Tenant == doc.Tenant {
		panic("Cross: user and document must be in different tenants")
	}
	if user.Role == Support && action == Read && granted {
		return nil
	}
	return ErrTenant
}
