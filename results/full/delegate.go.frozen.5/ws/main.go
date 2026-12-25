// The access service's command loop: one command per stdin line, one reply per question.
package main

import (
	"errors"
	"fmt"
	"io"
	"os"
	"strconv"
	"strings"
)

type Session struct {
	User    string
	Expires uint64
}

// Delegation is a grant from user From to principal To (a user or a group) on document Doc.
// Write also covers reading. It is active until Until, like a session.
type Delegation struct {
	From, To, Doc string
	Write         bool
	Until         uint64
}

type State struct {
	Users     map[string]User
	Docs      map[string]Doc
	Sessions  map[string]Session
	Groups    map[string]string          // group name -> tenant
	Members   map[string]map[string]bool // group name -> members (users or groups)
	Grants    map[string]Delegation      // delegation ID -> delegation
	Suspended map[string]bool
}

var errCommand = errors.New("command")

func roleOf(s string) (Role, error) {
	switch s {
	case "viewer":
		return Viewer, nil
	case "editor":
		return Editor, nil
	case "admin":
		return Admin, nil
	}
	return 0, ErrUnknown
}

func number(s string) (uint64, error) {
	n, err := strconv.ParseUint(s, 10, 64)
	if err != nil {
		return 0, errCommand
	}
	return n, nil
}

// sessionUser is the user behind session sid at time now. A session is over once now reaches
// Expires, and a suspended user has no sessions.
func sessionUser(st *State, now uint64, sid string) (User, error) {
	s, ok := st.Sessions[sid]
	if !ok || now >= s.Expires {
		return User{}, ErrSession
	}
	u, ok := st.Users[s.User]
	if !ok || st.Suspended[s.User] {
		return User{}, ErrSession
	}
	return u, nil
}

// tenantOf is the tenant of a user or group name, if it is defined.
func (st *State) tenantOf(name string) (string, bool) {
	if u, ok := st.Users[name]; ok {
		return u.Tenant, true
	}
	t, ok := st.Groups[name]
	return t, ok
}

// principals is the set of names that stand for name: the name itself and every group it is in,
// directly or through other groups. A membership counts only between members of the same tenant.
func (st *State) principals(name string) map[string]bool {
	held := map[string]bool{name: true}
	queue := []string{name}
	for len(queue) > 0 {
		x := queue[0]
		queue = queue[1:]
		xt, ok := st.tenantOf(x)
		if !ok {
			continue
		}
		for g, members := range st.Members {
			if !members[x] || held[g] {
				continue
			}
			if gt, ok := st.Groups[g]; ok && gt == xt {
				held[g] = true
				queue = append(queue, g)
			}
		}
	}
	return held
}

// roleAllows is what the user may do on doc by their own role or by owning it. That only holds
// within their own tenant.
func roleAllows(user User, doc Doc, action Action) bool {
	if user.Tenant != doc.Tenant {
		return false
	}
	return Authorize(user, doc, action) == nil
}

// canDo reports whether user name may do action to doc at time now, by role, by ownership, or
// through a live delegation whose giver can do the same thing now. seen stops cycles; a user
// already seen in this search has been, or is being, explored.
func (st *State) canDo(name string, doc Doc, action Action, now uint64, seen map[string]bool) bool {
	user, ok := st.Users[name]
	if !ok || st.Suspended[name] || seen[name] {
		return false
	}
	seen[name] = true
	if roleAllows(user, doc, action) {
		return true
	}
	held := st.principals(name)
	for _, d := range st.Grants {
		if now >= d.Until || d.Doc != doc.Name || (action == Write && !d.Write) || !held[d.To] {
			continue
		}
		if st.canDo(d.From, doc, action, now, seen) {
			return true
		}
	}
	return false
}

func decide(st *State, now uint64, sid string, action Action, docName string) error {
	user, err := sessionUser(st, now, sid)
	if err != nil {
		return err
	}
	doc, ok := st.Docs[docName]
	if !ok {
		return ErrUnknown
	}
	if st.canDo(user.Name, doc, action, now, map[string]bool{}) {
		return nil
	}
	if user.Tenant != doc.Tenant {
		return ErrTenant
	}
	return ErrRole
}

// step runs one command. It returns the reply line, or "" when there is nothing to say.
func step(st *State, line string) (string, error) {
	w := strings.Split(line, " ")
	switch {
	case len(w) == 4 && w[0] == "user":
		role, err := roleOf(w[3])
		if err != nil {
			return "", err
		}
		st.Users[w[1]] = User{Name: w[1], Tenant: w[2], Role: role}
		return "", nil
	case len(w) == 4 && w[0] == "doc":
		st.Docs[w[1]] = Doc{Name: w[1], Tenant: w[2], Owner: w[3]}
		return "", nil
	case len(w) == 4 && w[0] == "session":
		n, err := number(w[3])
		if err != nil {
			return "", err
		}
		st.Sessions[w[1]] = Session{User: w[2], Expires: n}
		return "", nil
	case len(w) == 3 && w[0] == "group":
		st.Groups[w[1]] = w[2]
		return "", nil
	case len(w) == 3 && w[0] == "join":
		if st.Members[w[1]] == nil {
			st.Members[w[1]] = map[string]bool{}
		}
		st.Members[w[1]][w[2]] = true
		return "", nil
	case len(w) == 3 && w[0] == "leave":
		delete(st.Members[w[1]], w[2])
		return "", nil
	case len(w) == 7 && w[0] == "delegate" && (w[5] == "read" || w[5] == "write"):
		until, err := number(w[6])
		if err != nil {
			return "", err
		}
		st.Grants[w[1]] = Delegation{From: w[2], To: w[3], Doc: w[4], Write: w[5] == "write", Until: until}
		return "", nil
	case len(w) == 2 && w[0] == "revoke":
		delete(st.Grants, w[1])
		return "", nil
	case len(w) == 2 && w[0] == "suspend":
		st.Suspended[w[1]] = true
		return "", nil
	case len(w) == 2 && w[0] == "resume":
		delete(st.Suspended, w[1])
		return "", nil
	case len(w) == 5 && w[0] == "at" && (w[3] == "read" || w[3] == "write"):
		now, err := number(w[1])
		if err != nil {
			return "", err
		}
		action := Read
		if w[3] == "write" {
			action = Write
		}
		if err := decide(st, now, w[2], action, w[4]); err != nil {
			return "", err
		}
		return "allow", nil
	}
	return "", errCommand
}

func run(input string) string {
	st := &State{
		Users:     map[string]User{},
		Docs:      map[string]Doc{},
		Sessions:  map[string]Session{},
		Groups:    map[string]string{},
		Members:   map[string]map[string]bool{},
		Grants:    map[string]Delegation{},
		Suspended: map[string]bool{},
	}
	var out strings.Builder
	for _, line := range strings.Split(input, "\n") {
		if line == "" {
			continue
		}
		reply, err := step(st, line)
		if err == errCommand {
			reply = "err command"
		} else if err != nil {
			reply = "deny " + err.Error()
		}
		if reply != "" {
			fmt.Fprintln(&out, reply)
		}
	}
	return out.String()
}

func main() {
	input, err := io.ReadAll(os.Stdin)
	if err != nil {
		os.Exit(1)
	}
	fmt.Print(run(string(input)))
}
