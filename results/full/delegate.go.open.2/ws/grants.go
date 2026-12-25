package main

// Groups, delegations and suspensions: the ways a user may act on a document beyond their own role.

// Group is a set of users and groups that belong to one tenant.
type Group struct{ Name, Tenant string }

// Delegation lets From act on Doc at Level for To (a user or a group) until Until.
type Delegation struct {
	From, To, Doc string
	Level         Action
	Until         uint64
}

// tenantOf is the tenant of a user or group name, if such a name is defined.
func tenantOf(st *State, name string) (string, bool) {
	if u, ok := st.Users[name]; ok {
		return u.Tenant, true
	}
	if g, ok := st.Groups[name]; ok {
		return g.Tenant, true
	}
	return "", false
}

// groupsOf is every group the named user belongs to, directly or through other groups. A
// membership counts only while the member and the group share a tenant.
func groupsOf(st *State, name string) map[string]bool {
	res := map[string]bool{}
	queue := []string{name}
	for len(queue) > 0 {
		m := queue[0]
		queue = queue[1:]
		mt, ok := tenantOf(st, m)
		if !ok {
			continue
		}
		for g, members := range st.Members {
			if !members[m] || res[g] {
				continue
			}
			gr, ok := st.Groups[g]
			if !ok || gr.Tenant != mt {
				continue
			}
			res[g] = true
			queue = append(queue, g)
		}
	}
	return res
}

// grantees is the set of users who may do action to doc at time now, by role, by ownership or
// through delegations. A delegation passes on only what its giver can do at that moment, so the
// set is grown from the role grants until nothing more is added. Suspended users are never in it.
func grantees(st *State, now uint64, doc Doc, action Action) map[string]bool {
	set := map[string]bool{}
	for name, u := range st.Users {
		if st.Suspended[name] || u.Tenant != doc.Tenant {
			continue
		}
		if Authorize(u, doc, action) == nil {
			set[name] = true
		}
	}
	for changed := true; changed; {
		changed = false
		for _, d := range st.Delegations {
			if d.Doc != doc.Name || now >= d.Until || d.Level < action || !set[d.From] {
				continue
			}
			for name := range st.Users {
				if set[name] || st.Suspended[name] {
					continue
				}
				if name == d.To || groupsOf(st, name)[d.To] {
					set[name] = true
					changed = true
				}
			}
		}
	}
	return set
}
