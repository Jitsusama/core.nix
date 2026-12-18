# shellcheck shell=bash # The check runs it with bash.
# Runs the start condition of the night's shedding of pi's spend ledger,
# the program named second, at clock times set by faketime, the program
# named first, beside stand-ins for the call's test and for a summary's
# process. It passes when the condition lets a shedding start from 06:00
# until 11:00 by UTC whatever the machine's own clock reads, only where
# the call's test ends 1, and only while no process of the account's
# runs `call-transcripts ask`; and ends 1 otherwise, which systemd reads
# as a condition unmet. The call's test taking past its 30 seconds isn't
# run here, where it would take them.
set -euo pipefail

faketime=$1
given=$2
here=$(mktemp -d)

# A stand-in for the call's test, which ends as its name says.
ends() {
  printf '#!/bin/sh\nexit %s\n' "$1" >"$here/ends-$1"
  chmod +x "$here/ends-$1"
  echo "$here/ends-$1"
}

# At the time named on the clock of the zone named, with the call's test
# ending as the third word says, the condition ends as the fourth says.
at() {
  local call status=0
  call=$(ends "$3")
  TZ=$1 "$faketime" "2026-12-10 $2" "$given" "$call" >/dev/null || status=$?
  if [ "$status" -ne "$4" ]; then
    echo "at $2 in $1, the call's test ending $3, the condition ended $status, not $4"
    exit 1
  fi
}

at UTC0 00:00:00 1 1
at UTC0 05:59:59 1 1
at UTC0 06:00:00 1 0
at UTC0 08:22:00 1 0
at UTC0 10:59:59 1 0
at UTC0 11:00:00 1 1
at UTC0 23:59:59 1 1

# The hours are UTC's on a machine five hours behind it: its 01:00 is
# 06:00, and its own 06:00 starts nothing.
at EST5 00:59:59 1 1
at EST5 01:00:00 1 0
at EST5 05:59:59 1 0
at EST5 06:00:00 1 1

# A call that is on starts nothing, nor does one that can't be told of.
at UTC0 08:22:00 0 1
at UTC0 08:22:00 2 1

# A summary being made starts nothing, and once it ends one starts.
mkdir "$here/bin"
echo 'sleep 60' >"$here/bin/call-transcripts"
bash "$here/bin/call-transcripts" ask a-model &
summary=$!
until tr '\0' ' ' <"/proc/$summary/cmdline" | grep -q ' ask '; do
  sleep 0.1
done
at UTC0 08:22:00 1 1
kill "$summary"
wait "$summary" || true
at UTC0 08:22:00 1 0
