#!/usr/bin/env bash
# Asks the mycelium named first for the help of each command in the file
# named second, and fails on one it refuses or reads as another command.
# Each line of the file is one route of omni's table, its fields parted
# by tabs: the command the route means, then its words as omni hands
# them over. Mycelium's usage line names the command it read, so a word
# it took as a name, as `cells` takes any, is caught as well as a
# command or a flag it lacks.
set -euo pipefail

mycelium=$1
routes=$2
work=$(mktemp -d)
export HOME=$work
asked=0
failed=

while IFS=$'\t' read -r -a fields; do
  command=${fields[0]}
  asked=$((asked + 1))
  if ! timeout 30 "$mycelium" "${fields[@]:1}" --help \
    </dev/null >"$work/help" 2>"$work/refusal"; then
    echo "omni's table runs '$command', which the mycelium core locks refuses:"
    cat "$work/refusal"
    failed=1
    continue
  fi
  usage=$(sed -n '/^ *Usage: */{s///p;q}' "$work/help")
  case $usage in
    "$command" | "$command "[[\<-]*) ;;
    *)
      echo "omni's table runs '$command', which the mycelium core locks reads as: $usage"
      failed=1
      ;;
  esac
done <"$routes"

if [ "$asked" -eq 0 ]; then
  echo "omni's table runs no mycelium command, so nothing was asked."
  exit 1
fi
if [ -n "$failed" ]; then
  echo "Move core's mycelium lock to one that takes each, or change the route in"
  echo "modules/omni/routes.json in the change that moves the lock."
  exit 1
fi
