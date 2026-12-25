package main

// Who may do what, beyond roles: group membership and delegations. Everything here is worked
// out at the moment of a question, so that names can be defined in any order and a change to
// one grant is seen by every grant that depends on it.

// Delegation is a user's handing over of one action on one document to a user or a group.
type Delegation struct {
	From, To, Doc string
	Action        Action
	Until         uint64
}

// groupUsers returns the users that belong to group g. A member counts only while it has the
// same tenant as the group it is a member of, and membership passes up through groups.
func (st *State) groupUsers(g string) map[string]bool {
	users := map[string]bool{}
	if _, ok := st.Groups[g]; !ok {
		return users
	}
	seen := map[string]bool{g: true}
	queue := []string{g}
	for len(queue) > 0 {
		cur := queue[0]
		queue = queue[1:]
		tenant := st.Groups[cur]
		for m := range st.Members[cur] {
			if u, ok := st.Users[m]; ok {
				if u.Tenant == tenant {
					users[m] = true
				}
			} else if t, ok := st.Groups[m]; ok && t == tenant && !seen[m] {
				seen[m] = true
				queue = append(queue, m)
			}
		}
	}
	return users
}

// principals returns the user names that a delegation to the name to reaches: the user itself,
// or the users of the group to.
func (st *State) principals(to string) []string {
	if _, ok := st.Users[to]; ok {
		return []string{to}
	}
	var out []string
	for name := range st.groupUsers(to) {
		out = append(out, name)
	}
	return out
}

// reach returns the names of the users who may do action to doc at time now. A user may do it
// by role or by owning the document, within the document's tenant. Otherwise a live delegation
// of the action hands it on, as long as the user who handed it over may do it too. A suspended
// user neither acts nor hands anything over.
func reach(st *State, now uint64, doc Doc, action Action) map[string]bool {
	set := map[string]bool{}
	for name, u := range st.Users {
		if !st.Suspended[name] && u.Tenant == doc.Tenant && Authorize(u, doc, action) == nil {
			set[name] = true
		}
	}
	for changed := true; changed; {
		changed = false
		for _, d := range st.Delegations {
			if d.Doc != doc.Name || d.Until <= now || !set[d.From] {
				continue
			}
			if action == Write && d.Action != Write {
				continue
			}
			for _, name := range st.principals(d.To) {
				if !st.Suspended[name] && !set[name] {
					set[name] = true
					changed = true
				}
			}
		}
	}
	return set
}
