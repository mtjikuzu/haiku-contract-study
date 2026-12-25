package main

// Groups, delegations and suspensions: the parts of an access decision that come from other
// users and groups rather than from the user's own role. Everything here is evaluated at the
// time of each question, so a change to any command takes effect immediately.

// tenantOf returns the tenant of a user or group name, and whether that name is defined.
func tenantOf(st *State, name string) (string, bool) {
	if u, ok := st.Users[name]; ok {
		return u.Tenant, true
	}
	if g, ok := st.Groups[name]; ok {
		return g.Tenant, true
	}
	return "", false
}

// groupsOf returns every group that name belongs to, directly or through other groups. A
// membership counts only while the member and the group share a tenant.
func groupsOf(st *State, name string) map[string]bool {
	found := map[string]bool{}
	queue := []string{name}
	for len(queue) > 0 {
		cur := queue[0]
		queue = queue[1:]
		curTenant, ok := tenantOf(st, cur)
		if !ok {
			continue
		}
		for g := range st.Joined[cur] {
			if found[g] {
				continue
			}
			if gt, ok := st.Groups[g]; ok && gt.Tenant == curTenant {
				found[g] = true
				queue = append(queue, g)
			}
		}
	}
	return found
}

// covers reports whether a grant at level lets its holder do action. A write grant covers
// reading too.
func covers(level, action Action) bool {
	return action == Read || level == Write
}

// reaches reports whether user can do action to doc at time now. The user can do it by its own
// role or ownership within its tenant, or through a live delegation from a user who can do it.
// A delegation from a suspended user does not count. The search walks backwards along
// delegations from user, with a seen set so that cycles end.
func reaches(st *State, now uint64, user string, doc Doc, action Action) bool {
	seen := map[string]bool{user: true}
	queue := []string{user}
	for len(queue) > 0 {
		cur := queue[0]
		queue = queue[1:]
		if u, ok := st.Users[cur]; ok && u.Tenant == doc.Tenant && Authorize(u, doc, action) == nil {
			return true
		}
		groups := groupsOf(st, cur)
		for _, d := range st.Delegations {
			if d.Doc != doc.Name || now >= d.Until || !covers(d.Level, action) {
				continue
			}
			if d.To != cur && !groups[d.To] {
				continue
			}
			if _, ok := st.Users[d.From]; !ok || st.Suspended[d.From] || seen[d.From] {
				continue
			}
			seen[d.From] = true
			queue = append(queue, d.From)
		}
	}
	return false
}
