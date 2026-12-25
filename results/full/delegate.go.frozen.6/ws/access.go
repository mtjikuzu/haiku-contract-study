package main

// Groups, delegations and what they hand over. Nothing is stored in derived form: every answer
// is worked out from the state at the moment it is asked, so a change upstream (a leave, a
// revoke, an expiry, a suspension, a tenant change) takes effect at once.

type Group struct{ Name, Tenant string }

// Delegation says that user From lets To (a user or a group) act on Doc at Level until Until.
type Delegation struct {
	From, To, Doc string
	Level         Action
	Until         uint64
}

// capKey is one thing a user may do to one document.
type capKey struct {
	User, Doc string
	Action    Action
}

// groupsOf returns the groups that user belongs to, directly or through other groups. A member
// counts for a group only while it belongs to the same tenant as the group.
func groupsOf(st *State, user string) map[string]bool {
	type node struct{ name, tenant string }
	seen := map[string]bool{}
	u, ok := st.Users[user]
	if !ok {
		return seen
	}
	queue := []node{{u.Name, u.Tenant}}
	for len(queue) > 0 {
		n := queue[0]
		queue = queue[1:]
		for g, members := range st.Joins {
			grp, ok := st.Groups[g]
			if !ok || seen[g] || !members[n.name] || grp.Tenant != n.tenant {
				continue
			}
			seen[g] = true
			queue = append(queue, node{g, grp.Tenant})
		}
	}
	return seen
}

// granted returns the actions that delegations hand over at time now. A delegation passes on
// only what its giver can do at that moment, so the set is built up until nothing changes. Sets
// only grow, so this ends, and a cycle of delegations grants nothing that no one holds on their own.
func granted(st *State, now uint64) map[capKey]bool {
	memberOf := make(map[string]map[string]bool, len(st.Users))
	for name := range st.Users {
		memberOf[name] = groupsOf(st, name)
	}
	caps := map[capKey]bool{}
	for changed := true; changed; {
		changed = false
		for _, d := range st.Delegations {
			if now >= d.Until || st.Suspended[d.From] {
				continue
			}
			from, ok := st.Users[d.From]
			doc, dok := st.Docs[d.Doc]
			if !ok || !dok {
				continue
			}
			acts := []Action{Read}
			if d.Level == Write {
				acts = append(acts, Write) // write covers reading too
			}
			for _, a := range acts {
				if !allowed(from, doc, a, caps) {
					continue
				}
				for name := range st.Users {
					if name != d.To && !memberOf[name][d.To] {
						continue
					}
					k := capKey{name, doc.Name, a}
					if !caps[k] {
						caps[k] = true
						changed = true
					}
				}
			}
		}
	}
	return caps
}

// allowed reports whether user may do action to doc, by role, by owning the document, or through
// what has been handed over (caps, from granted).
func allowed(user User, doc Doc, action Action, caps map[capKey]bool) bool {
	if user.Tenant == doc.Tenant && Authorize(user, doc, action) == nil {
		return true
	}
	return caps[capKey{user.Name, doc.Name, action}]
}
