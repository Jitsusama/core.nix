# shellcheck shell=bash
# Runs the Quickshell test in ./shell.qml, tests/marked-away.qml, and
# reads what it left in its log of each press on the Marked Away row,
# which is all the journal tells of one: a line for each press the door
# answered, with what it exited with and its own line, in the order the
# cases press, one for the press whose program couldn't be started, and
# none for the press made while one was being asked. The
# test's own cases read what the row and its drawer say; a press whose
# door refused changes nothing else, so only its line tells afterwards
# why the mark still stood.
#
# Usage: marked-away-said.sh QS, QS being Quickshell's own program.
set -euo pipefail

qs=$1
if ! timeout 60 "$qs" -p shell.qml > heard 2>&1; then
  cat heard
  exit 1
fi

# grep exits 1 where it finds none, which is an answer here.
press="launcher: (said back at the desk|the press to say he's back ended)"
grep -a -o -E "${press}[^[:cntrl:]]*" heard > said || true
ended="launcher: the press to say he's back ended"
if ! diff said - << LINES; then
$ended 1: nothing was marked: nobody is there
launcher: said back at the desk: marked here at 2026-12-12T21:00:00.000Z
$ended 2: back takes nothing after it
$ended -1: couldn't be started
$ended 3: this is a cloud machine: press it there
LINES
  echo "FAIL said the press's lines above marked <, meant those marked >, in that order" >&2
  cat heard
  exit 1
fi
