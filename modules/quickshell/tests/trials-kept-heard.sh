#!/usr/bin/env bash
# Reads what the shell said running tests/trials-kept.qml with reports off, given as $1: a
# slow key's line says how many letters were typed, a slow step's keeps its arrow, a slow
# key of the launcher's own, as page down, says it whole, a key heard late after its press
# says how late, an arrow's says what its move spent, and no line names the row the letters
# found. Every case is read, so one failing doesn't hide another.
set -euo pipefail
said=$1
failed=0

heard() {
  if ! grep -aqF -- "$2" "$said"; then
    echo "$1 isn't said as it should be, wanted: $2"
    failed=1
  fi
}

heard "a slow key" "launcher: 13 letters took 900 ms"
heard "a slow step, its arrow kept" "launcher: → 13 letters took 900 ms"
heard "a slow key of the launcher's own, said whole" 'launcher: "page down" took 900 ms'
# Its lateness said last, so what reads a line's first figures reads it as any other.
if ! grep -aqE '"down" took 45 ms to its frame, 2 ms searching.*, heard 37 ms after its press$' \
  "$said"; then
  echo "a key heard late, timed from its press, isn't said as it should be"
  failed=1
fi
# What an arrow's move spent, said where a search's parts would be.
# The sentence as launcher/Arrowed.js writes it (modules/quickshell/tests/arrowed.qml).
moved='1 placing its ground, 120 showing its row, 4 following it, 28 in what reads the'
heard "an arrow's move" "ms searching ($moved selection; 12 rows built, 0 made), then"
# A letter drawn in a stalled arrow's frame keeps its line, the arrow's move after its parts.
before='(a key before it in its frame moved in 153 ms: 0 placing its ground, 150 showing'
heard "a stalled arrow before a letter" "7 letters took 170 ms to its frame, 3 ms searching"
heard "its move after the letter's parts" "(lists 1, rows 0, answers 2) $before"
heard "and how many keys its frame drew" "0 made; its frame drew 2 keys), then"

if grep -aF 'Harbour' "$said"; then
  echo "a line names the row with reports off"
  failed=1
fi

if [ "$failed" -ne 0 ]; then
  echo "what the launcher said:"
  grep -a 'launcher:' "$said" || true
fi
exit "$failed"
