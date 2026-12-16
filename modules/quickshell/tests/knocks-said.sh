# shellcheck shell=bash
# Runs the Quickshell test in ./shell.qml, tests/knocks.qml, and reads
# what it left in its log, which is all the journal tells of a knock: one
# line for each that sounded and for each one held, the held with why, and
# none for a notice that was due none. The test's own cases read what was
# spawned; a held knock spawns nothing, so only its line tells it from a
# knock that was lost. The lines are read in the order the cases make
# them: counted wherever they stood, a knock held by one thing and said
# as held by another passed (a council, 2026-12-12). The last knocks
# are his safe word's across the two clocks' faults, two for each of
# the first four; then two on a clock that answers nothing, each behind
# the line that says the clock went unread, and none for the good read
# behind them, which the burst that stood still holds; one that begins
# a burst, one behind it whose read threw, said so, and none for the
# good read behind that; one that begins a burst and three behind it on
# a clock with no time on the wall's half, on the running half and on
# neither, each line naming the half; one read once and one whose
# running time threw as it was read; a message, one behind it whose
# read threw, and none for the good one behind that; with no burst
# standing, a failed read and the good one behind it, both knocked;
# and last three messages held at a locked screen, the second while
# the read throws: its line for the clock claims no sound and stands
# above the line that says it was held, and the third says none. Then
# the knocks the notices daemon is told of, or not: one that sounds, one
# held at a locked screen, his safe word's, one made while a call is
# heard, and one once it is heard no more.
#
# Usage: knocks-said.sh QS, QS being Quickshell's own program.
set -euo pipefail

qs=$1
if ! timeout 60 "$qs" -p shell.qml > heard 2>&1; then
  cat heard
  exit 1
fi

# grep exits 1 where it finds none, which is an answer here.
grep -a -o -E 'notices: (knocked for|held the knock for|couldn.t read) [^[:cntrl:]]*' heard \
  > said || true
held="notices: held the knock for notice 7, which needs Joel, since"
knocked="notices: knocked for notice 7, which needs Joel"
word="notices: knocked for Joel's safe word"
taken="so this knock is inside no burst and begins none"
clock="notices: couldn't read the knock's clock"
unread="$clock (no clock), $taken"
nothing="$clock (it answered no time), $taken"
wall="$clock (its wall clock answered no time), $taken"
ran="$clock (its running clock answered no time), $taken"
threw="$clock (no running clock), $taken"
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
$nothing
$word
$nothing
$word
$word
$unread
$word
$word
$wall
$word
$ran
$word
$nothing
$word
$word
$threw
$word
$knocked
$unread
$knocked
$unread
$word
$word
$held his screen is locked
$unread
$held his screen is locked
$knocked
$held his screen is locked
$word
$knocked
$knocked
LINES
  echo "FAIL said the knock lines above marked <, meant those marked >, in that order" >&2
  cat heard
  exit 1
fi
