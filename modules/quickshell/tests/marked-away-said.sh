# shellcheck shell=bash
# Runs the Quickshell test in ./shell.qml, tests/marked-away.qml, and
# reads what it left in its log of each press on the Marked Away row,
# which is all the journal tells of one: a line for each press the door
# answered, with what it exited with and its own line, in the order the
# cases press, a fault said as one with every line it left on stderr,
# or that it left none, and that a signal ended it where one did,
# one for the press whose program couldn't be started, one
# for the press whose door ended after its mark had come off, one for
# the press whose door ended after its mark was said again, and none
# for the press made while one was being asked or for those a walk from
# outside made. The test's own cases read what the row and its drawer
# say; a press whose door refused changes nothing else, so only its line
# tells afterwards why the mark still stood.
#
# It then runs ./unsaid.qml, tests/marked-away-unsaid.qml, whose marks
# are its own, and reads the lines that say why a mark's day couldn't be
# said, each time written as WHEN: one for each of its two marks with no
# time, a mark coming off between them, none more where the second goes
# and is back inside one event, none for a mark whose day can be
# said or for no mark at all, and one for the mark that arrives in parts
# inside one event, of the time ahead of the clock it ends with and not
# of the moment it stood with none. Each line is read after the step
# that left it, which the test names by its number as it takes one up:
# a line too many once failed with no step named (a council,
# 2026-12-13). The same lines the press's cases
# leave in the first run are read by nothing: those marks are there for
# the door, and which of them the journal hears of moves with how the
# cases are grouped into events (a council, 2026-12-12).
#
# Then ./clocked.qml, tests/marked-away-clock.qml, whose cases say all
# they hold themselves; and ./unsaid.qml once more over BARE, a
# vocabulary with the mark's own words taken out, put where the shell
# reads its words, with MARKED_AWAY_WORDS naming that stage.
#
# A test that waits on the piece is ended by a bound of sixty seconds,
# and one ended so once failed with no word of its own (a council,
# 2026-12-13): that it was the bound is said, and the log's last line
# that opens "marked-away-unsaid: waiting" names what was waited on.
#
# Usage: marked-away-said.sh QS BARE, QS being Quickshell's own program
# and BARE the vocabulary's file.
set -euo pipefail

qs=$1
bare=$2

# Runs the test in the file named, its log kept in ./heard.
ran() {
  local ended=0
  timeout 60 "$qs" -p "$1" > heard 2>&1 || ended=$?
  if [ "$ended" -eq 124 ]; then
    echo "FAIL $1 was stopped at its bound of 60 seconds, still waiting on the piece" >&2
  fi
  if [ "$ended" -ne 0 ]; then
    cat heard
    exit 1
  fi
}

ran shell.qml

# grep exits 1 where it finds none, which is an answer here.
press="launcher: (said back at the desk|the press to say he's back ended)"
grep -a -o -E "${press}[^[:cntrl:]]*" heard > said || true
ended="launcher: the press to say he's back ended"
if ! diff said - << LINES; then
$ended 20: nothing was marked: nobody is there
launcher: said back at the desk: marked here at 2026-12-12T21:00:00.000Z
launcher: said back at the desk: marked here at 2026-12-12T22:00:00.000Z
$ended 2 by a fault: pi-here: back takes nothing after it
$ended -1 by a fault: couldn't be started
$ended 20: the mark was made again
$ended 1: nothing was marked: an older door
$ended 1 by a fault: file:///stood/pi-here.ts:3 | SyntaxError: stood in | Node.js v22
$ended 69: no door here: tell a session you are back
$ended -1 by a fault: a signal ended it; it left nothing on stderr or stdout
$ended 21: this is a cloud machine: press it there
LINES
  echo "FAIL said the press's lines above marked <, meant those marked >, in that order" >&2
  cat heard
  exit 1
fi

# A press that comes with no launcher to say whose Return it was is a
# fault of the shell's wiring, which nothing on the screen would tell: the
# cases make two, and each is written.
unowned="launcher: Say You're Back came with no launcher to say whose Return it was"
grep -a -c -F "$unowned" heard > unowned.count || true
read -r unowned_said < unowned.count
if [ "$unowned_said" != 2 ]; then
  echo "FAIL said $unowned_said lines of a press with no launcher behind it, meant 2" >&2
  cat heard
  exit 1
fi

ran unsaid.qml
undated="launcher: Marked Away can't say since when:"
stamp='[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9:.]+Z'
step="marked-away-unsaid: waiting on the piece for step"
grep -a -o -E "${undated}[^[:cntrl:]]*|${step} [0-9]+" heard > unsaid || true
sed -E "s/${stamp}/WHEN/" unsaid > unsaid.plain
if ! diff unsaid.plain - << LINES; then
$step 1
$undated the mark bears no time the shell takes: none, no number, or one from before 2020
$step 2
$step 3
$undated the mark bears no time the shell takes: none, no number, or one from before 2020
$step 4
$step 5
$step 6
$undated the mark's time, WHEN, is more than a minute ahead of this clock's
$step 7
LINES
  echo "FAIL said of marks with no day the lines above marked <, meant those marked >," \
    "each after the step that left it" >&2
  cat heard
  exit 1
fi

ran clocked.qml

cp -f "$bare" launcher/words.json
export MARKED_AWAY_WORDS=bare
ran unsaid.qml
