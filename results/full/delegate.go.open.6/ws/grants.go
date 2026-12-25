package main

// Groups, memberships and delegations: what a user may do beyond its own role and ownership.

type Group struct{ Name, Tenant string }

// Delegation lets user From act on document Doc as To, up to Action, until time Until.
type Delegation struct {
	From, To, Doc string
	Action        Action
	Until         uint64
}

// tenantOf is the tenant of the user or group called name; ok is false if there is neither.
func (st *State) tenantOf(name string) (string, bool) {
	if u, ok := st.Users[name]; ok {
		return u.Tenant, true
	}
	if g, ok := st.Groups[name]; ok {
		return g.Tenant, true
	}
	return "", false
}

// holders returns name itself and every group it belongs to, directly or through other groups.
// A member counts for a group only while both belong to the same tenant.
func (st *State) holders(name string) map[string]bool {
	out := map[string]bool{name: true}
	queue := []string{name}
	for len(queue) > 0 {
		m := queue[0]
		queue = queue[1:]
		mt, ok := st.tenantOf(m)
		if !ok {
			continue
		}
		for g, members := range st.Members {
			if !members[m] || out[g] {
				continue
			}
			if gr, ok := st.Groups[g]; !ok || gr.Tenant != mt {
				continue
			}
			out[g] = true
			queue = append(queue, g)
		}
	}
	return out
}

// allowed reports whether the user called name may do action to doc at time now, either by its own
// role or ownership, or through a delegation to it whose giver may do the same. A suspended user
// may do nothing and hands over nothing. seen holds the users already checked, so cycles end.
func (st *State) allowed(now uint64, name string, doc Doc, action Action, seen map[string]bool) bool {
	u, ok := st.Users[name]
	if !ok || st.Suspended[name] || seen[name] {
		return false
	}
	seen[name] = true
	if u.Tenant == doc.Tenant && Authorize(u, doc, action) == nil {
		return true
	}
	holders := st.holders(name)
	for _, d := range st.Delegations {
		if !holders[d.To] || d.Doc != doc.Name || now >= d.Until {
			continue
		}
		if action == Write && d.Action == Read {
			continue
		}
		if st.allowed(now, d.From, doc, action, seen) {
			return true
		}
	}
	return false
}
