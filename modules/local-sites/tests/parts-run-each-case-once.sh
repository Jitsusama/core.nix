# shellcheck shell=bash
# Holds a live test built as parts (live_parts.py) to its cases: given the
# check's name as $1, the file of ids the whole test holds as $2 and the
# file each part left of those it ran after them, it passes only where
# the ids the parts ran are, one for one, those held, and says how many.
# A case a part dropped or two parts ran fails it by name.
set -euo pipefail

name=$1
whole=$2
shift 2

sort "$whole" >held
sort "$@" >ran
if ! cmp -s held ran; then
  echo "$name: its $# parts don't run each case once; < is held, > was run:"
  diff held ran | grep '^[<>]' | head -n 40
  exit 1
fi
cases=$(wc -l <held)
echo "$name: $cases cases, each run once, in $# parts"
