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

// Doc is a document. Shared holds the users (of the document's own tenant) that were granted
// write access with share.
type Doc struct {
	Name, Tenant, Owner string
	Shared              map[string]bool
}

var (
	ErrSession = errors.New("session")
	ErrUnknown = errors.New("unknown")
	ErrTenant  = errors.New("tenant")
	ErrRole    = errors.New("role")
)

// Authorize decides whether user may do action to doc. Only ever called for a user and a
// document of the same tenant. This is a pure decision: it does no input or output.
func Authorize(user User, doc Doc, action Action) error {
	if user.Tenant != doc.Tenant {
		panic("Authorize: user and document must share a tenant")
	}
	if user.Role == Admin || user.Name == doc.Owner || doc.Shared[user.Name] {
		return nil
	}
	if action == Read || user.Role == Editor {
		return nil
	}
	return ErrRole
}
