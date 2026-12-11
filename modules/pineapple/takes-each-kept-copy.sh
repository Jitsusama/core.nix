#!/usr/bin/env bash
# Hands the mycelium named first each copy in the file named second, a
# copy a line, by the words pineapple's carrier asks a room in a realm
# with (src/pause/carry/node.rs, held to these by
# src/pause/carry/node/tests/copies.rs), where no node listens and
# nothing of the caller's environment but its PATH reaches the client,
# and fails on one it doesn't take. The client finds its node at the
# realm's socket in the runtime folder a variable names
# (`place::reach`: AGENTS_RUNTIME_DIR ahead of XDG_RUNTIME_DIR), so the
# fresh folder and the emptied environment here are what leave it
# none, wherever this runs. The client reads a copy before it
# looks for its node (`stops` in mycelium's src/main.rs, read at
# 11769b2e: a record it refuses ends 64 having printed `unasked`, and
# only past that is its node's socket opened), so one it takes ends as
# an ask no node answered does: 1, nothing printed, its errors saying
# the node couldn't be asked. Only that ending is a copy taken. Any
# other is said under the file's line, with which of the three it
# missed, what that most likely means and what the client said. A
# file that holds no line fails, nothing having been shown. This
# script's work goes in a temporary folder, removed as it ends. A last
# line that ends in no newline is handed as any other. Each copy's run
# is given 30 seconds.
#
#   takes-each-kept-copy.sh MYCELIUM COPIES
set -euo pipefail

mycelium=$1
copies=$2
work=$(mktemp -d)
readonly work
trap 'rm -rf "${work}"' EXIT
# What the client says of a node it couldn't ask, as the locked one does.
readonly unasked="node couldn't be asked"
readonly limit=30
shown=0
failed=0

while IFS= read -r copy || [ -n "$copy" ]; do
  shown=$((shown + 1))
  rm -rf "${work:?}/home" "${work:?}/state" "${work:?}/runtime"
  mkdir -p "$work/home" "$work/state" "$work/runtime"
  ended=0
  env -i PATH="$PATH" HOME="$work/home" XDG_STATE_HOME="$work/state" \
    XDG_RUNTIME_DIR="$work/runtime" \
    timeout -k 5 "$limit" "$mycelium" stops keep --realm work -- room "$copy" \
    </dev/null >"$work/out" 2>"$work/err" || ended=$?
  why=
  if [ "$ended" = 124 ] || [ "$ended" = 137 ]; then
    why="it wasn't done in the $limit seconds this script gives it (ended $ended)"
  elif [ "$ended" = 64 ]; then
    why="it ended 64, as it does on a record it refuses before it asks its node: the
  copy holds a field, or a field of a shape, the locked mycelium keeps no record
  with, so each room would refuse it. Change what a copy carries (COPIED and its
  makers in src/pause/carry/node.rs) and this line with it, or leave the lock
  where the copy is taken"
  elif [ "$ended" != 1 ]; then
    why="it ended $ended, where a copy taken ends 1 with its node unasked"
  elif [ -s "$work/out" ]; then
    why="it ended 1 having printed something, where an ask no node answers prints
  nothing, so a node may have been found and asked"
  elif ! grep -qF -- "$unasked" "$work/err"; then
    why="it ended 1 without saying \"$unasked\", so a copy taken can't be told
  from a failure of another kind: where mycelium's words for a node it couldn't
  ask moved, the phrase in this script moves with them"
  fi
  if [ -n "$why" ]; then
    echo "takes-each-kept-copy: line $shown of $copies: the mycelium core locks didn't"
    echo "  take a copy pineapple hands a node: $why. It printed:"
    sed 's/^/    /' "$work/out"
    echo "  and said:"
    sed 's/^/    /' "$work/err"
    failed=$((failed + 1))
  fi
done <"$copies"

if [ "$shown" = 0 ]; then
  echo "takes-each-kept-copy: $copies holds no copy, so the mycelium core locks was"
  echo "  shown none"
  exit 1
fi
[ "$failed" = 0 ]
