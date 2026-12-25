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

type Group struct{ Tenant string }

// Delegation lets From act on Doc until Until. Write also covers reading.
type Delegation struct {
	From, To, Doc string
	Write         bool
	Until         uint64
}

type State struct {
	Users       map[string]User
	Docs        map[string]Doc
	Sessions    map[string]Session
	Groups      map[string]Group
	Members     map[string]map[string]bool // group name -> member names (users or groups)
	Delegations map[string]Delegation
	Suspended   map[string]bool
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
// Expires, and a suspended user's sessions are denied.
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

// isMember reports whether user is a member of group, directly or through nested groups. A
// member counts only while it has the same tenant as the group it is in.
func isMember(st *State, user, group string, seen map[string]bool) bool {
	g, ok := st.Groups[group]
	if !ok || seen[group] {
		return false
	}
	seen[group] = true
	for m := range st.Members[group] {
		if u, ok := st.Users[m]; ok {
			if m == user && u.Tenant == g.Tenant {
				return true
			}
			continue
		}
		if sub, ok := st.Groups[m]; ok && sub.Tenant == g.Tenant && isMember(st, user, m, seen) {
			return true
		}
	}
	return false
}

// receives reports whether the delegation target to is user, or a group user belongs to.
func receives(st *State, user, to string) bool {
	if to == user {
		return true
	}
	return isMember(st, user, to, map[string]bool{})
}

// allowed reports whether user may do action to docName at time now, by role, by ownership, or
// through a delegation whose giver can still do the action at that moment. seen holds the users
// already being examined, so cycles of delegations grant nothing.
func allowed(st *State, now uint64, user string, action Action, docName string, seen map[string]bool) bool {
	u, ok := st.Users[user]
	doc, dok := st.Docs[docName]
	if !ok || !dok || seen[user] {
		return false
	}
	seen[user] = true
	if u.Tenant == doc.Tenant && Authorize(u, doc, action) == nil {
		return true
	}
	for _, d := range st.Delegations {
		if d.Doc != docName || now >= d.Until || (action == Write && !d.Write) {
			continue
		}
		if st.Suspended[d.From] || !receives(st, user, d.To) {
			continue
		}
		if allowed(st, now, d.From, action, docName, seen) {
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
	if allowed(st, now, user.Name, action, docName, map[string]bool{}) {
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
		st.Groups[w[1]] = Group{Tenant: w[2]}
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
		st.Delegations[w[1]] = Delegation{From: w[2], To: w[3], Doc: w[4], Write: w[5] == "write", Until: until}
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
	st := &State{
		Users:       map[string]User{},
		Docs:        map[string]Doc{},
		Sessions:    map[string]Session{},
		Groups:      map[string]Group{},
		Members:     map[string]map[string]bool{},
		Delegations: map[string]Delegation{},
		Suspended:   map[string]bool{},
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
