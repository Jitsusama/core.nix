#!/usr/bin/env bash
# Reads what the shell said running tests/documents.qml, given as $1, since no case in Qt's
# engine reads console lines: a connection going with asks in flight says so, a line that
# isn't JSON is said once a connection, a search lost again once asked again says it waits
# for the next key each time, and an ask made again past its bound says so each time, by how
# long ago it was made, never a time before now, the search's and the one for words typed
# inside a row each in its own words, and the answer to such words typed inside a row says
# they were asked again.
set -euo pipefail
said=$1

# $1 names what's counted, $2 is how often it's wanted, "some" for once or more, and $3 is
# what's matched.
heard() {
  local times
  times=$(grep -a -c -E -- "$3" "$said" || true)
  if [ "$2" = some ] && [ "$times" != 0 ]; then
    return
  fi
  if [ "$times" != "$2" ]; then
    echo "$1 is said $times times, wanted $2: $3"
    echo "what the launcher said:"
    grep -a 'launcher:' "$said" || true
    exit 1
  fi
}

heard "a connection gone with a search in flight" some \
  "the connection went with [0-9]+ asks? unanswered: find-"
heard "a line that isn't JSON, once a connection" 2 "a line that isn't JSON let go"
heard "a search lost twice" 3 \
  "search went unanswered again once asked again, left for the next key"
heard "an ask made again past its bound" 5 \
  "search went unanswered, asked [0-9]+ ms ago, and is asked again"
heard "an ask for words typed inside a row made again past its bound" 2 \
  " typed in .* went unanswered, asked [0-9]+ ms ago, and is asked again"
heard "an answer to words typed inside a row that were asked again past their bound" 1 \
  " typed in .* ms after its key, asked again past its bound"
