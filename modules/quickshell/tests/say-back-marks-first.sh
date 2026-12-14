# shellcheck shell=bash
# Holds what a press on the Marked Away row runs (../say-back.sh) to its
# word, with a node stood in that says how it was asked and whether the
# mark of someone at the keys stood fresh as it ran: the mark is written
# before the door is asked, over one long stale and where there was none;
# the door is asked as the harness's word is, and what it says and exits
# with pass through; his keys' ask tells the door the time of the mark
# they were read over, and a door from before it took one is asked again
# bare, which say-back says under its name; a door a signal ended under
# that ask ends say-back by the same signal, and one that exits with the
# number a stop's signal gives stops nothing; a door that isn't there is
# never run and is said
# with the way that works; `--there` only looks, and says nothing; one
# asked wrongly is refused; and a mark that can't be written is said and
# the door asked all the same, as it is where no runtime folder is told
# of. The launcher knows a door gone by the words say-back's line of one
# opens with, so the pattern it reads them by (ABSENT, in
# ../pieces/AwayMark.js) is read from that file and held to the line a
# run here wrote, and against say-back's other lines under its name; so
# is the pattern his keys' ask asked bare is known by (BARE, in
# ../pieces/AwayKeys.js). And the shell's own Options, as an account writes them, name say-back and
# the door in the harness's install for the press, and the same asked
# only to look. say-back is run as it ships, under the shell's errexit,
# nounset and pipefail (../home.nix's writeShellApplication), and what
# it left on stdout and on stderr are told apart.
#
# Usage: say-back-marks-first.sh SAY-BACK OPTIONS AWAY-MARK AWAY-KEYS,
# SAY-BACK being say-back.sh, OPTIONS the account's Options.qml,
# AWAY-MARK pieces/AwayMark.js and AWAY-KEYS pieces/AwayKeys.js.
set -euo pipefail

say_back=$1
options=$2
away_mark=$3
away_keys=$4
work=$(mktemp -d)
mkdir -p "$work/bin" "$work/run" "$work/sealed"
door=$work/pi-here.ts
: > "$door"
log=$work/log
before=$work/before
touch -d '2001-01-01' "$before"

# The node stood in: a line for how it was asked and one for the mark as
# it ran, then the door's line and its exit, each as the case set them,
# and as it set them for a door told a mark's time where it set those
# apart, as a door from before it took one answers. The line is said as
# the harness's door says its own (scripts/pi-here.ts in the harness):
# on stdout where it ends 0, what was marked, and on stderr where it
# doesn't, why nothing was. A case that sets one more line for stdout
# has it said there first, for every ask or only for one told a mark's
# time; and one that has the door die under a mark's time has it killed
# there, nothing said. One more line may be set for stderr above the
# door's, as a warning of node's own stands, and a door may be had to
# end under a mark's time with no line at all.
runs=$(command -v bash)
printf '#!%s\n' "$runs" > "$work/bin/node"
cat >> "$work/bin/node" << 'EOF'
{
  printf 'asked:'
  printf ' %s' "$@"
  echo
  if [ "$MARK" -nt "$BEFORE" ]; then
    echo "mark: fresh"
  elif [ -e "$MARK" ]; then
    echo "mark: stale"
  else
    echo "mark: none"
  fi
} >> "$LOG"
ends() {
  if [ "$2" -eq 0 ]; then
    echo "pi-here: $1"
  else
    echo "pi-here: $1" >&2
  fi
  exit "$2"
}
if [ -n "${TELLS:-}" ]; then
  echo "$TELLS"
fi
case " $* " in
*" --marked "*)
  if [ -n "${DIES_MARKED:-}" ]; then
    kill -s "$DIES_MARKED" "$$"
  fi
  if [ -n "${TELLS_MARKED:-}" ]; then
    echo "$TELLS_MARKED"
  fi
  if [ -n "${WARNS_MARKED:-}" ]; then
    echo "$WARNS_MARKED" >&2
  fi
  if [ -n "${MUTE_MARKED:-}" ]; then
    exit "$MUTE_MARKED"
  fi
  ends "${SAYS_MARKED:-$SAYS}" "${EXITS_MARKED:-$EXITS}"
  ;;
