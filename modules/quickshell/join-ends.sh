#!/bin/sh
# Runs the words that join a session another machine holds, in the window
# Sessions.qml opened for it, and tells the shell when they end by
# themselves and badly, so a window that shut under a session still
# running is offered again. Joel's laptop fell from wire to wifi, the
# windows he had on two rooms' sessions shut, the sessions ran on, and
# nothing said which they were (Joel, 2026-12-09: "i don't remember what
# they were and i need to intract with them").
#
# usage: join-ends.sh ADDRESS COMMAND...
#
# What tells a join cut from one he closed is how its words ended, never
# when or where the focus was: ssh ends 255 as its connection drops, a
# join killed under its window ends by its signal's code, and any join
# that fails ends other than 0. A window Joel closes hangs up
# everything in it, this script too, which ends there and says nothing,
# and a join he leaves cleanly ends 0, which says nothing either. The
# script never holds a hang-up off, or it would go on to say the join it
# ended as one cut. A hang-up is no proof he closed it, though: the
# sessions kitty dying hangs up every join in it, and those are said
# nowhere. The shell is told
# the session's address, how the words ended and this window's app id, as
# opens-in-sessions.sh gave it, so a window still on the session is told
# from this one; the shell decides whether it's offered, by which codes a
# way lost or a join ended from outside ends with (Sessions.qml's
# joinUncut), within 5 s, so a shell
# stalled leaves no script behind. A shell not there to hear is told
# once more two seconds on (JOIN_ENDS_PAUSE, which a test shortens),
# since it starts again at each switch and a way that drops then is the
# same loss; so is one that answers `unknown`, there but not yet told
# the node's sessions, which would weigh the cut as no session's. One
# that stalled is not told again, as opens-in-sessions.sh has it: the
# first telling may yet be heard, and a second would say one cut twice.
# Left unheard, unknown or stalled, the script says so in the window
# and, since the window closes with it, to the journal, naming the
# address only where it has an address's shape, the node's word being
# another machine's.
address=$1
shift
"$@"
code=$?
[ "$code" -ne 0 ] || exit 0
case $address in
  '' | *[!A-Za-z0-9]*) named="a session whose address has no address's shape" ;;
  *) named=$address ;;
esac
left="the shell didn't hear"
for pause in 0 "${JOIN_ENDS_PAUSE:-2}"; do
  sleep "$pause"
  answer=$(timeout 5 qs ipc call sessions joinEnded "$address" "$code" \
    "${MYCELIUM_APP_ID:-}" 2> /dev/null)
  told=$?
  case $told:$answer in
    124:*)
      left="the shell stalled as it was told, and may yet hear,"
      break
      ;;
    0:unknown) left="the shell knew no session there as it was told" ;;
    0:*)
      left=
      break
      ;;
    *) left="the shell didn't hear" ;;
  esac
done
if [ -n "$left" ]; then
  said="sessions: $left that the join of $named ended $code"
  echo "$said" >&2
  systemd-cat --identifier=join-ends --priority=warning echo "$said" 2> /dev/null || :
fi
exit "$code"
