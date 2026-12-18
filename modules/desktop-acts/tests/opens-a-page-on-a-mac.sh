# shellcheck shell=bash
# open-page as a Mac's node runs it, with a stand-in for macOS' opener,
# which only a Mac has (tests/opened.sh, which says what it was given
# where OPENED names). With no environment but what the stand-in reads,
# the program starts the opener on the address, one word whole whatever
# marks it holds, having no niri to find. An address it refuses never
# reaches the opener: which those are is opens-a-page-on-niri.sh's to
# say, since both builds are one text. Where the opener fails, it says
# so and ends 69.
# usage: opens-a-page-on-a-mac.sh <open-page> <opened>
set -euo pipefail

open=$1
opened=$2

# Ends the case, saying what went wrong and what the opener was given.
wrong() {
  printf 'FAIL: %s\n' "$*" >&2
  local given
  given=$(cat "$opened" 2> /dev/null) || given=nothing
  printf 'the opener was given: %s\n' "$given" >&2
  exit 1
}

# Each mark is one a shell would run or split the address at.
address="https://pages.example/n?at=\$(touch ran)&by=\`touch ran\`;touch ran #a b"
heard=$(env -i OPENED="$opened" "$open" "$address") || wrong "a Mac's open-page failed: $heard"
[ "$heard" = "asked the desktop here to open $address" ] || wrong "a Mac's open-page said: $heard"
# The stand-in says how many words it was given, then each.
mapfile -t words < "$opened" || wrong "the opener was never started"
[ "${words[*]}" = "1 $address" ] || wrong "the address didn't reach the opener whole"
[ ! -e ran ] || wrong "a mark in the address ran on a Mac"
rm "$opened"

# A path of no shape named, and an address that is not https, end 64
# before the opener is started.
for address in https://pages.example/notes/7.patch http://pages.example/notes/7; do
  ended=0
  env -i OPENED="$opened" "$open" --path '/notes/[0-9]+' "$address" > /dev/null 2>&1 || ended=$?
  [ "$ended" = 64 ] || wrong "a Mac's open-page ended $ended, not 64, on $address"
done
[ ! -e "$opened" ] || wrong "a refused address reached the opener"

# The stand-in fails where nothing names its file, as macOS' opener does
# where no desktop takes the address.
ended=0
heard=$(env -i "$open" https://pages.example/notes/7 2>&1) || ended=$?
[ "$ended" = 69 ] || wrong "with an opener that failed it ended $ended, not 69: $heard"
[[ $heard == "this machine's desktop didn't answer, so nothing was opened"* ]] ||
  wrong "with an opener that failed it said: $heard"