*) ;;
esac
ends "$SAYS" "$EXITS"
EOF
chmod +x "$work/bin/node"

# The shell say-back is run by, as it ships: under errexit, nounset and
# pipefail, its streams kept apart. It is a shell of its own so that
# what it says of a command a signal ended can be read (`left` below).
printf '#!%s\n' "$runs" > "$work/bin/reaper"
cat >> "$work/bin/reaper" << 'EOF'
bash -euo pipefail "$@" > "$OUT" 2> "$ERR"
exit "$?"
EOF
chmod +x "$work/bin/reaper"

# The same, for a say-back that may stop itself: a shell waits for
# ever on a command that stopped, so this one keeps watch of its jobs,
# under which a wait ends as the command stops. One still there once
# the wait is over stopped and didn't end: that is said, and it is
# ended. A signal's end goes unsaid by a shell that keeps such watch,
# so the cases of one are run by the other.
printf '#!%s\n' "$runs" > "$work/bin/stopper"
cat >> "$work/bin/stopper" << 'EOF'
set -m
bash -euo pipefail "$@" > "$OUT" 2> "$ERR" &
ran=$!
status=0
wait "$ran" || status=$?
if kill -0 "$ran" 2> /dev/null; then
  kill -s KILL "$ran"
  wait "$ran" 2> /dev/null || true
  echo "stopped" >&2
fi
exit "$status"
EOF
chmod +x "$work/bin/stopper"

failed=0
# What a run left: its exit, or the number the shell gives a signal that
# ended it, then what the node logged, then its stdout and its stderr,
# each line under the stream's name. Each exit is kept as it is seen,
# for the help's rows to be held to, and an end by a signal is none.
#
# say-back is run as it ships, which is under errexit, nounset and
# pipefail: run without them, the `||` its ask of a door told a time
# hangs on could be dropped and every case passed. The streams were
# printed one after the other with nothing between, so a line moved
# from one to the other passed too (a council, 2026-12-14).
#
# A signal's end and an exit of the same number read alike in `$?`.
# They are told apart by what a shell says of a command a signal
# ended, which it says of no exit: say-back is run by a shell of its
# own (`reaper` above), which says that line on its stderr as it reaps
# the command and says nothing else there. This one says none from
# inside the substitution a case reads it by.
#
# A case names the shell that runs say-back where it is the one that
# tells a stop (REAPER, `stopper` above), and where its exit is kept
# (SEEN) where that is no row of the help's: a number the door alone
# chose.
left() {
  local status=0 reaped
  : > "$log"
  PATH=$work/bin:$PATH LOG=$log BEFORE=$before MARK=$XDG_RUNTIME_DIR/someone-at-the-machine \
    OUT=$work/out ERR=$work/err "$work/bin/${REAPER:-reaper}" "$say_back" "$@" \
    2> "$work/reaped" || status=$?
  reaped=$(cat "$work/reaped")
  if [ "$reaped" = stopped ]; then
    echo "stopped itself, $status"
  elif [ -s "$work/reaped" ]; then
    echo "ended by a signal, $status"
  else
    echo "$status" >> "${SEEN:-$work/seen}"
    echo "exit $status"
  fi
  cat "$log"
  sed 's/^/out: /' "$work/out"
  sed 's/^/err: /' "$work/err"
}
# A case: its name, what its run should have left, and the run's words.
holds() {
  local what=$1 meant=$2 said
  shift 2
  said=$(left "$@")
  if [ "$said" != "$meant" ]; then
    printf 'FAIL %s:\n  said:\n%s\n  meant:\n%s\n' "$what" "$said" "$meant" >&2
    failed=1
  fi
}

