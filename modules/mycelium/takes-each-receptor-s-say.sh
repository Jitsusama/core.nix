#!/usr/bin/env bash
# Runs the mycelium named first on each receptor's saying in the file
# named second, for real, where no node listens, and fails on one it
# doesn't keep. Mycelium writes a receptor's file itself, asking no node,
# so a saying it takes ends 0 with the file holding the state said and
# the counts the table gives every line: an hour of 1, a day of 2 and
# none addressed. An item said as `owner/name#N@login`, or as
# `owner/name#N@name@host` where who put the change up goes by an
# address, must be kept with all that follows the number's `@` as its
# `by`, whole and no more, in the receptor's file of items, so a
# mycelium that takes the word and drops or misreads who that is fails
# too. That the author starts at the number's `@` is this script's
# reading of mycelium's PROTOCOL.md, not read from the locked source:
# its rows passing on the lock are what shows the lock parts a say
# there. The `by` is looked for in the file's text, on any item, so an
# author kept on another item of the same say would pass; no row says
# two items. tests/takes-each-receptor-s-say.sh holds this script to a
# stand-in mycelium: the author's read to one that keeps it whole, not
# at all, and wrong, and the rest to one that refuses a saying, keeps
# another state or other counts than the table's, or keeps no file. This
# script's work goes in a temporary folder, removed as it ends. A
# value mycelium checks after reading its words, as a calendar event's
# id, which its help can't show, is refused here as a run is. A source
# is any name to it, so receptor-say's spelling of each is held to
# sources.nix where the check is evaluated. Each line's fields are
# parted by tabs: the source, the state, then the words. A last line
# that ends in no newline is asked as any other.
#
#   takes-each-receptor-s-say.sh MYCELIUM TABLE
set -euo pipefail

mycelium=$1
table=$2
work=$(mktemp -d)
readonly work
trap 'rm -rf "${work}"' EXIT
asked=0
failed=
# Whether a line that failed says an item by an address, which no
# program in this tree says.
by_address=

while IFS=$'\t' read -r source state words || [ -n "$source" ]; do
  IFS=$'\t' read -r -a words <<<"$words"
  asked=$((asked + 1))
  line=
  rm -rf "${work:?}/home" "${work:?}/state" "${work:?}/runtime"
  mkdir -p "$work/home" "$work/state" "$work/runtime"
  ended=0
  HOME=$work/home XDG_STATE_HOME=$work/state XDG_RUNTIME_DIR=$work/runtime \
    timeout -k 10 60 "$mycelium" "${words[@]}" </dev/null >"$work/out" 2>"$work/err" \
    || ended=$?
  kept=$work/state/mycelium/receptors/$source.json
  if [ "$ended" != 0 ]; then
    echo "the mycelium core locks ended $ended on a receptor's saying:" "${words[@]}"
    cat "$work/err"
    line=1
  elif ! grep -q "\"state\":\"$state\"" "$kept" 2>/dev/null \
    || ! grep -q '"counts":{"hour":1,"today":2,"addressed":0}' "$kept"; then
    echo "the mycelium core locks took a receptor's saying and kept another:" "${words[@]}"
    if [ -e "$kept" ]; then
      cat "$kept"
      echo
    else
      echo "it kept no $kept"
    fi
    cat "$work/err"
    line=1
  fi
  items=$work/state/mycelium/receptors/$source.items.json
  address=
  for word in "${words[@]}"; do
    case $word in
      *'#'*@*)
        # All that follows the number's `@`: an address holds one more.
        author=${word#*#}
        author=${author#*@}
        case $author in
          *@*) address=1 ;;
          *) ;;
        esac
        if [ "$ended" = 0 ] && ! grep -qF "\"by\":\"$author\"" "$items" 2>/dev/null; then
          echo "the mycelium core locks took $word and didn't keep who wrote it:"
          cat "$items" 2>/dev/null || echo "it kept no $items"
          echo
          line=1
        fi
        ;;
      *) ;;
    esac
  done
  if [ -n "$line" ]; then
    failed=1
    by_address=$by_address$address
  fi
done <"$table"

if [ "$asked" -eq 0 ]; then
  echo "no receptor's saying was given, so nothing was asked."
  exit 1
fi
if [ -n "$failed" ]; then
  echo "Move core's mycelium lock to one that takes each, or change what the receptor says"
  echo "in modules/receptor-say and its rows in modules/mycelium/checks.nix in the same change."
  if [ -n "$by_address" ]; then
    echo "An item by an address is said by no program in this tree, so receptor-say holds"
    echo "none to change: look at the lock, at the item's row in modules/mycelium/checks.nix,"
    echo "and at how this script reads who wrote it."
  fi
  exit 1
fi
