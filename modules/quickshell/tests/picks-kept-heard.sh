#!/usr/bin/env bash
# Reads what the shell said running tests/picks-kept.qml, given as $1: a file of the picks or
# the latches that isn't read whole is said once, with where it is and where what it held is
# kept, a file that can't be loaded is said with where it is, a first start says nothing, and
# no line names a query that was left out. Every case is read, so one failing doesn't hide
# another.
set -euo pipefail
said=$1
failed=0

# How many lines say `$3`, which must be `$2`.
counted() {
  local times
  times=$(grep -acF -- "$3" "$said" || true)
  if [ "$times" -ne "$2" ]; then
    echo "$1 is said $times times, not $2, wanted: $3"
    failed=1
  fi
}

left="queries held no row that can be read, and are left out; what"
counted "a picks row left out" 1 "launcher: 1 of the picks' $left"
counted "a latches row left out" 1 "launcher: 1 of the latches' $left"
counted "a torn picks file" 1 \
  "launcher: the picks couldn't be read, so they start afresh: SyntaxError"
counted "a latches file holding a list" 1 \
  "launcher: the latches couldn't be read, so they start afresh: TypeError: it holds no table"
counted "a picks file that can't be loaded" 1 \
  "launcher-picks.json couldn't be loaded, so they start afresh and the file is left as it is"
# Each names its file and where what it held is kept.
counted "the picks set aside" 2 "launcher-picks.json held is kept as"
counted "the latches set aside" 2 "launcher-latches.json held is kept as"
counted "where the picks are kept" 2 "launcher-picks.json.unread"
counted "where the latches are kept" 2 "launcher-latches.json.unread"
# A first start, with neither file there, and a start with only the latches' gone, say
# nothing: these five are all the launcher says.
counted "the launcher's lines" 5 "launcher: "

if grep -a 'launcher: ' "$said" | grep -aF 'gone'; then
  echo "a line names a query that was left out"
  failed=1
fi

if [ "$failed" -ne 0 ]; then
  echo "what the launcher said:"
  grep -a 'launcher:' "$said" || true
fi
exit "$failed"
