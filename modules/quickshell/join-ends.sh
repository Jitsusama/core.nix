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
# when or where the focus was: ssh ends 255 as its connection drops, and
# any join that fails ends other than 0. A window Joel closes hangs up
# everything in it, this script too, which ends there and says nothing,
# and a join he leaves cleanly ends 0, which says nothing either. The
# script never holds a hang-up off, or it would go on to say the join it
# ended as one cut. A hang-up is no proof he closed it, though: the
# sessions kitty dying hangs up every join in it, and those are said
# nowhere. The shell is told
# the session's address, how the words ended and this window's app id, as
# opens-in-sessions.sh gave it, so a window still on the session is told
# from this one; the shell decides whether it's offered, by which codes
# a way lost ends with (Sessions.qml's joinEnded), within 5 s, so a shell
# stalled leaves no script behind. A shell not there to hear is told
# once more two seconds on, since it starts again at each switch and a
# way that drops then is the same loss; unheard twice, the script says
# so in the window and, since the window closes with it, to the journal.
address=$1
shift
"$@"
code=$?
[ "$code" -ne 0 ] || exit 0
heard=1
for pause in 0 2; do
  sleep "$pause"
  if timeout 5 qs ipc call sessions joinEnded "$address" "$code" "${MYCELIUM_APP_ID:-}" \
    > /dev/null 2>&1; then
    heard=0
    break
  fi
done
if [ "$heard" -ne 0 ]; then
  said="sessions: the shell didn't hear that the join of $address ended $code"
  echo "$said" >&2
  systemd-cat --identifier=join-ends --priority=warning echo "$said" 2> /dev/null || :
fi
exit "$code"
