#!/usr/bin/env bash
# Asks the open-work named first for the help of each command in the file
# named second, and fails on one it refuses, hangs on or reads as another
# command. Each line of the file is one route of omni's table, its fields
# parted by tabs: the command the route means, then its words after the
# program's name, as omni hands them over. open-work's usage line names
# the command it read. Every route is asked, so one log names them all,
# and a file with no line fails too, since nothing was then held.
#
#   runs-what-open-work-takes.sh OPEN-WORK TABLE
set -euo pipefail

open_work=$1
routes=$2
work=$(mktemp -d)
export HOME=$work
asked=0
failed=

while IFS=$'\t' read -r -a fields; do
  command=${fields[0]}
  asked=$((asked + 1))
  if ! timeout -k 5 30 "$open_work" "${fields[@]:1}" --help \
    </dev/null >"$work/help" 2>"$work/refusal"; then
    echo "omni's table runs '$command', which the open-work built here refuses or hangs on:"
    cat "$work/refusal"
    failed=1
    continue
  fi
  usage=$(sed -n '/^ *Usage: */{s///p;q}' "$work/help")
  case $usage in
    "$command" | "$command "[[\<-]*) ;;
    *)
      echo "omni's table runs '$command', which the open-work built here reads as: $usage"
      failed=1
      ;;
  esac
done <"$routes"

if [ "$asked" -eq 0 ]; then
  echo "omni's table runs no open-work command, so nothing was asked."
  failed=1
fi
if [ -n "$failed" ]; then
  echo "Change the route in modules/omni/routes.json, or the command in modules/open-quests/open-work."
  exit 1
fi
