#!/usr/bin/env bash
# Reads what the shell said running tests/now-moment.qml, given as $1, where the notices'
# stand-in refuses three searches, answers one, and refuses one more before a hello: each
# refusing is said once, by the daemon's code and how many letters its words held, and each
# ending once, by what ended it and how long the refusing stood. Two searches left
# unanswered are asked again past their bound, one once and one twice, each said as made.
set -euo pipefail
said=$1

# $1 names what's counted, $2 is how often it's wanted, $3 says how $4 is matched.
heard() {
  local times
  times=$(grep -a -c "$3" -- "$4" "$said" || true)
  if [ "$times" != "$2" ]; then
    echo "$1 is said $times times, wanted $2: $4"
    echo "what the launcher said:"
    grep -a 'launcher:' "$said" || true
    exit 1
  fi
}

refused="launcher: the notices daemon can't search, asked again a minute on: "
refused="$refused{\"code\":\"unknown-ask\",\"message\":\"14 letters\"}"
heard "a notices daemon that can't search" 2 -F "$refused"
heard "a refusing notices daemon's answer" 1 -E \
  "launcher: the notices daemon answered a search, [0-9]+ s after it first refused"
heard "a refusing notices daemon's hello" 1 -E \
  "launcher: the notices daemon said hello, [0-9]+ s after it first refused"
heard "a notices' ask made again" 3 -E \
  "launcher: the notices' search went unanswered, asked [0-9]+ ms ago, and is asked again"
