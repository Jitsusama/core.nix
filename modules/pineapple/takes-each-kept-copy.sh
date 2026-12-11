#!/usr/bin/env bash
# Hands the mycelium named first each copy in the file named second, a
# copy a line, as a keep asked of a room in a realm named, where no
# node listens and nothing of the caller's environment but its PATH
# reaches the client, and fails on one it doesn't take. The client reads a copy before it asks
# its node, so one it takes ends as an ask no node answered does, 1 with
# nothing printed and its errors saying the node couldn't be asked; one
# it reads as no stop's record, as where the copy holds a field no room
# keeps, ends another way. Only the first ending is a copy taken: any
# other is said by the file's line, with how the client ended and what
# it said. A file that holds no line fails, nothing having been shown.
# This script's work goes in a temporary folder, removed as it ends. A
# last line that ends in no newline is handed as any other.
#
#   takes-each-kept-copy.sh MYCELIUM COPIES
set -euo pipefail

mycelium=$1
copies=$2
work=$(mktemp -d)
readonly work
trap 'rm -rf "${work}"' EXIT
shown=0
failed=0

while IFS= read -r copy || [ -n "$copy" ]; do
  shown=$((shown + 1))
  rm -rf "${work:?}/home" "${work:?}/state" "${work:?}/runtime"
  mkdir -p "$work/home" "$work/state" "$work/runtime"
  ended=0
  env -i PATH="$PATH" HOME="$work/home" XDG_STATE_HOME="$work/state" \
    XDG_RUNTIME_DIR="$work/runtime" \
    timeout -k 5 30 "$mycelium" stops keep --realm work -- room "$copy" \
    </dev/null >"$work/out" 2>"$work/err" || ended=$?
  if [ "$ended" != 1 ] || [ -s "$work/out" ] \
    || ! grep -q "node couldn't be asked" "$work/err"; then
    echo "$copies: line $shown: the mycelium core locks ended $ended on a copy pineapple" \
      "hands a node, where a copy it takes ends 1 with its node unasked; it said:"
    cat "$work/out" "$work/err"
    failed=$((failed + 1))
  fi
done <"$copies"

if [ "$shown" = 0 ]; then
  echo "$copies: holds no copy, so the mycelium core locks was shown none"
  exit 1
fi
[ "$failed" = 0 ]
