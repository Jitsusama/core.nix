#!/usr/bin/env bash
# Runs the mycelium named first on each receptor's saying in the file
# named second, for real, where no node listens, and fails on one it
# doesn't keep. Mycelium writes a receptor's file itself, asking no node,
# so a saying it takes ends 0 with the file holding the state said and
# the counts the table gives every line: an hour of 1, a day of 2 and
# none addressed. An item said as `owner/name#N@login` must be kept with
# that login as who wrote it, in the receptor's file of items, so a
# mycelium that takes the word and drops or misreads its author fails
# too. A value mycelium checks after reading its words, as a
# calendar event's id, which its help can't show, is refused here as a
# run is. A source is any name to it, so receptor-say's spelling of each
# is held to sources.nix where the check is evaluated. Each line's
# fields are parted by tabs: the source, the state, then the words.
#
#   takes-each-receptor-s-say.sh MYCELIUM TABLE
set -euo pipefail

mycelium=$1
table=$2
work=$(mktemp -d)
asked=0
failed=

while IFS=$'\t' read -r source state words; do
  IFS=$'\t' read -r -a words <<<"$words"
  asked=$((asked + 1))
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
    failed=1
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
    failed=1
  fi
  items=$work/state/mycelium/receptors/$source.items.json
  for word in "${words[@]}"; do
    case $word in
      *'#'*@*)
        if [ "$ended" = 0 ] && ! grep -q "\"by\":\"${word##*@}\"" "$items" 2>/dev/null; then
          echo "the mycelium core locks took $word and didn't keep who wrote it:"
          cat "$items" 2>/dev/null || echo "it kept no $items"
          echo
          failed=1
        fi
        ;;
      *) ;;
    esac
  done
done <"$table"

if [ "$asked" -eq 0 ]; then
  echo "no receptor's saying was given, so nothing was asked."
  exit 1
fi
if [ -n "$failed" ]; then
  echo "Move core's mycelium lock to one that takes each, or change what the receptor says"
  echo "in modules/receptor-say and its rows in modules/mycelium/checks.nix in the same change."
  exit 1
fi
