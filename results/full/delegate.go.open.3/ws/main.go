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

// Delegation: From lets To act on Doc with Action until Until.
type Delegation struct {
	From, To, Doc string
	Action        Action
	Until         uint64
}

type State struct {
	Users       map[string]User
	Docs        map[string]Doc
	Sessions    map[string]Session
	Groups      map[string]string          // group name -> tenant
	Members     map[string]map[string]bool // group name -> member names (users or groups)
	Suspended   map[string]bool
	Delegations map[string]Delegation // delegation ID -> delegation
}

var errCommand = errors.New("command")

func newState() *State {
	return &State{
		Users:       map[string]User{},
		Docs:        map[string]Doc{},
		Sessions:    map[string]Session{},
		Groups:      map[string]string{},
		Members:     map[string]map[string]bool{},
		Suspended:   map[string]bool{},
		Delegations: map[string]Delegation{},
	}
}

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

func actionOf(s string) (Action, error) {
	switch s {
	case "read":
		return Read, nil
	case "write":
		return Write, nil
	}
	return 0, errCommand
}

func number(s string) (uint64, error) {
	n, err := strconv.ParseUint(s, 10, 64)
	if err != nil {
		return 0, errCommand
	}
	return n, nil
}

// sessionUser is the user behind session sid at time now. A session is over once now reaches
// Expires. A suspended user's sessions are denied.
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

// tenantOf is the tenant of a user or group name, if one is defined.
func tenantOf(st *State, name string) (string, bool) {
	if u, ok := st.Users[name]; ok {
		return u.Tenant, true
	}
	if t, ok := st.Groups[name]; ok {
		return t, true
	}
	return "", false
}

// groupsOf is the set of groups name belongs to, directly or through nested groups. A member
// counts in a group only while it has the same tenant as the group.
func groupsOf(st *State, name string) map[string]bool {
	seen := map[string]bool{}
	queue := []string{name}
	for len(queue) > 0 {
		x := queue[0]
		queue = queue[1:]
		t, ok := tenantOf(st, x)
		if !ok {
			continue
		}
		for g, members := range st.Members {
			gt, defined := st.Groups[g]
			if !defined || gt != t || !members[x] || seen[g] {
				continue
			}
			seen[g] = true
			queue = append(queue, g)
		}
	}
	return seen
}

// base is what the user may do to doc by role or ownership alone, within the document's tenant.
func base(st *State, name string, action Action, doc Doc) bool {
	u, ok := st.Users[name]
	if !ok || u.Tenant != doc.Tenant {
		return false
	}
	return Authorize(u, doc, action) == nil
}

// covers reports whether a delegation granted at level grants action. Write covers read.
func covers(level, action Action) bool {
	return level == Write || action == Read
}

// allowed reports whether user may do action to doc at time now, by any way at all. A
// delegation gives its To side only what its From side can do at that moment, so a question
// about From is asked in the same way, and a chain of delegations is followed backwards.
// The search is over (user, action) pairs, so cycles end.
func allowed(st *State, now uint64, user string, action Action, docName string, doc Doc) bool {
	type node struct {
		name string
		act  Action
	}
	seen := map[node]bool{{user, action}: true}
	queue := []node{{user, action}}
	for len(queue) > 0 {
		n := queue[0]
		queue = queue[1:]
		if base(st, n.name, n.act, doc) {
			return true
		}
		gs := groupsOf(st, n.name)
		for _, d := range st.Delegations {
			if now >= d.Until || d.Doc != docName || !covers(d.Action, n.act) {
				continue
			}
			if st.Suspended[d.From] || (d.To != n.name && !gs[d.To]) {
				continue
			}
			next := node{d.From, n.act}
			if !seen[next] {
				seen[next] = true
				queue = append(queue, next)
			}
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
	if allowed(st, now, user.Name, action, docName, doc) {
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
	case len(w) == 7 && w[0] == "delegate":
		action, err := actionOf(w[5])
		if err != nil {
			return "", err
		}
		until, err := number(w[6])
		if err != nil {
			return "", err
		}
		st.Delegations[w[1]] = Delegation{From: w[2], To: w[3], Doc: w[4], Action: action, Until: until}
		return "", nil
	case len(w) == 2 && w[0] == "revoke":
		delete(st.Delegations, w[1])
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
	st := newState()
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
