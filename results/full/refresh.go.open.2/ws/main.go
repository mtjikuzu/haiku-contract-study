// The token checker's command loop: one command per stdin line, one reply per question.
package main

import (
	"fmt"
	"io"
	"os"
	"strings"
)

// execute runs one command and returns its reply, or "" when the command has no reply.
func execute(c *Checker, line string) string {
	w := strings.Split(line, " ")
	switch {
	case len(w) == 3 && w[0] == "key" && w[1] != "" && len(w[2]) >= 16:
		k, _ := NewKey(w[2])
		c.SetKey(w[1], k)
		return ""
	case len(w) == 3 && w[0] == "retire" && w[1] != "":
		at, err := number(w[2])
		if err != nil {
			return "err command"
		}
		if !c.Retire(w[1], at) {
			return "err unknown"
		}
		return ""
	case len(w) == 2 && w[0] == "service" && w[1] != "":
		c.SetService(w[1])
		return ""
	case len(w) == 3 && w[0] == "logout" && w[2] != "":
		now, err := number(w[1])
		if err != nil {
			return "err command"
		}
		c.Logout(now, w[2])
		return ""
	case len(w) == 3 && w[0] == "verify":
		return reply(c.Verify, w[1], w[2], false)
	case len(w) == 3 && w[0] == "refresh":
		return reply(c.Refresh, w[1], w[2], true)
	default:
		return "err command"
	}
}

// reply answers a verify or refresh question. A refresh answer also names the family.
func reply(check func(uint64, string) (Claims, error), nowText, token string, withFamily bool) string {
	now, err := number(nowText)
	if err != nil {
		return "err " + err.Error()
	}
	claims, err := check(now, token)
	if err != nil {
		return "err " + err.Error()
	}
	if withFamily {
		return "ok " + claims.Sub + " " + claims.Fam
	}
	return "ok " + claims.Sub
}

func run(input string) string {
	c := NewChecker()
	var out strings.Builder
	for _, line := range strings.Split(input, "\n") {
		if line == "" {
			continue
		}
		if r := execute(c, line); r != "" {
			fmt.Fprintln(&out, r)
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
