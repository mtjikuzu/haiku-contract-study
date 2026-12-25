package main

// Groups, delegations and suspensions: the parts of access that come from other users and
// groups rather than from a user's own role or ownership.

type Group struct{ Name, Tenant string }

// Delegation lets From act on Doc until Until, as far as From itself can act at that time.
// Write also covers reading.
type Delegation struct {
	From, To, Doc string
	Write         bool
	Until         uint64
}

// tenantOf returns the tenant of a user or a group. Names are never both, so the order does not matter.
func (st *State) tenantOf(name string) (string, bool) {
	if u, ok := st.Users[name]; ok {
		return u.Tenant, true
	}
	if g, ok := st.Groups[name]; ok {
		return g.Tenant, true
	}
	return "", false
}

// counts reports whether member is currently a member of group: it was joined, and it belongs to
// the same tenant as the group.
func (st *State) counts(group, member string) bool {
	g, ok := st.Groups[group]
	if !ok || !st.Members[group][member] {
		return false
	}
	t, ok := st.tenantOf(member)
	return ok && t == g.Tenant
}

// groupsOf returns every group name is part of, directly or through groups it is in.
func (st *State) groupsOf(name string) map[string]bool {
	found := map[string]bool{}
	queue := []string{name}
	for len(queue) > 0 {
		m := queue[0]
		queue = queue[1:]
		for g := range st.Groups {
			if !found[g] && st.counts(g, m) {
				found[g] = true
				queue = append(queue, g)
			}
		}
	}
	return found
}

// allowed reports whether user may do action to doc at time now, by any way at all: its own role or
// ownership, or a delegation chain that leads back to a user who has it. Only the user's own
// tenant gives a role, so a user of another tenant gets in through delegations alone.
func (st *State) allowed(now uint64, user User, doc Doc, action Action) bool {
	seen := map[string]bool{user.Name: true}
	queue := []string{user.Name}
	for len(queue) > 0 {
		name := queue[0]
		queue = queue[1:]
		u, ok := st.Users[name]
		if !ok || st.Suspended[name] {
			// A suspended user's handed-over access does not count.
			continue
		}
		if u.Tenant == doc.Tenant && Authorize(u, doc, action) == nil {
			return true
		}
		principals := st.groupsOf(name)
		principals[name] = true
		for _, d := range st.Delegations {
			if d.Doc != doc.Name || now >= d.Until || (action == Write && !d.Write) {
				continue
			}
			if principals[d.To] && !seen[d.From] {
				seen[d.From] = true
				queue = append(queue, d.From)
			}
		}
	}
	return false
}
