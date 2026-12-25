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

type Group struct{ Name, Tenant string }

// Delegation lets From act on Doc at level Level until Until. Level Write covers reading too.
type Delegation struct {
	From, To, Doc string
	Level         Action
	Until         uint64
}

type State struct {
	Users       map[string]User
	Docs        map[string]Doc
	Sessions    map[string]Session
	Groups      map[string]Group
	Members     map[string]map[string]bool // group name -> member names (users or groups)
	Delegations map[string]Delegation      // delegation ID -> delegation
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
// Expires. A suspended user's sessions are over.
func sessionUser(st *State, now uint64, sid string) (User, error) {
	s, ok := st.Sessions[sid]
	if !ok || now >= s.Expires || st.Suspended[s.User] {
		return User{}, ErrSession
	}
	u, ok := st.Users[s.User]
	if !ok {
		return User{}, ErrSession
	}
	return u, nil
}

// tenantOf is the tenant of a user or group name. ok is false when the name is neither.
func (st *State) tenantOf(name string) (tenant string, ok bool) {
	if u, ok := st.Users[name]; ok {
		return u.Tenant, true
	}
	if g, ok := st.Groups[name]; ok {
		return g.Tenant, true
	}
	return "", false
}

// collect adds to out the active users that name stands for. A group stands for its members,
// and through them for their groups. A membership counts only within the group's tenant.
func (st *State) collect(name string, out, seen map[string]bool) {
	if _, ok := st.Users[name]; ok {
		if !st.Suspended[name] {
			out[name] = true
		}
		return
	}
	g, ok := st.Groups[name]
	if !ok || seen[name] {
		return
	}
	seen[name] = true
	for m := range st.Members[name] {
		if t, ok := st.tenantOf(m); ok && t == g.Tenant {
			st.collect(m, out, seen)
		}
	}
}

// able returns the users who may do action to doc at time now. A user may by role or ownership
// within the document's tenant, or through a live delegation from a user who may do it at that
// moment. Delegations may cross tenants. The result is the least fixed point, so cycles grant
// nothing on their own.
func (st *State) able(now uint64, doc Doc, action Action) map[string]bool {
	set := map[string]bool{}
	for name, u := range st.Users {
		if !st.Suspended[name] && u.Tenant == doc.Tenant && Authorize(u, doc, action) == nil {
			set[name] = true
		}
	}
	for changed := true; changed; {
		changed = false
		for _, d := range st.Delegations {
			if now >= d.Until || d.Doc != doc.Name || (d.Level == Read && action == Write) || !set[d.From] {
				continue
			}
			users := map[string]bool{}
			st.collect(d.To, users, map[string]bool{})
			for u := range users {
				if !set[u] {
					set[u] = true
					changed = true
				}
			}
		}
	}
	return set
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
	if st.able(now, doc, action)[user.Name] {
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
		st.Groups[w[1]] = Group{Name: w[1], Tenant: w[2]}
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
		level := Read
		if w[5] == "write" {
			level = Write
		}
		st.Delegations[w[1]] = Delegation{From: w[2], To: w[3], Doc: w[4], Level: level, Until: until}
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
