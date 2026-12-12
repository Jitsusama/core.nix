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

fail() {
  echo "$1"
  exit 1
}

# Runs the step, keeping what it said.
keeps() {
  said=$(bash "$step" "$notes" "$declared" 2>&1) || fail "the step failed: $said"
}

keeps
[ -z "$said" ] || fail "with no notes there it said: $said"
[ -z "$(ls -A "$work/agent")" ] || fail "with no notes there it made: $(ls -A "$work/agent")"

cp "$declared" "$notes"
keeps
[ -z "$said" ] || fail "over the declared notes laid by a hand it said: $said"
[ -f "$notes" ] || fail "the declared notes laid by a hand were moved"
[ ! -e "$notes.laid-by-hand" ] || fail "the declared notes laid by a hand were kept aside"

rm "$notes"
printf 'what a link leads to\n' > "$work/elsewhere"
ln -s "$work/elsewhere" "$notes"
keeps
[ -z "$said" ] || fail "over a link it said: $said"
[ -L "$notes" ] || fail "a link was moved"
[ ! -e "$notes.laid-by-hand" ] || fail "a link was kept aside"

rm "$notes"
printf 'a hand wrote this\n' > "$notes"
keeps
[ ! -e "$notes" ] || fail "a hand's notes still stand where the declared ones go"
[ -f "$notes.laid-by-hand" ] || fail "a hand's notes weren't kept: $(ls -A "$work/agent")"
[ "$(cat "$notes.laid-by-hand")" = 'a hand wrote this' ] ||
  fail "a hand's notes were kept as: $(cat "$notes.laid-by-hand")"
case $said in
*"$notes.laid-by-hand"*jitsusama.pi.notes*) ;;
*) fail "the line doesn't say where the notes went and the option that takes them: $said" ;;
esac

printf 'a hand wrote this later\n' > "$notes"
keeps
[ "$(cat "$notes.laid-by-hand")" = 'a hand wrote this later' ] ||
  fail "the later notes were kept as: $(cat "$notes.laid-by-hand")"
[ -f "$notes.laid-by-hand.~1~" ] || fail "the earlier notes went: $(ls -A "$work/agent")"
[ "$(cat "$notes.laid-by-hand.~1~")" = 'a hand wrote this' ] ||
  fail "the earlier notes were kept as: $(cat "$notes.laid-by-hand.~1~")"
