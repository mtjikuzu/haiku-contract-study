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
	// Grants maps a tenant to the time its support grant runs until.
	Grants map[string]uint64
	// Shares maps a document to the users, besides its tenant's own roles, who may write it.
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

// decide answers whether the session sid may do action to docName at time now. On allow it also
// returns the audit line to print before the allow, or "" when none is due.
func decide(st *State, now uint64, sid string, action Action, docName string) (string, error) {
	user, err := sessionUser(st, now, sid)
	if err != nil {
		return "", err
	}
	doc, ok := st.Docs[docName]
	if !ok {
		return "", ErrUnknown
	}
	if user.Tenant != doc.Tenant {
		// Support staff may read another tenant's documents while that tenant's grant runs.
		until, granted := st.Grants[doc.Tenant]
		if user.Role != Support || action != Read || !granted || now >= until {
			return "", ErrTenant
		}
		return "audit " + user.Name + " " + doc.Name + "\n", nil
	}
	if action == Write && st.Shares[doc.Name][user.Name] {
		return "", nil
	}
	return "", Authorize(user, doc, action)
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
		doc, ok := st.Docs[w[1]]
		user, uok := st.Users[w[2]]
		if !ok || !uok || doc.Tenant != user.Tenant {
			return "", nil
		}
		if st.Shares[doc.Name] == nil {
			st.Shares[doc.Name] = map[string]bool{}
		}
		st.Shares[doc.Name][user.Name] = true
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
		return audit + "allow", nil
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
