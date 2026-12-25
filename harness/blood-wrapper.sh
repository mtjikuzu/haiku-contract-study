#!/bin/bash
for a in "$@"; do [ "$a" = guide ] && { echo "blood guide: not installed" >&2; exit 2; }; done
exec /opt/blood/blood "$@"
