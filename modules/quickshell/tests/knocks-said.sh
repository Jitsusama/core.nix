# shellcheck shell=bash
# Runs the Quickshell test in ./shell.qml, tests/knocks.qml, and counts
# what it left in its log, which is all the journal tells of a knock: one
# line for each that sounded and for each one held, the held with why, and
# none for a notice that was due none. The test's own cases read what was
# spawned; a held knock spawns nothing, so only its line tells it from a
# knock that was lost.
#
# Usage: knocks-said.sh QS, QS being Quickshell's own program.
set -euo pipefail

qs=$1
if ! timeout 60 "$qs" -p shell.qml > heard 2>&1; then
  cat heard
  exit 1
fi

held="notices: held the knock for a message to Joel, since"
failed=0
while read -r times line; do
  # grep exits 1 where it counts none, which is an answer here.
  said=$(grep -a -c -F -- "$line" heard || true)
  if [ "$said" != "$times" ]; then
    echo "FAIL said $said times, meant $times: $line" >&2
    failed=1
  fi
done << LINES
2 notices: knocked for a message to Joel
1 notices: knocked for Joel's safe word
4 $held
1 $held notices are held
1 $held his desktop marks him away
1 $held his screen is locked
1 $held his desktop's keys have been still
LINES

if [ "$failed" -ne 0 ]; then
  cat heard
fi
exit "$failed"
