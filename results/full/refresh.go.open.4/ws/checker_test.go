package main

import (
	"crypto/hmac"
	"crypto/sha256"
	"encoding/base64"
	"strings"
	"testing"
)

const (
	secret1 = "k1-secret-0123456789"
	secret2 = "k2-secret-9876543210"
)

// mint builds a token from its header and payload text, signed by secret.
func mint(kid, secret, payload string) string {
	h := base64.RawURLEncoding.EncodeToString([]byte("alg=HS256;kid=" + kid))
	p := base64.RawURLEncoding.EncodeToString([]byte(payload))
	m := hmac.New(sha256.New, []byte(secret))
	m.Write([]byte(h + "." + p))
	return h + "." + p + "." + base64.RawURLEncoding.EncodeToString(m.Sum(nil))
}

func access(sub, iat, exp string) string {
	return "sub=" + sub + ";exp=" + exp + ";typ=access;iat=" + iat + ";aud=main;fam=f1"
}

func refresh(id, iat, exp string) string {
	return "sub=ann;exp=" + exp + ";typ=refresh;iat=" + iat + ";aud=main;fam=f1;id=" + id
}

// script runs the commands and returns the replies, one per line.
func script(lines ...string) string {
	return run(strings.Join(lines, "\n") + "\n")
}

func TestRetireAgainMovesAT(t *testing.T) {
	tok := mint("k1", secret1, access("ann", "1100", "2000"))
	got := script(
		"key k1 "+secret1,
		"retire k1 1200",
		"retire k1 1000",
		"verify 1500 "+tok,
	)
	if want := "err unknown\n"; got != want {
		t.Fatalf("got %q want %q", got, want)
	}
	// Moving AT later again lets iat 1100 back in.
	got = script(
		"key k1 "+secret1,
		"retire k1 1000",
		"retire k1 1200",
		"verify 1500 "+tok,
	)
	if want := "ok ann\n"; got != want {
		t.Fatalf("got %q want %q", got, want)
	}
}

func TestSetKeyLiftsRetirementAndReplacesSecret(t *testing.T) {
	old := mint("k1", secret1, access("ann", "1000", "2000"))
	got := script(
		"key k1 "+secret1,
		"retire k1 1200",
		"key k1 "+secret2,
		"verify 1500 "+old,
		"verify 1500 "+mint("k1", secret2, access("ann", "1300", "2000")),
	)
	if want := "err signature\nok ann\n"; got != want {
		t.Fatalf("got %q want %q", got, want)
	}
}

func TestRefusedRefreshTokenIsNotUsedUp(t *testing.T) {
	// A wrong audience refuses the token, so its id must stay usable.
	wrongAud := mint("k1", secret1, "sub=ann;exp=2000;typ=refresh;iat=1000;aud=shop;fam=f1;id=7")
	good := mint("k1", secret1, refresh("7", "1000", "2000"))
	got := script(
		"key k1 "+secret1,
		"refresh 1500 "+wrongAud,
		"refresh 1500 "+good,
		"refresh 1500 "+good,
	)
	if want := "err audience\nok ann f1\nerr reused\n"; got != want {
		t.Fatalf("got %q want %q", got, want)
	}
}

func TestReuseNeedsNothingElseWrong(t *testing.T) {
	good := mint("k1", secret1, refresh("1", "1000", "2000"))
	// Once expired, a reused token is just expired: no reuse, no revocation.
	got := script(
		"key k1 "+secret1,
		"refresh 1500 "+good,
		"refresh 2000 "+good,
		"verify 1500 "+mint("k1", secret1, access("ann", "1000", "2000")),
	)
	if want := "ok ann f1\nerr expired\nok ann\n"; got != want {
		t.Fatalf("got %q want %q", got, want)
	}
}

func TestLogoutKeepsLatestCutoff(t *testing.T) {
	early := mint("k1", secret1, access("ann", "1000", "2000"))
	got := script(
		"key k1 "+secret1,
		"logout 1100 ann",
		"logout 1050 ann",
		"verify 1500 "+early,
		"verify 1500 "+mint("k1", secret1, access("bob", "1000", "2000")),
	)
	if want := "err revoked\nok bob\n"; got != want {
		t.Fatalf("got %q want %q", got, want)
	}
}

func TestLogoutRevokesRefreshTokensOfSubject(t *testing.T) {
	good := mint("k1", secret1, refresh("1", "1000", "2000"))
	got := script(
		"key k1 "+secret1,
		"logout 1100 ann",
		"refresh 1500 "+good,
	)
	if want := "err revoked\n"; got != want {
		t.Fatalf("got %q want %q", got, want)
	}
}

func TestMalformedPayloads(t *testing.T) {
	cases := map[string]string{
		"missing typ":        "sub=ann;exp=2000;iat=1000;aud=main;fam=f1",
		"missing aud":        "sub=ann;exp=2000;typ=access;iat=1000;fam=f1",
		"missing iat":        "sub=ann;exp=2000;typ=access;aud=main;fam=f1",
		"missing fam":        "sub=ann;exp=2000;typ=access;iat=1000;aud=main",
		"refresh without id": "sub=ann;exp=2000;typ=refresh;iat=1000;aud=main;fam=f1",
		"unknown typ":        "sub=ann;exp=2000;typ=session;iat=1000;aud=main;fam=f1",
		"iat after exp":      "sub=ann;exp=2000;typ=access;iat=2001;aud=main;fam=f1",
	}
	for name, payload := range cases {
		got := script("key k1 "+secret1, "verify 1500 "+mint("k1", secret1, payload))
		if want := "err malformed\n"; got != want {
			t.Errorf("%s: got %q want %q", name, got, want)
		}
	}
}

func TestBadCommands(t *testing.T) {
	got := script(
		"key k1 "+secret1+" extra",
		"key k1",
		"service",
		"retire k1 abc",
		"logout x ann",
		"refresh 1500",
	)
	if want := strings.Repeat("err command\n", 6); got != want {
		t.Fatalf("got %q want %q", got, want)
	}
}
