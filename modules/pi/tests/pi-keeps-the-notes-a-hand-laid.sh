# shellcheck shell=bash
# Runs the step that keeps a hand's notes for pi (modules/pi/keeps-notes.sh)
# over each thing it can meet where pi's notes go. No file, the declared
# notes byte for byte and a link are left as they are with nothing said;
# a file a hand wrote is moved beside itself and a line names where it
# went and the option that has every session read it again; and a second
# one keeps the first, numbered.
# usage: pi-keeps-the-notes-a-hand-laid.sh <the step's program>
set -euo pipefail

step=$1
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir "$work/agent"
notes=$work/agent/AGENTS.md
declared=$work/declared
printf 'the declared notes\n' > "$declared"

# Says which of this file's cases went wrong, and ends it.
wrong() {
  echo "pi-keeps-the-notes-a-hand-laid: $1" >&2
  exit 1
}

# What stands in the folder pi's notes go in, and what a file there holds.
stands() {
  ls -A "$work/agent"
}
holds() {
  cat "$notes$1"
}

# Runs the step, keeping what it said.
keeps() {
  said=$(bash "$step" "$notes" "$declared" 2>&1) || wrong "the step failed: $said"
}

keeps
[ -z "$said" ] || wrong "with no notes there it said: $said"
there=$(stands)
[ -z "$there" ] || wrong "with no notes there it made: $there"

cp "$declared" "$notes"
keeps
[ -z "$said" ] || wrong "over the declared notes laid by a hand it said: $said"
[ -f "$notes" ] || wrong "the declared notes laid by a hand were moved"
[ ! -e "$notes.laid-by-hand" ] || wrong "the declared notes laid by a hand were kept aside"

rm "$notes"
printf 'what a link leads to\n' > "$work/elsewhere"
ln -s "$work/elsewhere" "$notes"
keeps
[ -z "$said" ] || wrong "over a link it said: $said"
[ -L "$notes" ] || wrong "a link was moved"
[ ! -e "$notes.laid-by-hand" ] || wrong "a link was kept aside"

rm "$notes"
printf 'a hand wrote this\n' > "$notes"
keeps
[ ! -e "$notes" ] || wrong "a hand's notes still stand where the declared ones go"
there=$(stands)
[ -f "$notes.laid-by-hand" ] || wrong "a hand's notes weren't kept: $there"
kept=$(holds .laid-by-hand)
[ "$kept" = 'a hand wrote this' ] || wrong "a hand's notes were kept as: $kept"
case $said in
*"$notes.laid-by-hand"*jitsusama.pi.notes*) ;;
*) wrong "the line doesn't say where the notes went and the option that takes them: $said" ;;
esac

printf 'a hand wrote this later\n' > "$notes"
keeps
kept=$(holds .laid-by-hand)
[ "$kept" = 'a hand wrote this later' ] || wrong "the later notes were kept as: $kept"
there=$(stands)
[ -f "$notes.laid-by-hand.~1~" ] || wrong "the earlier notes went: $there"
kept=$(holds .laid-by-hand.~1~)
[ "$kept" = 'a hand wrote this' ] || wrong "the earlier notes were kept as: $kept"
