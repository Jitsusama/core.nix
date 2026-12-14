# shellcheck shell=bash
# Holds what a press on the Marked Away row runs (../say-back.sh) to its
# word, with a node stood in that says how it was asked and whether the
# mark of someone at the keys stood fresh as it ran: the mark is written
# before the door is asked, over one long stale and where there was none;
# the door is asked as the harness's word is, and what it says and exits
# with pass through; his keys' ask tells the door the time of the mark
# they were read over, and a door from before it took one is asked again
# bare; a door that isn't there is never run and is said
# with the way that works; `--there` only looks, and says nothing; one
# asked wrongly is refused; and a mark that can't be written is said and
# the door asked all the same, as it is where no runtime folder is told
# of. The launcher knows a door gone by the words say-back's line of one
# opens with, so the pattern it reads them by (ABSENT, in
# ../pieces/AwayMark.js) is read from that file and held to the line a
# run here wrote, and against say-back's other line under its name. And
# the shell's own Options, as an account writes them, name say-back and
# the door in the harness's install for the press, and the same asked
# only to look.
#
# Usage: say-back-marks-first.sh SAY-BACK OPTIONS AWAY-MARK, SAY-BACK
# being say-back.sh, OPTIONS the account's Options.qml and AWAY-MARK
# pieces/AwayMark.js.
set -euo pipefail

say_back=$1
options=$2
away_mark=$3
work=$(mktemp -d)
mkdir -p "$work/bin" "$work/run" "$work/sealed"
door=$work/pi-here.ts
: > "$door"
log=$work/log
before=$work/before
touch -d '2001-01-01' "$before"

# The node stood in: a line for how it was asked and one for the mark as
# it ran, then the door's line on stderr and its exit, each as the case
# set them, and as it set them for a door told a mark's time where it
# set those apart, as a door from before it took one answers. A case
# that sets a line for stdout has it said there first.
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
if [ -n "${TELLS:-}" ]; then
  echo "$TELLS"
fi
case " $* " in
*" --marked "*)
  echo "pi-here: ${SAYS_MARKED:-$SAYS}" >&2
  exit "${EXITS_MARKED:-$EXITS}"
  ;;
*) ;;
esac
echo "pi-here: $SAYS" >&2
exit "$EXITS"
EOF
chmod +x "$work/bin/node"

failed=0
# What a run left: its exit, then what the node logged, then its stdout
# and its stderr. Each exit is kept as it is seen, for the help's rows to be held to.
left() {
  local status=0
  : > "$log"
  PATH=$work/bin:$PATH LOG=$log BEFORE=$before MARK=$XDG_RUNTIME_DIR/someone-at-the-machine \
    bash "$say_back" "$@" > "$work/out" 2> "$work/err" || status=$?
  echo "$status" >> "$work/seen"
  echo "exit $status"
  cat "$log"
  cat "$work/out"
  cat "$work/err"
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
wrongly="say-back takes the door's path, with only --there before it or --marked and
a whole count of milliseconds since 1970 after it, thirteen to fifteen digits
  try  say-back --help"
absent="say-back: this machine's pi has no door for a press yet ($work/none isn't there): \
tell a session on this machine you're back"

touch -d '2000-01-01' "$XDG_RUNTIME_DIR/someone-at-the-machine"
holds "a press over a mark long stale writes the mark before it asks the door" \
  "exit 0
$asked
mark: fresh
pi-here: marked here" "$door"

rm "$XDG_RUNTIME_DIR/someone-at-the-machine"
holds "a press with no mark standing makes one before it asks the door" \
  "exit 0
$asked
mark: fresh
pi-here: marked here" "$door"

SAYS="nothing was marked" EXITS=20 holds "a door that refuses is passed on, its line and its exit" \
  "exit 20
$asked
mark: fresh
pi-here: nothing was marked" "$door"

SAYS="a cloud machine" EXITS=21 holds "a door on a machine that keeps no mark is passed on too" \
  "exit 21
$asked
mark: fresh
pi-here: a cloud machine" "$door"

SAYS="back takes nothing after it" EXITS=2 holds "a door asked wrongly is passed on as well" \
  "exit 2
$asked
mark: fresh
pi-here: back takes nothing after it" "$door"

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
# brought the time, 2026-12-14).
# shellcheck disable=SC2016 # The door's own line, backticks and all.
older='back takes nothing after it: run `pi-here back`'
holds "his keys' ask tells the door the time of the mark they were read over" \
  "exit 0
$over
mark: fresh
pi-here: marked here" "$door" --marked 1797139536000

# The launcher reads both of the door's streams, and stderr alone is
# held back for the exit: stdout was no part of any case, so a say-back
# that dropped it under a mark's time passed them all.
TELLS="the mark is off" \
  holds "what a door told a mark's time says on stdout is passed on beside its line" \
  "exit 0
$over
mark: fresh
the mark is off
pi-here: marked here" "$door" --marked 1797139536000

SAYS="a mark said since stands" EXITS=22 \
  holds "a door that finds a mark said since is passed on, its line and its exit" \
  "exit 22
$over
mark: fresh
pi-here: a mark said since stands" "$door" --marked 1797139536000

SAYS="nobody is at the keys" EXITS=23 \
  holds "a door that finds nobody at the keys is passed on, its line and its exit" \
  "exit 23
$over
mark: fresh
pi-here: nobody is at the keys" "$door" --marked 1797139536000

SAYS_MARKED="that time is none this door knows" EXITS_MARKED=2 \
  holds "a door that takes a time and ends 2 for a cause of its own is passed on, its line \
and its exit, and is never asked bare" \
  "exit 2
$over
mark: fresh
pi-here: that time is none this door knows" "$door" --marked 1797139536000

SAYS_MARKED=$older EXITS_MARKED=20 \
  holds "a door that says the older door's line and doesn't end 2 is passed on as well, and \
never asked bare" \
  "exit 20
$over
mark: fresh
pi-here: $older" "$door" --marked 1797139536000

SAYS_MARKED=$older EXITS_MARKED=2 \
  holds "a door from before it took a time is asked again bare, and its line of being asked \
wrongly is never passed on" \
  "exit 0
$over
mark: fresh
$asked
mark: fresh
pi-here: marked here" "$door" --marked 1797139536000

SAYS_MARKED=$older EXITS_MARKED=2 SAYS="nothing was marked" EXITS=20 \
  holds "and what that door then answers, asked bare, is what is passed on" \
  "exit 20
$over
mark: fresh
$asked
mark: fresh
pi-here: nothing was marked" "$door" --marked 1797139536000

holds "a time of fifteen digits is the longest the door takes, and is passed to it" \
  "exit 0
$asked --marked 123456789012345
mark: fresh
pi-here: marked here" "$door" --marked 123456789012345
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
pi-here: marked here" "$door" --marked 1000000000000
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
say-back: couldn't mark someone at the keys ($work/sealed/someone-at-the-machine), so the \
door may say nobody is there
pi-here: marked here" "$door"
# grep exits 1 where it finds none, which is said further on.
grep '^say-back:' "$work/err" > "$work/unmarked" || true

XDG_RUNTIME_DIR='' holds "a press told of no runtime folder asks the door, which says so itself" \
  "exit 0
$asked
mark: none
pi-here: marked here" "$door"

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
