#!/bin/bash
# Puts the harness where the walled-off sessions find it. Needs root and Blood 0.0.22 in /opt/blood.
cd "$(dirname "$0")"; rm -rf /opt/harness; mkdir -p /opt/harness /usr/local/lib/sh
install -m755 iso.sh /opt/harness/iso.sh; install -m755 blood-wrapper.sh /opt/harness/blood-noguide
printf '#!/bin/bash\nexec /opt/blood/blood "$@"\n' >/usr/local/bin/blood; chmod 755 /usr/local/bin/blood
grep -v '^# ' shellwrap.sh >/usr/local/lib/sh/run; chmod 755 /usr/local/lib/sh/run
