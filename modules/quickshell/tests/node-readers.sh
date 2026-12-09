# shellcheck shell=bash
# Fails where a connection the shell holds to a realm's node says no reader,
# nor the place it watches, beside its socket, and says how many it found:
# a stall hearing one of its lines names which of them spoke only by that
# word (Hearing.notedAs). A Daemon is read from its opening line to the
# first line that only closes a brace, so its reader is said before any
# handler of its own. None found at all fails too, since the reading would
# then hold nothing.
#
# Usage: node-readers.sh SHELL, SHELL being the folder of the shell's QML.
set -euo pipefail

cd "$1"
find . -name '*.qml' -print0 | sort -z | xargs -0 awk '
  FNR == 1 { inside = 0 }
  /Daemon \{[ \t]*$/ { inside = 1; node = 0; named = 0; at = FILENAME ":" FNR; next }
  inside && /nodePath|\/mycelium\// { node = 1 }
  inside && /readBy: "[^"]|place: / { named = 1 }
  inside && /^[ \t]*\}[ \t]*$/ {
    inside = 0
    if (node) count++
    if (node && !named) { print at ": a connection to a node names no reader"; unnamed++ }
  }
  END {
    print count + 0 " connections to a node, " unnamed + 0 " naming no reader"
    exit unnamed > 0 || count == 0
  }'
