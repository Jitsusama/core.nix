#!/usr/bin/env bash
# Reads what the shell said running a case of the sessions', given as $1, for each line a check
# wants the shell itself to have written, given after it without the "sessions: " each opens
# with: on a person's own machine the reports are off, so an end said only through them was
# said nowhere there (2026-12-15). A wanted line is the shell's to its end, its why included:
# wanted only by its start, a line that lost its why passed, and so did an end that shares its
# start with another and was said through the reports alone (a council, 2026-12-15). Only a
# wanted line that itself ends in a space and three dots is a start, for a line that goes on
# in a figure no case can fix, as how long a window took. A check that wants none passes.
set -euo pipefail
said=$1
shift
failed=0

for line in "$@"; do
  wanted=$line
  ends='$'
  if [[ $line == *' ...' ]]; then
    wanted=${line%...}
    ends=''
  fi
  if ! grep -aF -- "sessions: $wanted" "$said" | grep -aqE -- "sessions: .{${#wanted}}$ends"; then
    echo "the shell wrote no line, wanted: sessions: $line"
    failed=1
  fi
done

if [ "$failed" -ne 0 ]; then
  echo "what the sessions said:"
  grep -a 'sessions:' "$said" || true
fi
exit "$failed"
