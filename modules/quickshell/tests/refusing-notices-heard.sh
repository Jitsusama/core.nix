#!/usr/bin/env bash
# Reads what the shell said running tests/now-moment.qml, given as $1, where the notices'
# stand-in refuses three searches, answers one, and refuses one more before a hello: each
# refusing is said once, by the daemon's code and how many letters its words held, and each
# ending once, by what ended it and how long the refusing stood. The cases set each refusing
# to have begun 42 s back, so a line measured from anything but that beginning is counted
# as none. Two searches left unanswered are asked again past their bound, one once and one
# twice, each said as made. Every count that's off is said before the log, where one run
# named only the first, and a log that can't be read fails as that, not as an empty count.
set -euo pipefail
said=$1
off=0

# $1 names what's counted, $2 is how often it's wanted, $3 says how $4 is matched. grep's
# own 1 says none matched, its count said all the same; anything past it says the log
# wasn't read.
heard() {
  local times unread=0
  times=$(grep -a -c "$3" -- "$4" "$said") || unread=$?
  if [ "$unread" -gt 1 ]; then
    echo "what the launcher said can't be read, counting $1: $said"
    exit 1
  fi
  if [ "$times" != "$2" ]; then
    echo "$1 is said $times times, wanted $2: $4"
    off=1
  fi
}

refused="launcher: the notices daemon can't search, asked again a minute on: "
refused="$refused{\"code\":\"unknown-ask\",\"message\":\"14 letters\"}"
heard "a notices daemon that can't search" 2 -F "$refused"
heard "a refusing notices daemon's answer" 1 -E \
  "launcher: the notices daemon answered a search, 4[23] s after it first refused"
heard "a refusing notices daemon's hello" 1 -E \
  "launcher: the notices daemon said hello, 4[23] s after it first refused"
heard "a refusing notices daemon's end, each counted above" 2 -E \
  "launcher: the notices daemon .* first refused"
heard "a notices' ask made again" 3 -E \
  "launcher: the notices' search went unanswered, asked [0-9]+ ms ago, and is asked again"

if [ "$off" != 0 ]; then
  echo "what the launcher said:"
  grep -a 'launcher:' "$said" || true
  exit 1
fi
