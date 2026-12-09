# shellcheck shell=bash # The check runs it with bash.
# Runs the night sweep's hours condition, the program named second, at
# clock times set by faketime, the program named first: it lets a sweep
# start from 01:00 until 05:00 and at no other hour, ending 1 then, which
# systemd reads as a condition unmet, so the unit is skipped unfailed.
set -euo pipefail

faketime=$1
given=$2

# At the time of day named, the condition ends as the second word says.
at() {
  local status=0
  "$faketime" "2026-12-10 $1" "$given" || status=$?
  if [ "$status" -ne "$2" ]; then
    echo "at $1 the night sweep's hours ended $status, not $2"
    exit 1
  fi
}

at 00:00:00 1
at 00:59:59 1
at 01:00:00 0
at 02:30:00 0
at 04:00:00 0
at 04:59:59 0
at 05:00:00 1
at 09:00:00 1
at 13:00:00 1
at 23:59:59 1