export XDG_RUNTIME_DIR=$work/run SAYS="marked here" EXITS=0
asked="asked: --disable-warning=MODULE_TYPELESS_PACKAGE_JSON $door back"
over="$asked --marked 1797139536000"
wrongly="err: say-back takes the door's path, with only --there before it or --marked and
err: a whole count of milliseconds since 1970 after it, thirteen to fifteen digits
err: that don't open with 0
err:   try  say-back --help"
absent="err: say-back: this machine's pi has no door for a press yet ($work/none isn't there): \
tell a session on this machine you're back"
bared="err: say-back: this door takes no mark's time, so it is asked as a press asks"

touch -d '2000-01-01' "$XDG_RUNTIME_DIR/someone-at-the-machine"
holds "a press over a mark long stale writes the mark before it asks the door" \
  "exit 0
$asked
mark: fresh
out: pi-here: marked here" "$door"

rm "$XDG_RUNTIME_DIR/someone-at-the-machine"
holds "a press with no mark standing makes one before it asks the door" \
  "exit 0
$asked
mark: fresh
out: pi-here: marked here" "$door"

SAYS="nothing was marked" EXITS=20 holds "a door that refuses is passed on, its line and its exit" \
  "exit 20
$asked
mark: fresh
err: pi-here: nothing was marked" "$door"

SAYS="a cloud machine" EXITS=21 holds "a door on a machine that keeps no mark is passed on too" \
  "exit 21
$asked
mark: fresh
err: pi-here: a cloud machine" "$door"

SAYS="back takes nothing after it" EXITS=2 holds "a door asked wrongly is passed on as well" \
  "exit 2
$asked
mark: fresh
err: pi-here: back takes nothing after it" "$door"

# His keys' ask, with no press: the door is told the time of the mark
# they were read over, and what it says of a mark said since, or of
# nobody at the keys, passes through as any line and exit of its does.
# A door from before it took a time ends 2 and is asked again as a
# press asks it, the line of its 2 dropped: passed on, it stood above
# the answer that counted, and a door that then said nothing left it
# the last line the launcher read. It is known by that line, which the
# harness's door says of anything after `back` where it takes nothing
# there (lib/internal/away/desk-word.ts in the harness): a door that takes a time and
# ends 2 for a cause of its own says another, and was asked bare all
# the same, the mark coming off unweighed (a reader of the change that
# brought the time, 2026-12-14). The harness's door takes a time since
# its 9b8efe57 and says that line no more, so it is kept here as the
# older door's last word, read from the harness as it stood before.
# That it was asked bare is said under say-back's name, above what the
# door then answers: the journal's line for a mark taken off unweighed
# read as one a weighed ask left (a council, 2026-12-14).
# shellcheck disable=SC2016 # The door's own line, backticks and all.
older='back takes nothing after it: run `pi-here back`'
# Every case of his keys' ask ran over the mark the presses above had
# left fresh, so a say-back that wrote none under a mark's time passed
# them all (a council, 2026-12-14): it is made stale first here, and
# again before the door that is asked a second time.
touch -d '2000-01-01' "$XDG_RUNTIME_DIR/someone-at-the-machine"
holds "his keys' ask writes the mark over one long stale, then tells the door the time of \
the mark they were read over, and what it marked is passed on where the door said it" \
  "exit 0
$over
mark: fresh
out: pi-here: marked here" "$door" --marked 1797139536000

# The launcher reads both of the door's streams, and stderr alone is
# held back for the exit: stdout was no part of any case, so a say-back
# that dropped it under a mark's time passed them all.
TELLS="the mark is off" SAYS="nothing was marked" EXITS=20 \
  holds "what a door told a mark's time says on each stream is passed on by that stream" \
  "exit 20
$over
mark: fresh
out: the mark is off
err: pi-here: nothing was marked" "$door" --marked 1797139536000

