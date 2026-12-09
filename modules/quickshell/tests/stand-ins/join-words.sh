#!/bin/sh
# Stands in for the words that join a session another machine holds, as
# join-ends.sh runs them (modules/quickshell/tests/join-ends-doors.sh).
#
# usage: join-words.sh ends CODE [WORD FILE]
#        join-words.sh hangs FILE
#
# `ends` ends CODE at once, as ssh does 255 when its connection drops,
# writing WORD into FILE first where given, so a word is seen to reach
# the join as it was given. `hangs` writes its process id into FILE and
# runs on until it's hung up, as a join does until its window closes,
# then ends 255, as ssh cut would.
case $1 in
  ends)
    [ -z "${4:-}" ] || printf '%s\n' "$3" > "$4"
    exit "$2"
    ;;
  hangs)
    trap 'exit 255' HUP
    echo "$$" > "$2"
    while :; do sleep 0.1; done
    ;;
  *) exit 64 ;;
esac
