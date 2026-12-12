# shellcheck shell=bash
# Runs the Quickshell test in ./shell.qml, tests/knocks.qml, and reads
# what it left in its log, which is all the journal tells of a knock: one
# line for each that sounded and for each one held, the held with why, and
# none for a notice that was due none. The test's own cases read what was
# spawned; a held knock spawns nothing, so only its line tells it from a
# knock that was lost. The lines are read in the order the cases make
# them: counted wherever they stood, a knock held by one thing and said
# as held by another passed (a council, 2026-12-12). The last ten are
# his safe word's across the two clocks' faults, two for each.
#
# Usage: knocks-said.sh QS, QS being Quickshell's own program.
set -euo pipefail

qs=$1
if ! timeout 60 "$qs" -p shell.qml > heard 2>&1; then
  cat heard
  exit 1
fi

# grep exits 1 where it finds none, which is an answer here.
grep -a -o -E 'notices: (knocked|held the knock) for [^[:cntrl:]]*' heard > said || true
held="notices: held the knock for a message to Joel, since"
knocked="notices: knocked for a message to Joel"
word="notices: knocked for Joel's safe word"
if ! diff said - << LINES; then
$knocked
$knocked
$knocked
$held notices are held
$held his desktop marks him away
$held his screen is locked
$held his desktop's keys have been still
$held his screen is locked
$word
$held his screen is locked
$held his screen is locked
$knocked
$held his screen is locked
$knocked
$word
$knocked
$word
$word
$knocked
$word
$word
$knocked
$knocked
$knocked
$word
$word
$word
$word
$word
$word
$word
$word
$word
$word
LINES
  echo "FAIL said the knock lines above marked <, meant those marked >, in that order" >&2
  cat heard
  exit 1
fi
