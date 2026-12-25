package main

// Who may do what at a given moment: by role or ownership, or through delegations that count.

// tenantOf is the tenant of the user or group called name, if either is defined.
func (st *State) tenantOf(name string) (string, bool) {
	if u, ok := st.Users[name]; ok {
		return u.Tenant, true
	}
	t, ok := st.GroupTenant[name]
	return t, ok
}

// reach adds to out the users that name stands for: name itself when it is a user, otherwise
// every user reachable from the group through memberships that count. A membership counts only
// while the member has the same tenant as the group it is in.
func (st *State) reach(name string, seen map[string]bool, out map[string]bool) {
	if _, ok := st.Users[name]; ok {
		out[name] = true
		return
	}
	tenant, ok := st.GroupTenant[name]
	if !ok || seen[name] {
		return
	}
	seen[name] = true
	for m := range st.Members[name] {
		if t, ok := st.tenantOf(m); ok && t == tenant {
			st.reach(m, seen, out)
		}
	}
}

// covers reports whether a delegation granting the action granted also lets the action asked
// for be done. Write covers reading too.
func covers(granted, asked Action) bool {
	return granted == Write || asked == Read
}

// allowedUsers is the set of user names who may do action to doc at time now. A user may by
// role or ownership, or through a delegation that is unexpired, covers the action and has a
// giver who is not suspended and may do the action at that moment. The fixpoint is computed
// forward: a delegation's recipients join once its giver is in the set.
func (st *State) allowedUsers(doc Doc, action Action, now uint64) map[string]bool {
	allowed := map[string]bool{}
	for name, u := range st.Users {
		if u.Tenant == doc.Tenant && Authorize(u, doc, action) == nil {
			allowed[name] = true
		}
	}
	for changed := true; changed; {
		changed = false
		for _, d := range st.Delegations {
			if d.Doc != doc.Name || now >= d.Until || !covers(d.Action, action) {
				continue
			}
			if !allowed[d.From] || st.Suspended[d.From] {
				continue
			}
			tos := map[string]bool{}
			st.reach(d.To, map[string]bool{}, tos)
			for u := range tos {
				if !allowed[u] {
					allowed[u] = true
					changed = true
				}
			}
		}
	}
	return allowed
}
