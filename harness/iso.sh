#!/bin/bash
# iso.sh WORKSPACE TELEMETRY PROMPT OUT SKILL(1|0) MODEL EFFORT: one agent session, walled off in its own mount space.
mkdir -p /work /var/tl; mount --make-rprivate /
mount --bind "$1" /work; mount --bind "$2" /var/tl
P=$(cat "$3"); exec 3>"$4"
extra=()
if [ "$5" = 1 ]; then extra=(--append-system-prompt "$(cat /opt/blood/share/skill/SKILL.md)

The files this guide refers to are in /opt/blood/share/skill.")
else mount -t tmpfs none /opt/blood/share; mount --bind /opt/harness/blood-noguide /usr/local/bin/blood; fi
mount -t tmpfs none /opt/harness
mount -t tmpfs none /home/user; mount -t tmpfs none /root/.claude/projects; mount -t tmpfs none /tmp
cd /work; unset CLAUDE_EFFORT CLAUDE_CODE_USER_EMAIL
export CLAUDE_CODE_SHELL_PREFIX=/usr/local/lib/sh/run
exec timeout 900 claude -p "$P" --model "$6" --effort "$7" --output-format stream-json --verbose --setting-sources "" --strict-mcp-config --disable-slash-commands --tools "Bash,Read,Edit,Write,Glob,Grep" --permission-mode acceptEdits --allowedTools "Bash Read Edit Write Glob Grep" --no-session-persistence >&3 2>&1 </dev/null
