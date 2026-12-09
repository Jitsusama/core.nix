#!/usr/bin/env bash
# Asks the open-work named first for the help of each command in the file
# named second, and fails on one it refuses, hangs on or reads as other
# than that command, and where it couldn't be started at all. Each line
# of the file is one route of omni's table, its fields parted by tabs:
# the command the route means, then its words after the program's name,
# as omni hands them over; no word is empty or holds a tab, which the
# file's maker refuses (modules/omni/checks.nix).
#
# open-work's usage line names the command it read, in the terminal
# kit's notation, which is why mycelium's script, reading clap's, isn't
# asked to do this: after the command come `[OPTIONS]`, an argument in
# capitals or `[COMMAND]`, and a bare `COMMAND` ends the line of a group,
# which runs nothing. open-work is run with no environment but a HOME of
# its own, so a colour the caller asks for never reaches the line read.
# Every route is asked, so one log names them all, and a file with no
# line fails too, since nothing was then held.
#
#   runs-what-open-work-takes.sh OPEN-WORK TABLE
set -euo pipefail

open_work=$1
routes=$2
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
asked=0
failed=

# A last line with no line break is read as any other.
while IFS=$'\t' read -r -a fields || [ "${#fields[@]}" -gt 0 ]; do
  [ "${#fields[@]}" -gt 0 ] || continue
  command=${fields[0]}
  asked=$((asked + 1))
  ended=0
  timeout -k 5 30 env -i HOME="$work" "$open_work" "${fields[@]:1}" --help \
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
    # What timeout and env end with where the program can't be run.
    125 | 126 | 127)
      echo "omni's table runs '$command', which went unasked: $open_work couldn't be started:"
      cat "$work/refusal"
      failed=1
      continue
      ;;
    *)
      echo "omni's table runs '$command', which the open-work built here refuses:"
      cat "$work/refusal"
      failed=1
      continue
      ;;
  esac
  usage=$(sed -n '/^ *Usage: */{s///p;q}' "$work/help")
  case $usage in
    "$command COMMAND" | "$command "*" COMMAND")
      echo "omni's table runs '$command', a group of open-work's that runs nothing: $usage"
      failed=1
      ;;
    "$command" | "$command "[[[:upper:]]*) ;;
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
  echo "Change the route in modules/omni/routes.json, or the command in"
  echo "modules/open-quests/open-work."
  exit 1
fi
