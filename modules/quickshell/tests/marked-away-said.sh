# shellcheck shell=bash
# Runs the Quickshell test in ./shell.qml, tests/marked-away.qml, and
# reads what it left in its log of each press on the Marked Away row,
# which is all the journal tells of one: a line for each press the door
# answered, with what it exited with and its own line, in the order the
# cases press, one for the press whose program couldn't be started, one
# for the press whose door ended after its mark had come off, one for
# the press whose door ended after its mark was said again, and none
# for the press made while one was being asked or for those a walk from
# outside made. The test's own cases read what the row and its drawer
# say; a press whose door refused changes nothing else, so only its line
# tells afterwards why the mark still stood.
#
# It reads too the lines that say why a mark's day couldn't be said,
# each time written as WHEN: one for the mark whose time was ahead of the
# clock, which stood once the cases' first event was over, and none for
# the mark with no time that stood for a moment inside that event; then
# one for each mark with no time that is left standing after a mark with
# a day or no mark at all, two of them, none for the same said of the
# marks after each, none for the last mark with no time, which a mark
# with a day follows inside one event, and none for that mark or for no
# mark at all, which the cases end on.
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
launcher: said back at the desk: marked here at 2026-12-12T22:00:00.000Z
$ended 2: back takes nothing after it
$ended -1: couldn't be started
$ended 1: the mark was made again
$ended 3: this is a cloud machine: press it there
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

undated="launcher: Marked Away can't say since when:"
stamp='[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9:.]+Z'
grep -a -o -E "${undated}[^[:cntrl:]]*" heard > unsaid || true
sed -E "s/${stamp}/WHEN/" unsaid > unsaid.plain
if ! diff unsaid.plain - << LINES; then
$undated the mark's time, WHEN, is more than a minute ahead of this clock's
$undated the mark bears no time the shell takes: none, no number, or one from before 2020
$undated the mark bears no time the shell takes: none, no number, or one from before 2020
LINES
  echo "FAIL said of marks with no day the lines above marked <, meant those marked >" >&2
  cat heard
  exit 1
fi