SAYS="a mark said since stands" EXITS=22 \
  holds "a door that finds a mark said since is passed on, its line and its exit" \
  "exit 22
$over
mark: fresh
err: pi-here: a mark said since stands" "$door" --marked 1797139536000

SAYS="nobody is at the keys" EXITS=23 \
  holds "a door that finds nobody at the keys is passed on, its line and its exit" \
  "exit 23
$over
mark: fresh
err: pi-here: nobody is at the keys" "$door" --marked 1797139536000

SAYS_MARKED="that time is none this door knows" EXITS_MARKED=2 \
  holds "a door that takes a time and ends 2 for a cause of its own is passed on, its line \
and its exit, and is never asked bare" \
  "exit 2
$over
mark: fresh
err: pi-here: that time is none this door knows" "$door" --marked 1797139536000

SAYS_MARKED=$older EXITS_MARKED=20 \
  holds "a door that says the older door's line and doesn't end 2 is passed on as well, and \
never asked bare" \
  "exit 20
$over
mark: fresh
err: pi-here: $older" "$door" --marked 1797139536000

# The older door is known by its line whole, as one line of what it
# left: known by five words found anywhere there, a door that takes a
# time and says of one it won't take a sentence built on them was
# asked bare, and no case told a wide match from a tight one (a
# council, 2026-12-14).
SAYS_MARKED="back takes nothing after it but --marked and a time" EXITS_MARKED=2 \
  holds "a door that ends 2 with a line that opens as the older door's does and goes on \
otherwise is passed on, and never asked bare" \
  "exit 2
$over
mark: fresh
err: pi-here: back takes nothing after it but --marked and a time" "$door" --marked 1797139536000
SAYS_MARKED="$older, as it was" EXITS_MARKED=2 \
  holds "so is one whose line holds the older door's whole and more after it" \
  "exit 2
$over
mark: fresh
err: pi-here: $older, as it was" "$door" --marked 1797139536000
WARNS_MARKED="it said pi-here: $older" MUTE_MARKED=2 \
  holds "and one whose line holds it whole with more before it" \
  "exit 2
$over
mark: fresh
err: it said pi-here: $older" "$door" --marked 1797139536000
MUTE_MARKED=2 holds "a door that ends 2 and says no line is passed on, and never asked bare" \
  "exit 2
$over
mark: fresh" "$door" --marked 1797139536000

touch -d '2000-01-01' "$XDG_RUNTIME_DIR/someone-at-the-machine"
SAYS_MARKED=$older EXITS_MARKED=2 \
  holds "a door from before it took a time is asked again bare, the mark written before \
the first ask, its line of being asked wrongly never passed on and say-back's own, that \
it was asked bare, said in its place" \
  "exit 0
$over
mark: fresh
$asked
mark: fresh
out: pi-here: marked here
$bared" "$door" --marked 1797139536000
# grep exits 1 where it finds none, which is said further on.
grep '^say-back:' "$work/err" > "$work/bare" || true

SAYS_MARKED=$older EXITS_MARKED=2 SAYS="nothing was marked" EXITS=20 \
  holds "and what that door then answers, asked bare, is what is passed on" \
  "exit 20
$over
mark: fresh
$asked
mark: fresh
$bared
err: pi-here: nothing was marked" "$door" --marked 1797139536000

# Node may say a line of its own above the door's, a warning, so the
# older door's line is looked for among the lines and not as the whole
# of them; what stood above it is dropped with it, since the same ask
# made again says it again.
WARNS_MARKED="(node:12) Warning: stood in" SAYS_MARKED=$older EXITS_MARKED=2 \
  holds "an older door's line under a line of node's own is known all the same, and both \
are dropped" \
  "exit 0
$over
mark: fresh
$asked
mark: fresh
out: pi-here: marked here
$bared" "$door" --marked 1797139536000

