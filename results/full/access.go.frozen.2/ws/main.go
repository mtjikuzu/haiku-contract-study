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

type State struct {
	Users    map[string]User
	Docs     map[string]Doc
	Sessions map[string]Session
	// Grants maps a tenant to the time its grant to support staff ends.
	Grants map[string]uint64
	// Shares holds the extra writers given by share.
	Shares map[share]bool
}

// share says that User may write Doc in addition to the usual rights.
type share struct{ Doc, User string }

var errCommand = errors.New("command")

func roleOf(s string) (Role, error) {
	switch s {
	case "viewer":
		return Viewer, nil
	case "editor":
		return Editor, nil
	case "admin":
		return Admin, nil
	case "support":
		return Support, nil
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
// Expires.
func sessionUser(st *State, now uint64, sid string) (User, error) {
	s, ok := st.Sessions[sid]
	if !ok || now >= s.Expires {
		return User{}, ErrSession
	}
	u, ok := st.Users[s.User]
	if !ok {
		return User{}, ErrSession
	}
	return u, nil
}

// grantActive reports whether tenant has a grant to support staff running at now. A grant is
// over once now reaches its end, as a session is.
func (st *State) grantActive(tenant string, now uint64) bool {
	until, ok := st.Grants[tenant]
	return ok && now < until
}

// decide answers whether the session may do action to docName. When a support user reads another
// tenant's document under a running grant, it returns the audit line to print before the allow;
// otherwise the audit line is "".
func decide(st *State, now uint64, sid string, action Action, docName string) (string, error) {
	user, err := sessionUser(st, now, sid)
	if err != nil {
		return "", err
	}
	doc, ok := st.Docs[docName]
	if !ok {
		return "", ErrUnknown
	}
	if user.Tenant == doc.Tenant {
		if action == Write && st.Shares[share{Doc: docName, User: user.Name}] {
			return "", nil
		}
		return "", Authorize(user, doc, action)
	}
	if user.Role == Support && action == Read && st.grantActive(doc.Tenant, now) {
		return fmt.Sprintf("audit %s %s", user.Name, doc.Name), nil
	}
	return "", ErrTenant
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
	case len(w) == 3 && w[0] == "grant":
		until, err := number(w[2])
		if err != nil {
			return "", err
		}
		st.Grants[w[1]] = until
		return "", nil
	case len(w) == 3 && w[0] == "share":
		// Only a user and a document of the same tenant may be shared; otherwise nothing changes.
		u, uok := st.Users[w[2]]
		d, dok := st.Docs[w[1]]
		if uok && dok && u.Tenant == d.Tenant {
			st.Shares[share{Doc: w[1], User: w[2]}] = true
		}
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
		audit, err := decide(st, now, w[2], action, w[4])
		if err != nil {
			return "", err
		}
		if audit != "" {
			return audit + "\nallow", nil
		}
		return "allow", nil
	}
	return "", errCommand
}

func run(input string) string {
	st := &State{
		Users:    map[string]User{},
		Docs:     map[string]Doc{},
		Sessions: map[string]Session{},
		Grants:   map[string]uint64{},
		Shares:   map[share]bool{},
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
