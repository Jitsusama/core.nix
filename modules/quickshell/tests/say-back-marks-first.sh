# shellcheck shell=bash
# Holds what a press on the Marked Away row runs (../say-back.sh) to its
# word, with a node stood in that says how it was asked and whether the
# mark of someone at the keys stood fresh as it ran: the mark is written
# before the door is asked, over one long stale and where there was none;
# the door is asked as the harness's word is, and what it says and exits
# with pass through; a door that isn't there is never run and is said
# with the way that works; `--there` only looks, and says nothing; one
# asked wrongly is refused; and a mark that can't be written is said and
# the door asked all the same, as it is where no runtime folder is told
# of. And the shell's own Options, as an account writes them, name
# say-back and the door in the harness's install for the press, and the
# same asked only to look.
#
# Usage: say-back-marks-first.sh SAY-BACK OPTIONS, SAY-BACK being
# say-back.sh and OPTIONS the account's Options.qml.
set -euo pipefail

say_back=$1
options=$2
work=$(mktemp -d)
mkdir -p "$work/bin" "$work/run" "$work/sealed"
door=$work/pi-here.ts
: > "$door"
log=$work/log
before=$work/before
touch -d '2001-01-01' "$before"

# The node stood in: a line for how it was asked and one for the mark as
# it ran, then the door's line on stderr and its exit, each as the case
# set them.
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
echo "pi-here: $SAYS" >&2
exit "$EXITS"
EOF
chmod +x "$work/bin/node"

failed=0
# What a run left: its exit, then what the node logged, then its stderr.
# Each exit is kept as it is seen, for the help's rows to be held to.
left() {
  local status=0
  : > "$log"
  PATH=$work/bin:$PATH LOG=$log BEFORE=$before MARK=$XDG_RUNTIME_DIR/someone-at-the-machine \
    bash "$say_back" "$@" > "$work/out" 2> "$work/err" || status=$?
  echo "$status" >> "$work/seen"
  echo "exit $status"
  cat "$log"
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
wrongly="say-back needs the door's path and nothing else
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

touch -d '2000-01-01' "$XDG_RUNTIME_DIR/someone-at-the-machine"
holds "a door that isn't there is never run, marks nothing, says the way that works and ends \
by the exit for what it needs not being there, not as a program that failed" \
  "exit 69
$absent" "$work/none"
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

XDG_RUNTIME_DIR='' holds "a press told of no runtime folder asks the door, which says so itself" \
  "exit 0
$asked
mark: none
pi-here: marked here" "$door"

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
