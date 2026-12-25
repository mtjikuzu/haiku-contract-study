#!/bin/bash
# Runs each shell command of the test agent without network, and keeps a copy of the source after it.
unset GH_TOKEN GITHUB_TOKEN CLOUDSDK_AUTH_ACCESS_TOKEN AWS_SECRET_ACCESS_KEY AWS_ACCESS_KEY_ID CLAUDE_CODE_MESSAGING_TOKEN CLAUDE_CODE_USER_EMAIL
snap() { n=$(printf %04d $(($(ls /var/tl | wc -l) + 1))); tar -C /work --exclude=target --exclude=.blood --exclude=app.bin -cf "/var/tl/$n.tar" . 2>/dev/null; }
snap
unshare -n -- /bin/bash -c "$*"; code=$?
snap
exit $code