# Only stderr is held back for the exit. What a door that then ended 2
# as the older one does had put on stdout is passed on as it came, above
# what it answers asked bare: the harness's older door says nothing
# there, so nothing of it is dropped, and this holds what would be.
TELLS_MARKED="said before it ended" SAYS_MARKED=$older EXITS_MARKED=2 \
  holds "what a door from before it took a time said on stdout, told one, is passed on \
above its answer asked bare" \
  "exit 0
$over
mark: fresh
$asked
mark: fresh
out: said before it ended
out: pi-here: marked here
$bared" "$door" --marked 1797139536000

# A press becomes the door, so a signal that ends the door ends the
# press. His keys' ask keeps the door's stderr until its exit is known,
# so it is no longer the door: a door a signal ended there came to the
# launcher as an exit of 128 and the signal's number, which it reads as
# no signal, and the journal's line for it changed with nothing run to
# hold either (a council, 2026-12-14). say-back ends itself by the same
# signal, and never asks the door again.
DIES_MARKED=KILL \
  holds "a door a signal ended, told a mark's time, ends say-back by that signal, and is \
never asked bare" \
  "ended by a signal, 137
$over
mark: fresh" "$door" --marked 1797139536000
DIES_MARKED=TERM \
  holds "and by whichever signal it was" \
  "ended by a signal, 143
$over
mark: fresh" "$door" --marked 1797139536000
# A signal that stops ends nothing, so no door's end bears its number:
# a door that exits with one by its own hand had say-back send itself
# that signal and stop, the launcher's ask never coming back and the
# press withdrawn while it stood (HBZALA tried it, 2026-12-14). Such
# an exit passes on as the door's own.
for stops in 147 148 149 150; do
  REAPER=stopper SEEN=/dev/null SAYS_MARKED="ended of its own accord" EXITS_MARKED=$stops \
    holds "a door that exits $stops, the number a signal that stops would give, is passed \
on, and say-back stops nothing" \
    "exit $stops
$over
mark: fresh
err: pi-here: ended of its own accord" "$door" --marked 1797139536000
done

holds "a time of fifteen digits is the longest the door takes, and is passed to it" \
  "exit 0
$asked --marked 123456789012345
mark: fresh
out: pi-here: marked here" "$door" --marked 123456789012345
holds "--marked with no time is refused" "exit 64
$wrongly" "$door" --marked
holds "--marked with a time that is nothing is refused" "exit 64
$wrongly" "$door" --marked ""
holds "--marked with a time that isn't digits alone is refused" "exit 64
$wrongly" "$door" --marked 17971395x6000
holds "--marked with a time of sixteen digits is refused" "exit 64
$wrongly" "$door" --marked 1234567890123456
holds "a time of thirteen digits is the shortest the door takes, and is passed to it" \
  "exit 0
$asked --marked 1000000000000
mark: fresh
out: pi-here: marked here" "$door" --marked 1000000000000
# The door takes thirteen digits that open with 0 and reads them as a
# time before 2001, which every leave is newer than, so it ends 22 for
# good: no time the launcher reads is one, so it is ours asked wrongly.
holds "--marked with a time that opens with 0 is refused, the door never asked" "exit 64
$wrongly" "$door" --marked 0797139536000
# A count of seconds, which the door ends 2 over, is ours asked wrongly
# and is refused here as that, the door never asked.
SAYS_MARKED="a time of thirteen digits or more" EXITS_MARKED=2 \
  holds "--marked with a time of twelve digits, a count of seconds among them, is refused" \
  "exit 64
$wrongly" "$door" --marked 179713953600
SAYS_MARKED="a time of thirteen digits or more" EXITS_MARKED=2 \
  holds "--marked with a count of seconds is refused, the door never asked" "exit 64
$wrongly" "$door" --marked 1797139536
holds "--marked before the door is refused" "exit 64
$wrongly" --marked 1797139536000 "$door"
holds "--marked with no door is refused" "exit 64
$wrongly" "" --marked 1797139536000
holds "--marked and --there together are refused" "exit 64
$wrongly" --there "$door" --marked 1797139536000

