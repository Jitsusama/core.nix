#!/usr/bin/env bash
# Shows the mycelium named second each copy pineapple hands a node,
# those in the file named third, by the script named first, and holds
# that script before it is believed. First on stand-ins for the
# client, which end each way the script reads: one that ends as a copy
# taken does must pass, each copy handed by the carrier's words and a
# last line with no newline among them, and one that ends any other
# way must fail saying which way. Then on the locked client itself,
# with files made here of a copy it takes and then one it refuses
# before it asks its node: a field no room keeps, a field of another
# shape, a field under `resumed` no room keeps and a record past the
# most bytes a room keeps. Each must fail naming the second line
# alone, as refused. A file of no line must fail. Only then are the
# copies shown. This script's work goes in a temporary folder, removed
# as it ends.
#
#   holds-what-takes-each-kept-copy.sh TAKES MYCELIUM COPIES
set -euo pipefail

takes=$1
mycelium=$2
copies=$3
work=$(mktemp -d)
readonly work
trap 'rm -rf "${work}"' EXIT
readonly me=holds-what-takes-each-kept-copy
# The least the locked client takes as a stop's record.
readonly taken='{"id":"n","resumed":null,"sent":1}'
readonly unasked="mycelium: this machine's node couldn't be asked: no node is here"

# Stands a stand-in for mycelium at $work/NAME, which notes the words
# it is asked with and ends STATUS having printed OUT and said ERR.
stand_in() {
  local at="$work/$1" shell
  shell=$(command -v bash)
  printf '%s' "$2" >"$at.status"
  printf '%s' "$3" >"$at.out"
  printf '%s' "$4" >"$at.err"
  : >"$at.asked"
  {
    echo "#!${shell}"
    cat <<'STANDS'
printf '%s\n' "$*" >>"$0.asked"
cat "$0.out"
cat "$0.err" >&2
exit "$(cat "$0.status")"
STANDS
  } >"$at"
  chmod +x "$at"
}

# Fails unless the script fails on the file FILE shown to CLIENT and
# says SAID of it. WHAT names the trial, and NEXT what its passing
# means.
fails() {
  local what=$1 client=$2 file=$3 said=$4 next=$5
  if bash "$takes" "$client" "$file" >"$work/said" 2>&1; then
    echo "$me: $what was passed as a copy taken. $next The script said:"
    sed 's/^/    /' "$work/said"
    exit 1
  fi
  if ! grep -qF -- "$said" "$work/said"; then
    echo "$me: $what failed without the script saying \"$said\". It said:"
    sed 's/^/    /' "$work/said"
    exit 1
  fi
}

# As `fails`, of a file whose first line the locked client takes and
# whose second, COPY, it refuses: the second alone must be named.
refuses() {
  local what=$1 copy=$2
  printf '%s\n%s\n' "$taken" "$copy" >"$work/planted"
  fails "$what" "$mycelium" "$work/planted" "a record it refuses" \
    "The locked mycelium takes what this check holds it to refuse, so a copy
  that gained the like would pass here: plant something it still refuses, or
  this check holds nothing."
  if ! grep -q "^takes-each-kept-copy: line 2 of " "$work/said" \
    || grep -q "^takes-each-kept-copy: line 1 of " "$work/said"; then
    echo "$me: of a copy taken and then $what, the second line alone should be"
    echo "  named. Where the first is named too, the locked mycelium ends another"
    echo "  way on a copy it takes than the script reads. It said:"
    sed 's/^/    /' "$work/said"
    exit 1
  fi
}

# The script on stand-ins, each way a client ends.
printf '%s\n' "$taken" >"$work/one"
printf '%s\n%s' "$taken" "$taken" >"$work/two"
stand_in takes 1 "" "$unasked"
if ! bash "$takes" "$work/takes" "$work/two" >"$work/said" 2>&1; then
  echo "$me: a client that ends as a copy taken does was failed:"
  sed 's/^/    /' "$work/said"
  exit 1
fi
printf 'stops keep --realm work -- room %s\n' "$taken" "$taken" >"$work/words"
if ! cmp -s "$work/words" "$work/takes.asked"; then
  echo "$me: of two copies, the last ending in no newline, the client should be"
  echo "  asked twice by the carrier's words, and was asked:"
  sed 's/^/    /' "$work/takes.asked"
  exit 1
fi
stand_in other 1 "" "mycelium: something else went wrong"
fails "a client that ends 1 saying something else" "$work/other" "$work/one" \
  "it ended 1 without saying" "The script reads any ending 1 as a copy taken."
fails "such a client shown two copies" "$work/other" "$work/two" \
  "takes-each-kept-copy: line 2 of " "The script reads no copy past the first."
stand_in printed 1 "kept" "$unasked"
fails "a client that ends 1 having printed" "$work/printed" "$work/one" \
  "it ended 1 having printed" "The script doesn't read what a client prints."
stand_in kept 0 "kept" ""
fails "a client whose node kept the copy" "$work/kept" "$work/one" \
  "it ended 0, where" "The script takes a node that answers as none."
stand_in refused 64 "unasked" "mycelium: unasked: unknown field"
fails "a client that refuses the copy" "$work/refused" "$work/one" \
  "a record it refuses" "The script doesn't read how a client ends."
stand_in slow 124 "" ""
fails "a client that isn't done in time" "$work/slow" "$work/one" \
  "it wasn't done in" "The script doesn't read how a client ends."

# The script on the locked client, with copies it refuses.
refuses "one holding a field no room keeps" \
  '{"heard_at":1,"id":"n","resumed":null,"sent":1}'
refuses "one whose sending is no number" '{"id":"n","resumed":null,"sent":"1"}'
refuses "one whose reach is no list" \
  '{"id":"n","reaches":"everything","resumed":null,"sent":1}'
refuses "one resumed with a field no room keeps" \
  '{"id":"n","resumed":{"at":1,"by":"x","why":"y"},"sent":1}'
long=$(head -c 32768 /dev/zero | tr '\0' w)
refuses "one past the most bytes a room keeps" \
  "{\"id\":\"n\",\"resumed\":null,\"sent\":1,\"words\":\"$long\"}"
: >"$work/none"
fails "a file of no copies" "$mycelium" "$work/none" "holds no copy" \
  "Nothing was shown."

bash "$takes" "$mycelium" "$copies"
