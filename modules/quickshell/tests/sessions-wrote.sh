#!/usr/bin/env bash
# Reads what the shell said running a case of the sessions', given as $1, for each line a check
# wants the shell itself to have written, given after it without the "sessions: " each opens
# with: on a person's own machine the reports are off, so an end said only through them was
# said nowhere there (2026-12-15). A wanted line is the shell's to its end, its why included:
# wanted only by its start, a line that lost its why passed, and so did an end that shares its
# start with another and was said through the reports alone (a council, 2026-12-15). Only a
# wanted line that itself ends in a space and three dots is a start, for a line that goes on
# in a figure no case can fix, as how long a window took. A check that wants none is refused:
# a list emptied by a bad merge read nothing and passed (a council, 2026-12-15).
set -euo pipefail
said=$1
shift
failed=0

if [ "$#" -eq 0 ]; then
  echo "no line is wanted of what the sessions said: a check that reads it names one at least"
  exit 1
fi

for line in "$@"; do
  wanted="sessions: $line"
  whole=1
  if [[ $line == *' ...' ]]; then
    wanted="sessions: ${line%...}"
    whole=0
  fi
  # One reader of the whole file, the line's end judged on the words it found: two greps in a
  # pipe judged the end on any "sessions: " in the line, and the first was cut off once the
  # second had its match, which under pipefail read a line said often as never said.
  if ! wanted=$wanted whole=$whole awk '
    BEGIN { wanted = ENVIRON["wanted"]; whole = ENVIRON["whole"] }
    whole == 1 && length($0) >= length(wanted) \
      && substr($0, length($0) - length(wanted) + 1) == wanted { found = 1 }
    whole == 0 && index($0, wanted) > 0 { found = 1 }
    END { exit found ? 0 : 1 }
  ' "$said"; then
    echo "the shell wrote no line, wanted: sessions: $line"
    failed=1
  fi
done

if [ "$failed" -ne 0 ]; then
  echo "what the sessions said:"
  grep -a 'sessions:' "$said" || true
fi
exit "$failed"
