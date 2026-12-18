# shellcheck shell=bash
# copy-text as a Mac's node runs it, with a stand-in for macOS' clipboard
# tool, which only a Mac has (tests/held.sh, which keeps what it is fed
# where HELD names). With no environment but what the stand-in reads, the
# program feeds the tool the text on its standard input byte for byte,
# telling it the letters are UTF-8, runs nothing in it and says its
# bytes. A word, no text and text holding a NUL byte are refused before
# the tool is started, so the clipboard keeps what it held. Where the
# tool fails, it says so and ends 69.
# usage: copies-text-on-a-mac.sh <copy-text> <held>
set -euo pipefail

copy=$1
held=$2

# Ends the case, saying what went wrong.
wrong() {
  printf 'FAIL: %s\n' "$*" >&2
  exit 1
}

# Letters of more than one byte, marks a shell would run, and line
# breaks at its end, which a variable read carelessly would drop.
printf '%s\n\n\n' "naïve → \$(touch ran); \`touch ran\`" > text
heard=$(env -i HELD="$held" "$copy" < text) || wrong "a Mac's copy-text failed: $heard"
bytes=$(wc -c < text)
[ "$heard" = "asked the desktop here to hold $bytes bytes of text on its clipboard" ] ||
  wrong "a Mac's copy-text said: $heard"
cmp -s text "$held" || wrong "the clipboard tool wasn't fed the text byte for byte"
read -r as < "$held.read-as" || wrong "the clipboard tool said no locale"
[ "$as" = UTF-8 ] || wrong "the clipboard tool was told the letters are $as, not UTF-8"
[ ! -e ran ] || wrong "a mark in the text ran on a Mac"

# An ask fed this file, with these words, ends 64 and leaves what the
# clipboard held.
turned_away() {
  local fed=$1 ended=0
  shift
  env -i HELD="$held" "$copy" "$@" < "$fed" > /dev/null 2>&1 || ended=$?
  [ "$ended" = 64 ] || wrong "a Mac's copy-text ended $ended, not 64, fed $fed and $# words"
  cmp -s text "$held" || wrong "a refused ask changed the clipboard, fed $fed"
}
printf 'a\0b' > nul
: > empty
turned_away text word
turned_away empty
turned_away nul

# The stand-in fails where nothing names its file, as macOS' tool does
# where no desktop takes the text.
ended=0
heard=$(env -i "$copy" < text 2>&1) || ended=$?
[ "$ended" = 69 ] || wrong "with a tool that failed it ended $ended, not 69: $heard"
[[ $heard == "this machine's desktop didn't answer, so nothing was copied"* ]] ||
  wrong "with a tool that failed it said: $heard"
