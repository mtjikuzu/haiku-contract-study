package main

// access is what a user may do to one document.
type access struct{ read, write bool }

func (a access) allows(action Action) bool {
	if action == Read {
		return a.read
	}
	return a.write
}

// members returns the users that belong to group, directly or through groups that are members of
// it. A member counts only while it has the same tenant as the group holding it.
func members(st *State, group string) []string {
	var out []string
	seen := map[string]bool{group: true}
	queue := []string{group}
	for len(queue) > 0 {
		g := queue[0]
		queue = queue[1:]
		tenant := st.Groups[g]
		for m := range st.Members[g] {
			if u, ok := st.Users[m]; ok {
				if u.Tenant == tenant {
					out = append(out, m)
				}
				continue
			}
			if t, ok := st.Groups[m]; ok && t == tenant && !seen[m] {
				seen[m] = true
				queue = append(queue, m)
			}
		}
	}
	return out
}

// recipients are the users a delegation to name reaches: the user itself, or the members of a
// group. Names that are not defined (yet) reach nobody.
func recipients(st *State, name string) []string {
	if _, ok := st.Users[name]; ok {
		return []string{name}
	}
	if _, ok := st.Groups[name]; ok {
		return members(st, name)
	}
	return nil
}

// grants returns what each user may do to doc at time now: by role and ownership within the
// document's tenant, and through live delegations from users who are not suspended. A delegation
// passes on only what its giver can do at that moment. Delegations are followed to a fixed point,
// so a cycle of delegations adds nothing new.
func grants(st *State, now uint64, doc Doc) map[string]access {
	acc := map[string]access{}
	for name, u := range st.Users {
		if u.Tenant != doc.Tenant {
			continue
		}
		acc[name] = access{
			read:  Authorize(u, doc, Read) == nil,
			write: Authorize(u, doc, Write) == nil,
		}
	}

	type hand struct {
		from  string
		to    []string
		write bool
	}
	var hands []hand
	for _, d := range st.Delegations {
		if d.Doc != doc.Name || now >= d.Until || st.Suspended[d.From] {
			continue
		}
		if _, ok := st.Users[d.From]; !ok {
			continue
		}
		hands = append(hands, hand{from: d.From, to: recipients(st, d.To), write: d.Write})
	}

	for changed := true; changed; {
		changed = false
		for _, h := range hands {
			from := acc[h.from]
			var give access
			switch {
			case h.write && from.write:
				give = access{read: true, write: true}
			case from.read:
				give = access{read: true}
			default:
				continue
			}
			for _, r := range h.to {
				cur := acc[r]
				next := access{read: cur.read || give.read, write: cur.write || give.write}
				if next != cur {
					acc[r] = next
					changed = true
				}
			}
		}
	}
	return acc
}
