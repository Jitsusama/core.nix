#!/usr/bin/env bash
# Asks the open-work named first for the help of each command in the file
# named second, and fails on one it refuses, hangs on or reads as other
# than that command. Each line of the file is one route of omni's table,
# its fields parted by tabs: the command the route means, then its words
# after the program's name, as omni hands them over; no word is empty or
# holds a tab, which the file's maker refuses (modules/omni/checks.nix).
#
# The help is asked for as help/1, the terminal kit's own record of a
# command, which names the command it read and says whether it is a
# group, which runs nothing. That is read with jq, so nothing is guessed
# from how a usage line is written, wrapped or coloured. Every route is
# asked, so one log names them all, and a file with no line fails too,
# since nothing was then held. A program that can't be started ends the
# asking there, as no route is at fault. The third word is how many
# seconds an answer is waited for, thirty unless it is given.
#
#   runs-what-open-work-takes.sh OPEN-WORK TABLE [SECONDS]
set -euo pipefail

open_work=$1
routes=$2
waits=${3:-30}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
export HOME=$work
asked=0
failed=

# A last line with no line break is read as any other, and a line with
# no word is passed over.
while IFS=$'\t' read -r -a fields || [ "${#fields[@]}" -gt 0 ]; do
  [ "${#fields[@]}" -gt 0 ] || continue
  command=${fields[0]}
  asked=$((asked + 1))
  ended=0
  timeout -k 5 "$waits" "$open_work" "${fields[@]:1}" --help --format json \
    </dev/null >"$work/help" 2>"$work/refusal" || ended=$?
  case $ended in
    0) ;;
    # timeout ends 124 on its TERM, and 137 once it kills one that
    # ignored that.
    124 | 137)
      echo "omni's table runs '$command', on whose help the open-work built here hung"
      failed=1
      continue
      ;;
    # What timeout ends with where it can't run the program at all.
    125 | 126 | 127)
      echo "Nothing was asked: $open_work couldn't be started:"
      cat "$work/refusal"
      exit 1
      ;;
    *)
      echo "omni's table runs '$command', which the open-work built here refuses:"
      cat "$work/refusal"
      failed=1
      continue
      ;;
  esac
  # Whether it is a group, then the command it read, parted by a tab.
  read=$(jq -r 'select(.schema == "help/1") | "\(.group)\t\(.name)"' "$work/help" 2>/dev/null) ||
    read=
  case $read in
    $'false\t'"$command") ;;
    $'true\t'"$command")
      echo "omni's table runs '$command', a group of open-work's, which runs nothing"
      failed=1
      ;;
    "")
      echo "omni's table runs '$command', whose help the open-work built here doesn't say as help/1"
      failed=1
      ;;
    *)
      echo "omni's table runs '$command', which the open-work built here reads as: ${read#*$'\t'}"
      failed=1
      ;;
  esac
done <"$routes"

if [ "$asked" -eq 0 ]; then
  echo "omni's table runs no open-work command, so nothing was asked."
  failed=1
fi
if [ -n "$failed" ]; then
  echo "Change the route in modules/omni/routes.json, or the command in"
  echo "modules/open-quests/open-work."
  exit 1
fi
