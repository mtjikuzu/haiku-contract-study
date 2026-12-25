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
	// Grants maps a tenant to the time its support grant UNTIL which it stays in force.
	Grants map[string]uint64
	// Shares maps a document to the users who may write it besides the contract's rules.
	Shares map[string]map[string]bool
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

// granted reports whether tenant has a support grant in force at time now. A grant is over
// once now reaches its UNTIL, the same way a session is.
func granted(st *State, tenant string, now uint64) bool {
	until, ok := st.Grants[tenant]
	return ok && now < until
}

// decide returns the user behind the session and whether the access is a support read of
// another tenant's document, which must be audited. On success the error is nil.
func decide(st *State, now uint64, sid string, action Action, docName string) (User, bool, error) {
	user, err := sessionUser(st, now, sid)
	if err != nil {
		return User{}, false, err
	}
	doc, ok := st.Docs[docName]
	if !ok {
		return User{}, false, ErrUnknown
	}
	if user.Tenant != doc.Tenant {
		if user.Role == Support && action == Read && granted(st, doc.Tenant, now) {
			return user, true, nil
		}
		return User{}, false, ErrTenant
	}
	if action == Write && st.Shares[docName][user.Name] {
		return user, false, nil
	}
	return user, false, Authorize(user, doc, action)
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
		n, err := number(w[2])
		if err != nil {
			return "", err
		}
		st.Grants[w[1]] = n
		return "", nil
	case len(w) == 3 && w[0] == "share":
		doc, ok := st.Docs[w[1]]
		user, ok2 := st.Users[w[2]]
		if ok && ok2 && doc.Tenant == user.Tenant {
			if st.Shares[w[1]] == nil {
				st.Shares[w[1]] = map[string]bool{}
			}
			st.Shares[w[1]][w[2]] = true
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
		user, audit, err := decide(st, now, w[2], action, w[4])
		if err != nil {
			return "", err
		}
		if audit {
			return "audit " + user.Name + " " + w[4] + "\nallow", nil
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
		Shares:   map[string]map[string]bool{},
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
