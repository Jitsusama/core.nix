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
# Each test is ended by a bound of sixty seconds, and one ended so once
# failed with no word of its own (a council, 2026-12-13): that it was
# the bound is said after the log, where a failed build's last lines
# show it, with the last thing the test said it waited on, which each
# test that waits says as it takes a wait up, or that it said none, as
# the clock's test never does. What is said of a bound is held first,
# over a log stood in, since no run that passes reaches it (a later
# council, that day); that timeout ends a test at the bound with 124 is
# read, not run.
#
# Usage: marked-away-said.sh QS BARE, QS being Quickshell's own program
# and BARE the vocabulary's file.
set -euo pipefail

qs=$1
bare=$2

bound=60
waiting='marked-away[a-z-]*: waiting on the piece[^[:cntrl:]]*'

# Leaves in ./waited the last wait the log in ./heard names, nothing
# where it names none.
waited() {
  grep -a -o -E "$waiting" heard > waits || true
  tail -n 1 waits > waited
}

# What is said of a test's end (its exit, then its file), its log in
# ./heard: nothing where it ended well, and otherwise the log, and after
# it, where the bound ended it, that it did and the last wait the log
# names.
ended() {
  local last
  if [ "$1" -eq 0 ]; then
    return 0
  fi
  cat heard
  if [ "$1" -eq 124 ]; then
    waited
    last=$(cat waited)
    echo "FAIL $2 was stopped at its bound of $bound seconds; the last it said it waited" \
      "on: ${last:-nothing, it said no wait}" >&2
  fi
}

# Runs the test in the file named, its log kept in ./heard.
ran() {
  local code=0
  timeout "$bound" "$qs" -p "$1" > heard 2>&1 || code=$?
  ended "$code" "$1"
  if [ "$code" -ne 0 ]; then
    exit 1
  fi
}

printf '%s\n' 'marked-away: waiting on the piece for a door' 'launcher: a line between' \
  'marked-away-unsaid: waiting on the piece for step 3: a stood-in step' 'a last line' > heard
ended 124 stood.qml > bound.said 2>&1
{
  ended 124 stood.qml > /dev/null
  echo 'no wait is named here' > heard
  ended 124 still.qml > /dev/null
  ended 1 failed.qml > /dev/null
  ended 0 passed.qml >&2
} 2> bound.last
if ! diff bound.last - << LINES; then
FAIL stood.qml was stopped at its bound of 60 seconds; the last it said it waited on: \
marked-away-unsaid: waiting on the piece for step 3: a stood-in step
FAIL still.qml was stopped at its bound of 60 seconds; the last it said it waited on: \
nothing, it said no wait
LINES
  echo "FAIL said of tests the bound ended the lines above marked <, meant those marked >:" \
    "one for each of two the bound ended, the last wait its log names or that it names" \
    "none, and none for a test that failed in its own time or passed" >&2
  exit 1
fi
last=$(tail -n 1 bound.said)
if [ "$last" = "a last line" ]; then
  echo "FAIL said that the bound ended a test before its log, where a failed build's last" \
    "lines don't show it" >&2
  exit 1
fi

ran shell.qml

# The press's test names each wait as it takes one up, which the bound's
# line is read from: its last is the last press the cases make.
waited
last=$(cat waited)
meant="marked-away: waiting on the piece for a press to end over"
meant="$meant this is a cloud machine: press it there 21"
if [ "$last" != "$meant" ]; then
  echo "FAIL the press's test last said it waited on \"$last\", meant \"$meant\"" >&2
  cat heard
  exit 1
fi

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
