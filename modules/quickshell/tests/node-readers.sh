# shellcheck shell=bash
# Fails where a connection the shell holds to a realm's node says no reader,
# nor the place it watches, beside its socket, and says how many it found:
# a stall hearing one of its lines names which of them spoke only by that
# word (Hearing.notedAs). A Daemon is read from its opening line to the
# first line that only closes a brace, so its reader is said before any
# handler of its own. It fails as well where two of them say one reader,
# which a stall's line couldn't tell apart, and where a node's socket is
# named outside any connection other than where it's made up or asked
# whether it's there: a connection given its socket by another name is
# one this can't place, and went by uncounted (#8991's round). None found
# at all fails too, since the reading would then hold nothing.
# node-readers-planted.sh sees it end each of those ways.
#
# Usage: node-readers.sh SHELL, SHELL being the folder of the shell's QML.
set -euo pipefail

cd "$1"
# shellcheck disable=SC2016 # An awk program, whose $0 is awk's to read.
find . -name '*.qml' -print0 | sort -z | xargs -0 awk '
  FNR == 1 { inside = 0; made = -1 }
  /Daemon \{[ \t]*$/ { inside = 1; node = 0; named = 0; said = ""; at = FILENAME ":" FNR; next }
  inside && /nodePath|\/mycelium\// { node = 1 }
  inside && /readBy: "[^"]|place: / { named = 1 }
  inside && match($0, /readBy: "[^"]+"/) { said = substr($0, RSTART + 9, RLENGTH - 10) }
  inside && /^[ \t]*\}[ \t]*$/ {
    inside = 0
    if (node) count++
    if (node && !named) { print at ": a connection to a node names no reader"; unnamed++ }
    if (node && said != "" && said in readers) {
      print at ": a connection to a node says the reader " said ", as " readers[said] " does"
      twice++
    }
    if (node && said != "") readers[said] = at
    next
  }
  inside || /^[ \t]*\/\// { next }
  /property string nodePath/ { made = FNR; next }
  /nodePath|\/mycelium\/.*\.sock/ {
    if (made == FNR - 1 || /nodePath !== ""/) next
    print FILENAME ":" FNR ": a node socket is named outside any connection"
    strayed++
  }
  END {
    print count + 0 " connections to a node, " unnamed + 0 " naming no reader"
    exit unnamed > 0 || twice > 0 || strayed > 0 || count == 0
  }'
