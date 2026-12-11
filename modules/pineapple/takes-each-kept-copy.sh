#!/usr/bin/env bash
# Hands the mycelium named first each copy in the file named third, a
# copy a line, after the words in the file named second, which are
# those pineapple's carrier asks a room in a realm with
# (src/pause/carry/node.rs; src/pause/carry/node/tests/copies.rs holds
# that file to them), where no node listens and nothing of the
# caller's environment but its PATH reaches the client, and fails on
# one it doesn't take. The words for a machine in no realm, the same
# less `--realm` and its name, are shown to no client here. The client
# finds its node at the realm's socket in the runtime folder a
# variable names (`place::reach`: AGENTS_RUNTIME_DIR ahead of
# XDG_RUNTIME_DIR), or at a worker socket another variable tells it,
# so the fresh folder and the emptied environment here are what leave
# it none, wherever this runs; and the realm asked in is one no
# machine joins, so a node found all the same has no room to ask. The
# client reads a copy before it looks for its node (`stops` in
# mycelium's src/main.rs, read at 11769b2e and the same, letter for
# letter, at 94bf59d5: a record it refuses ends 64 having printed
# `unasked`, and only past that is its node's socket opened), so one
# it takes ends as an ask no node answered does: 1, nothing printed,
# its errors saying the node couldn't be asked. Only that ending is a
# copy taken. Any other is said under the file's line, with which of
# the three it missed, what that most likely means and what the
# client said. A client that couldn't be started ends the
# script at that line, no copy from it on having been shown; a file
# that holds no line fails, nothing having been shown. This script's
# work goes in a temporary folder, removed as it ends. What a copy's
# run prints and says is kept in files made new for it, so a run that
# could be given nowhere to print isn't read as the copy before it
# was: it fails at its line, a file it reads being absent. A last line
# that ends in no newline is handed as any other. Each copy's run is
# given the seconds named fourth, 30 where none are, and is killed 5
# seconds past them.
#
#   takes-each-kept-copy.sh MYCELIUM WORDS COPIES [SECONDS]
set -euo pipefail

mycelium=$1
asks=$2
copies=$3
work=$(mktemp -d)
readonly work
trap 'rm -rf "${work}"' EXIT
# What the client says of a node it couldn't ask, as the locked one does.
readonly unasked="node couldn't be asked"
readonly limit=${4:-30}
words=()
read -r -a words <"$asks" || :
if [ "${#words[@]}" = 0 ]; then
  echo "takes-each-kept-copy: $asks holds no words to ask a client with, so the"
  echo "  mycelium core locks was shown nothing"
  exit 1
fi
shown=0
failed=0

while IFS= read -r copy || [ -n "$copy" ]; do
  shown=$((shown + 1))
  rm -rf "${work:?}/home" "${work:?}/state" "${work:?}/runtime"
  rm -f "${work:?}/out" "${work:?}/err"
  mkdir -p "$work/home" "$work/state" "$work/runtime"
  ended=0
  env -i PATH="$PATH" HOME="$work/home" XDG_STATE_HOME="$work/state" \
    XDG_RUNTIME_DIR="$work/runtime" \
    timeout -k 5 "$limit" "$mycelium" "${words[@]}" "$copy" \
    </dev/null >"$work/out" 2>"$work/err" || ended=$?
  why=
  if [ "$ended" = 125 ] || [ "$ended" = 126 ] || [ "$ended" = 127 ]; then
    echo "takes-each-kept-copy: line $shown of $copies: $mycelium couldn't be"
    echo "  started, or ended $ended as a program that couldn't be does, so no copy"
    echo "  from that line on was shown. What starts it said:"
    sed 's/^/    /' "$work/err"
    exit 1
  elif [ "$ended" = 124 ]; then
    why="it wasn't done in the $limit seconds this script gives it (ended 124)"
  elif [ "$ended" = 137 ]; then
    why="it was killed (ended 137): by this script, not done 5 seconds past its
  $limit, or by whatever else kills a build's work, as for want of memory"
  elif [ "$ended" = 64 ] && grep -qx unasked "$work/out"; then
    why="it ended 64 having printed unasked, as it does on a record it refuses
  before it asks its node: the copy holds a field, or a field of a shape, the
  locked mycelium keeps no record with, or is longer than it keeps one, so each
  room would refuse it. What the client said below tells which. Change what a
  copy carries (COPIED, WORDS_MOST and the makers in src/pause/carry/node.rs)
  and this line with it, or leave the lock where the copy is taken"
  elif [ "$ended" = 64 ]; then
    why="it ended 64 without printing unasked, as it does where it read no act
  in the words it was asked: the locked mycelium is from before the act, or
  reads the carrier's words another way than this script and
  src/pause/carry/node.rs lay them out, so no copy was read at all"
  elif [ "$ended" = 0 ]; then
    why="it ended 0, where a copy taken ends 1 with its node unasked: a node answered
  where none should listen, and may hold this copy for a machine named room in a
  realm named nowhere, to be dropped there"
  elif [ "$ended" != 1 ] && [ -s "$work/out" ]; then
    why="it ended $ended having printed something, where a copy taken ends 1 with
  its node unasked: the client prints a word of how an ask ended once its node
  here was given it, and unasked alone before that, so a node was most likely
  found where none should listen, or the locked client has gained an ending it
  decides before it asks one"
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
