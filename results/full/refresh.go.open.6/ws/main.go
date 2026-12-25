// The token checker's command loop: one command per stdin line, one reply per question.
package main

import (
	"fmt"
	"io"
	"os"
	"strings"
)

func run(input string) string {
	c := NewChecker()
	var out strings.Builder
	for _, line := range strings.Split(input, "\n") {
		if line == "" {
			continue
		}
		if reply, has := c.command(strings.Split(line, " ")); has {
			fmt.Fprintln(&out, reply)
		}
	}
	return out.String()
}

// command runs one command given as its words. It returns the reply, and false for a command with no reply.
func (c *Checker) command(w []string) (string, bool) {
	switch {
	case len(w) == 3 && w[0] == "key" && w[1] != "" && len(w[2]) >= 16:
		k, _ := NewKey(w[2])
		c.SetKey(w[1], k)
		return "", false
	case len(w) == 3 && w[0] == "retire" && w[1] != "":
		at, err := number(w[2])
		if err != nil {
			return "err command", true
		}
		c.Retire(w[1], at)
		return "", false
	case len(w) == 2 && w[0] == "service" && w[1] != "":
		c.service = w[1]
		return "", false
	case len(w) == 3 && w[0] == "logout" && w[2] != "":
		now, err := number(w[1])
		if err != nil {
			return "err command", true
		}
		c.Logout(now, w[2])
		return "", false
	case len(w) == 3 && (w[0] == "verify" || w[0] == "refresh"):
		now, err := number(w[1])
		if err != nil {
			return "err " + err.Error(), true
		}
		if w[0] == "verify" {
			return c.Verify(now, w[2]), true
		}
		return c.Refresh(now, w[2]), true
	}
	return "err command", true
}

func main() {
	input, err := io.ReadAll(os.Stdin)
	if err != nil {
		os.Exit(1)
	}
	fmt.Print(run(string(input)))
}
