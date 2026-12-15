#!/usr/bin/env bash
# Reads what the shell said running a case of Go To, given as $1, for each end the case's check
# wants told to the journal, one a line in the file given as $2, each without the "Go To" the
# journal's line opens with: on a person's own machine the
# reports are off, so a Go To that raised an ostiole, opened one, or left a window where it
# stood said nothing there of how it ended (2026-12-15). A check that lays no such file wants
# no line, and passes.
set -euo pipefail
said=$1
wanted=$2
failed=0
[ -e "$wanted" ] || exit 0

# A line ending in what's wanted, so one saying more after it doesn't pass for it.
while IFS= read -r line; do
  if ! WANTED="sessions: Go To $line" awk 'BEGIN { w = ENVIRON["WANTED"] }
    substr($0, length($0) - length(w) + 1) == w { found = 1 }
    END { exit !found }' "$said"; then
    echo "the journal wasn't told of a Go To's end, wanted: sessions: Go To $line"
    failed=1
  fi
done < "$wanted"

if [ "$failed" -ne 0 ]; then
  echo "what the sessions said:"
  grep -a 'sessions:' "$said" || true
fi
exit "$failed"
