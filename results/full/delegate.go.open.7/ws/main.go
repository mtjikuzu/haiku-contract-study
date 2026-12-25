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

// Delegation lets user From hand To (a user or a group) the Action on Doc until Until.
type Delegation struct {
	From, To, Doc string
	Action        Action
	Until         uint64
}

type State struct {
	Users       map[string]User
	Docs        map[string]Doc
	Sessions    map[string]Session
	GroupTenant map[string]string
	Members     map[string]map[string]bool // group -> member names (users or groups)
	Delegations map[string]Delegation
	Suspended   map[string]bool
}

var errCommand = errors.New("command")

func newState() *State {
	return &State{
		Users:       map[string]User{},
		Docs:        map[string]Doc{},
		Sessions:    map[string]Session{},
		GroupTenant: map[string]string{},
		Members:     map[string]map[string]bool{},
		Delegations: map[string]Delegation{},
		Suspended:   map[string]bool{},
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
// Expires, and a suspended user's sessions are denied.
func sessionUser(st *State, now uint64, sid string) (User, error) {
	s, ok := st.Sessions[sid]
	if !ok || now >= s.Expires {
		return User{}, ErrSession
	}
	u, ok := st.Users[s.User]
	if !ok || st.Suspended[u.Name] {
		return User{}, ErrSession
	}
	return u, nil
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
	if st.allowedUsers(doc, action, now)[user.Name] {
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
		st.GroupTenant[w[1]] = w[2]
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
		action, _ := actionOf(w[3])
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
