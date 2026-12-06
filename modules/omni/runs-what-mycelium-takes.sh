#!/usr/bin/env bash
# Asks the mycelium named first for the help of each command in the file
# named second, and fails on one it refuses, hangs on or reads as another
# command. Each line of the file is one route of omni's table, its fields
# parted by tabs: the command the route means, then its words as omni
# hands them over. Mycelium's usage line names the command it read, so a
# word it took as a name, as `cells` takes any, is caught as well as a
# command or a flag it lacks. A table other than omni's, as each caller's
# of mycelium's (modules/mycelium/checks.nix), gives three words more:
# whose words they are, what of theirs to change, and where.
#
#   runs-what-mycelium-takes.sh MYCELIUM TABLE [WHOSE WHAT WHERE]
set -euo pipefail

mycelium=$1
routes=$2
whose=${3:-"omni's table"}
what=${4:-"the route"}
where=${5:-modules/omni/routes.json}
work=$(mktemp -d)
export HOME=$work
asked=0
failed=

while IFS=$'\t' read -r -a fields; do
  command=${fields[0]}
  asked=$((asked + 1))
  ended=0
  timeout -k 5 30 "$mycelium" "${fields[@]:1}" --help \
    </dev/null >"$work/help" 2>"$work/refusal" || ended=$?
  case $ended in
    0) ;;
    # timeout ends 124 on its TERM, and 137 once it kills one that
    # ignored that.
    124 | 137)
      echo "${whose} runs '$command', on whose help the mycelium core locks hung"
      failed=1
      continue
      ;;
    *)
      echo "${whose} runs '$command', which the mycelium core locks refuses:"
      cat "$work/refusal"
      failed=1
      continue
      ;;
  esac
  usage=$(sed -n '/^ *Usage: */{s///p;q}' "$work/help")
  case $usage in
    "$command" | "$command "[[\<-]*) ;;
    *)
      echo "${whose} runs '$command', which the mycelium core locks reads as: $usage"
      failed=1
      ;;
  esac
done <"$routes"

if [ "$asked" -eq 0 ]; then
  echo "${whose} runs no mycelium command, so nothing was asked."
  exit 1
fi
if [ -n "$failed" ]; then
  echo "Move core's mycelium lock to one that takes each, or change ${what} in"
  echo "${where} in the change that moves the lock."
  exit 1
fi
