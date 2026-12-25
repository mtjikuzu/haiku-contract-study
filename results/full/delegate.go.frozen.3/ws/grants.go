package main

// Delegation lets user From act on Doc for To (a user or a group) until Until. A write
// delegation also covers reading.
type Delegation struct {
	From, To, Doc string
	Write         bool
	Until         uint64
}

// memberTenant is the tenant of a user or group name, and whether that name is defined.
func memberTenant(st *State, name string) (string, bool) {
	if u, ok := st.Users[name]; ok {
		return u.Tenant, true
	}
	t, ok := st.Groups[name]
	return t, ok
}

// groupsOf returns the groups that name is in, directly or through other groups. A member
// counts only while it has the same tenant as the group.
func groupsOf(st *State, name string) map[string]bool {
	out := map[string]bool{}
	queue := []string{name}
	for len(queue) > 0 {
		m := queue[0]
		queue = queue[1:]
		mt, ok := memberTenant(st, m)
		if !ok {
			continue
		}
		for g, members := range st.Members {
			if !members[m] || out[g] {
				continue
			}
			if gt, ok := st.Groups[g]; !ok || gt != mt {
				continue
			}
			out[g] = true
			queue = append(queue, g)
		}
	}
	return out
}

// allowed reports whether user name may do action to doc at time now. That is true when its
// role or ownership allows it, or when a live delegation reaches it, directly or through a
// group, from a giver who may do the same. seen holds the users already searched, so cycles
// of delegation end.
func allowed(st *State, now uint64, name string, action Action, doc Doc, seen map[string]bool) bool {
	if seen[name] {
		return false
	}
	seen[name] = true
	if u, ok := st.Users[name]; ok && u.Tenant == doc.Tenant && Authorize(u, doc, action) == nil {
		return true
	}
	groups := groupsOf(st, name)
	for _, d := range st.Delegations {
		if d.Doc != doc.Name || now >= d.Until || (action == Write && !d.Write) {
			continue
		}
		if d.To != name && !groups[d.To] {
			continue
		}
		if st.Suspended[d.From] {
			continue
		}
		if allowed(st, now, d.From, action, doc, seen) {
			return true
		}
	}
	return false
}
