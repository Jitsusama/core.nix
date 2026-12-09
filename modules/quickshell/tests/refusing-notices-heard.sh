#!/usr/bin/env bash
# Reads what the shell said running tests/now-moment.qml, given as $1, where the notices'
# stand-in refuses three searches, answers one, and refuses one more before a hello and an
# answer, then a hello, a refusal and an answer: each refusing is said once, by the
# daemon's code and how many letters its words held, and once more where it refuses after
# a hello, each ending once, by the answer that ended it and how long the refusing stood,
# and each hello once, as having the daemon asked again, one said twice running said once.
# Each refusing is set to have begun 42 s back, the notices' own stamp aged in the block of
# the answer or hello that says its line, where a builder's stall between the two can't be
# read as a miscount, so a line measured from anything but that beginning, a hello among
# them, is counted as none. Three searches left unanswered are asked again past their
# bound, two once and one twice, each said as made, and the two of them searched once the
# ask made again went unanswered too are each said as left, once, however often they're
# searched meanwhile, as is the ask made a minute on for one of them: each by an age of
# ten seconds and some, the bound its case aged it by, where any number passed a line
# measured from another ask's making, or by another clock. Every count that's off is said before
# the log, where one run named only the first, and a log that can't be read fails as that,
# not as an empty count.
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
still="launcher: the notices daemon can't search, asked again a minute on: "
still="$still{\"code\":\"unknown-ask\",\"message\":\"2 letters\"}"
heard "a notices daemon refusing still after a hello" 1 -F "$still"
heard "a refusing notices daemon's answer, two of them after a hello" 3 -E \
  "launcher: the notices daemon answered a search, 4[23] s after it first refused"
heard "a refusing notices daemon's hello" 2 -E \
  "launcher: the notices daemon said hello and is asked again, 4[23] s after it first refused"
heard "a refusing notices daemon's hello or end, each counted above" 5 -E \
  "launcher: the notices daemon .* first refused"
heard "a notices' ask made again" 4 -E \
  "launcher: the notices' search went unanswered, asked [0-9]+ ms ago, and is asked again"
left="launcher: the notices' search went unanswered a second time, asked 1[0-9]{4} ms ago, "
heard "a notices' ask made again and left, and one made a minute on, once each" 3 -E \
  "${left}and is left a minute from then"
heard "a notices' ask left, each counted above" 3 -F \
  "launcher: the notices' search went unanswered a second time"

if [ "$off" != 0 ]; then
  echo "what the launcher said:"
  grep -a 'launcher:' "$said" || true
  exit 1
fi