touch -d '2000-01-01' "$XDG_RUNTIME_DIR/someone-at-the-machine"
holds "a door that isn't there is never run, marks nothing, says the way that works and ends \
by the exit for what it needs not being there, not as a program that failed" \
  "exit 69
$absent" "$work/none"
cp "$work/err" "$work/gone"
holds "--there says a door that is there and runs nothing" "exit 0" --there "$door"
holds "--there says a door that isn't by its exit alone, since it is asked each minute" \
  "exit 1" --there "$work/none"
if [ "$XDG_RUNTIME_DIR/someone-at-the-machine" -nt "$before" ]; then
  echo "FAIL a run that asked no door still wrote the mark of someone at the keys" >&2
  failed=1
fi

holds "a press that names no door is refused" "exit 64
$wrongly"
holds "a press that names more than a door is refused" "exit 64
$wrongly" "$door" back
holds "--there with no door is refused" "exit 64
$wrongly" --there

chmod 500 "$work/sealed"
XDG_RUNTIME_DIR=$work/sealed \
  holds "a mark that can't be written is said, and the door asked all the same" \
  "exit 0
$asked
mark: none
out: pi-here: marked here
err: say-back: couldn't mark someone at the keys ($work/sealed/someone-at-the-machine), so \
the door may say nobody is there" "$door"
# grep exits 1 where it finds none, which is said further on.
grep '^say-back:' "$work/err" > "$work/unmarked" || true

XDG_RUNTIME_DIR='' holds "a press told of no runtime folder asks the door, which says so itself" \
  "exit 0
$asked
mark: none
out: pi-here: marked here" "$door"

# Nothing run tied say-back's line of a door that isn't there to the
# pattern the launcher knows it by: each side held a copy of its own, so
# either reworded alone passed every case, and the row then kept
# offering a press on a door that was gone (a council, 2026-12-13). The
# pattern is read from the piece's own source, as the one line it is
# written on, and put to what the run above left on stderr; and to
# say-back's line that it couldn't mark, which the run over a sealed
# folder left and which must not be taken for it. It is read as Perl's patterns are,
# which read every part of this one as Quickshell's engine does; one
# that came to hold a part they read apart would need another reader.
sed -n -E 's|^const ABSENT = /(.*)/;$|\1|p' "$away_mark" > "$work/pattern"
found=$(wc -l < "$work/pattern")
if [ "$found" -ne 1 ]; then
  echo "FAIL pieces/AwayMark.js holds $found lines that read 'const ABSENT = /.../;', meant" \
    "one: the pattern the launcher knows a door gone by couldn't be read" >&2
  failed=1
else
  pattern=$(cat "$work/pattern")
  if ! grep -q -P -- "$pattern" "$work/gone"; then
    echo "FAIL the launcher's pattern for a door gone, $pattern, doesn't match the line" \
      "say-back wrote of one:" >&2
    cat "$work/gone" >&2
    failed=1
  fi
  if ! [ -s "$work/unmarked" ]; then
    echo "FAIL the run whose mark couldn't be written left no line under say-back's name" \
      "to hold the launcher's pattern against" >&2
    failed=1
  elif grep -q -P -- "$pattern" "$work/unmarked"; then
    echo "FAIL the launcher's pattern for a door gone, $pattern, matches say-back's line" \
      "that it couldn't mark, so a door that then ended 69 would be forgotten:" >&2
    cat "$work/unmarked" >&2
    failed=1
  fi
  if grep -q -P -- "$pattern" "$work/bare"; then
    echo "FAIL the launcher's pattern for a door gone, $pattern, matches say-back's line" \
      "that a door was asked bare, so a door that then ended 69 would be forgotten:" >&2
    cat "$work/bare" >&2
    failed=1
  fi
fi

