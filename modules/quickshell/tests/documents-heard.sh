#!/usr/bin/env bash
# Reads what the shell said running tests/documents.qml, given as $1, since no case in Qt's
# engine reads console lines: a connection going with asks in flight says so, a line that
# isn't JSON is said once a connection, a search lost again once asked again says it waits
# for the next key each time, and an ask made again past its bound says so each time, by how
# long ago it was made, the search's and the one for words typed inside a row each in its
# own words, and the answer to such words typed inside a row says they were asked again; a
# search's ask left once it too went unanswered says so once, however often its words are
# searched meanwhile, and so does the ask made a minute on, each by an age of ten seconds
# and some, the bound its case aged it by: any number passed a line measured from another
# ask's making, or by another clock. A daemon that refuses is said four times, each line
# counted by the length of its refusal's words: as the first refusing begins and again
# once the case has cleared what a hello clears, both in the same words; where it refuses
# still after a hello; and as the second refusing begins. Each hello is said as having it
# asked again, and each refusing's end once, by the answer that ended it, a hello before
# it or none, and how long it stood: each is set to have begun 42 s back, the first aged
# again beside the hellos and the answer that say its lines, the launcher's own stamp
# both times, so a line measured from anything but that beginning, a hello among
# them, is counted as none, and a hello said twice running is said once. Four of the
# hellos and three of the ends are the case's that has a hello ask the words a refusing
# daemon was left unasked of, and one refusing and its end are the case's whose daemon is
# asked once its minute is out, with no hello. Every count that's off is said before the
# log, and a log that can't be read fails, where it once passed any line wanted only
# "some" times.
set -euo pipefail
said=$1
off=0

# $1 names what's counted, $2 is how often it's wanted, "some" for once or more, and $3 is
# what's matched. grep's own 1 says none matched, its count said all the same; anything
# past it says the log wasn't read.
heard() {
  local times unread=0
  times=$(grep -a -c -E -- "$3" "$said") || unread=$?
  if [ "$unread" -gt 1 ]; then
    echo "what the launcher said can't be read, counting $1: $said"
    exit 1
  fi
  if [ "$2" = some ] && [ "$times" -gt 0 ]; then
    return
  fi
  if [ "$times" != "$2" ]; then
    echo "$1 is said $times times, wanted $2: $3"
    off=1
  fi
}

heard "a connection gone with a search in flight" some \
  "the connection went with [0-9]+ asks? unanswered: find-"
heard "a line that isn't JSON, once a connection" 2 "a line that isn't JSON let go"
heard "a search lost twice" 3 \
  "search went unanswered again once asked again, left for the next key"
heard "an ask made again past its bound" 7 \
  "search went unanswered, asked [0-9]+ ms ago, and is asked again"
heard "an ask made again and left, and the one made a minute on, once each" 2 \
  "search went unanswered a second time, asked 1[0-9]{4} ms ago, and is left a minute from then"
heard "an ask left, each counted above" 2 "search went unanswered a second time"
heard "an ask for words typed inside a row made again past its bound" 2 \
  " typed in .* went unanswered, asked [0-9]+ ms ago, and is asked again"
heard "an answer to words typed inside a row that were asked again past their bound" 1 \
  " typed in .* ms after its key, asked again past its bound"
cant="launcher: calendar's daemon can't search, asked again a minute on: "
cant="$cant\{\"code\":\"unknown-ask\",\"message\":\""
heard "a daemon that can't search, as its first refusing begins and once the case clears it" 2 \
  "${cant}2 letters\"\}"
heard "a daemon refusing still after a hello" 1 "${cant}8 letters\"\}"
heard "a daemon that can't search, as its second refusing begins" 1 "${cant}7 letters\"\}"
heard "a daemon that can't search, each counted above" 4 \
  "launcher: calendar's daemon can't search, asked again a minute on: "
heard "a refusing daemon's hello, by how long the refusing has stood" 7 \
  "launcher: calendar's daemon said hello and is asked again, 4[23] s after it first refused"
heard "a refusing daemon's answer, by how long the refusing stood" 6 \
  "launcher: calendar's daemon answered a search, 4[23] s after it first refused"
heard "a refusing's hello or end, each counted above" 13 \
  "launcher: calendar's daemon .* first refused"

if [ "$off" != 0 ]; then
  echo "what the launcher said:"
  grep -a 'launcher:' "$said" || true
  exit 1
fi