# The launcher's journal says that his keys' ask was asked bare where
# say-back's line of that stands on stderr, known by a pattern of its
# own (BARE, in pieces/AwayKeys.js), read and held as the one above is:
# to the line a run here wrote, and against say-back's two other lines.
sed -n -E 's|^const BARE = /(.*)/;$|\1|p' "$away_keys" > "$work/bare-pattern"
found=$(wc -l < "$work/bare-pattern")
if [ "$found" -ne 1 ]; then
  echo "FAIL pieces/AwayKeys.js holds $found lines that read 'const BARE = /.../;', meant" \
    "one: the pattern the launcher knows an ask made bare by couldn't be read" >&2
  failed=1
else
  pattern=$(cat "$work/bare-pattern")
  if ! [ -s "$work/bare" ]; then
    echo "FAIL the run that asked an older door bare left no line under say-back's name" \
      "to hold the launcher's pattern to" >&2
    failed=1
  elif ! grep -q -P -- "$pattern" "$work/bare"; then
    echo "FAIL the launcher's pattern for an ask made bare, $pattern, doesn't match the" \
      "line say-back wrote of one:" >&2
    cat "$work/bare" >&2
    failed=1
  fi
  if grep -q -P -- "$pattern" "$work/gone" "$work/unmarked"; then
    echo "FAIL the launcher's pattern for an ask made bare, $pattern, matches another of" \
      "say-back's lines, so the journal would say an ask was bare that wasn't:" >&2
    cat "$work/gone" "$work/unmarked" >&2
    failed=1
  fi
fi

bash "$say_back" --help > "$work/help"
if ! grep -q '^say-back  ' "$work/help"; then
  echo "FAIL --help didn't open with the command's name and what it does" >&2
  failed=1
fi
# The help's exits once drifted from the script's, and the list that
# then held them was a third kept by hand, with no row for one number
# and nothing asked of a row no case ended with (a council,
# 2026-12-13). The rows are held to the exits the cases above saw, each
# way. A row is known by its number alone, so two rows' words changed
# about pass; and that node ends 1 or 9 is the help's sentence held to
# itself, no node being here to ask.
sort -un "$work/seen" > "$work/ended"
sed -n '/^EXIT$/,$p' "$work/help" | sed -n -E 's/^  ([0-9]+) .*/\1/p' | sort -un > "$work/rows"
if ! diff "$work/ended" "$work/rows" > "$work/drift"; then
  echo "FAIL --help's EXIT rows (>) aren't the exits the cases here saw say-back end with (<):" >&2
  cat "$work/drift" >&2
  failed=1
fi
if ! grep -q -F 'node itself ends 1 or 9' "$work/help"; then
  echo "FAIL --help doesn't say that node's own 1 and 9 pass through where it couldn't" \
    "run the door" >&2
  failed=1
fi
if ! grep -q -F 'A door that takes no --marked is asked without it' "$work/help"; then
  echo "FAIL --help doesn't say that a door that takes no --marked is asked without it," \
    "which no row of its exits tells" >&2
  failed=1
fi
if ! grep -q -F 'A signal that ends the door ends say-back' "$work/help"; then
  echo "FAIL --help doesn't say that a signal that ends the door ends say-back, which no" \
    "row of its exits tells" >&2
  failed=1
fi

# The door is named by its place in the harness's install, whose folder
# the account's own settings say, so only its end is held here.
runs='"/nix/store/[^"]*/bin/say-back"'
installed='"/[^"]*/current/scripts/pi-here\.ts"'
wired="backDoor: \(\{\"says\":\[$runs,$installed\],\"there\":\[$runs,\"--there\",$installed\]\}\)"
if ! grep -q -E "$wired" "$options"; then
  echo "FAIL the shell's Options don't name say-back and the harness's door for the press:" >&2
  grep 'backDoor:' "$options" >&2 || echo "  they name no backDoor at all" >&2
  failed=1
fi
exit "$failed"
