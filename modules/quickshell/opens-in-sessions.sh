#!/bin/sh
# Opens one session's window in the sessions kitty, as Sessions.qml's
# inSessions asks it, decided as the window opens, in what niri starts,
# so the shell waits on nothing.
#
# usage: opens-in-sessions.sh SOCKET CLASS [--directory DIR] COMMAND...
#
# A window is asked of that kitty over its remote-control socket, in a
# runtime folder only Joel's login opens (sessions-kitty's unit), never
# through kitty's single instance, whose name any program could take
# first and so be handed every session's window (ISXEG8, 2026-11-11). The
# window gets kitty's own environment and only its app id beside it.
#
# A kitty started before its unit listened has no socket until the next
# login, so until then it's reached the old way, but only while it is the
# unit's own main process, which nothing else can be. A kitty its unit is
# starting again, 5 s after it ended, is waited on for up to 20 s from
# this start, its last look included, which the shell's answerPatience
# counts on. It's timed by the time since boot, which no time sync steps,
# rather than by counting looks, since each look asks systemd and can be
# slow under a cold boot's load; so each look is cut at 2 s, said if the
# last is, the first always made and another only while it would begin before
# 17 s, with no pause after the last, so the wait ends by 19 s and its
# programs' starts, the kitty's command line read uncut among them. The
# old kitty's own launch, through systemd-run, isn't cut either, as a cut
# could end the kitty it starts were the old one gone since; it's reached
# only until the next login.
# So a window asked of it meanwhile opens once it's back rather than never;
# with neither by then, a kitty that turns the launch down or can't be
# reached, or an old kitty that opens nothing, the journal says why, and
# the shell is told, so it stops counting a viewer (pi-hosted) or a portal
# (pi-session.0 and its cell's address) as coming and asks again at the
# next press (Sessions' untakenFor, its entry not found by an old shell's
# qs, src/io/ipccomm.cpp); it counts no other as coming, so ignores the
# rest.
# It's told when this was started, so a press made since, whose window
# may yet come, is left coming. The kitty's answer is waited for, so a
# launch it turns down is said, for a minute: kitten's own wait for a
# launch's is a day (kitty's launch --response-timeout, which its Go
# kitten takes as the wait for any command's answer, in tools/cmd/at's
# template.go), and the shell asks again after half a minute anyway.
# That minute running out is said as the kitty not answering, never as
# taking no window, since the window may yet come (kitten says so in
# words its at/main.go gives an async command's, such as a launch, whose
# cancel kitty takes as nothing, in its rc/launch.py). The shell is told
# which it was (untakenFor's cause): none, with no kitty there to ask;
# refused, as the one asked opened nothing; or unanswered, as its own
# wait for the window ended long before, and one that comes later is
# still its viewer.
#
# niri gives what it starts no output (its utils/spawning.rs sets stdin,
# stdout and stderr to null), so a run given none runs again once with
# them in the journal, told when it was first started; one given output
# of its own, as a test's, keeps it. Only once the journal is seen to
# take a stream: systemd-cat that can't make one ends before running
# what it was given (its cat.c), which would open no window and tell
# the shell nothing.

# The time since boot in hundredths of a second, from /proc/uptime,
# whose first field always has two decimals, read by cut, as the doors
# test's stand-in for it takes it.
up() {
  since=$(cut -d ' ' -f 1 /proc/uptime)
  echo $((${since%.*} * 100 + 1${since#*.} - 100))
}

# Whether a time is a number as this script writes one: digits with no
# leading zero, few enough for the shell's arithmetic.
number() {
  case $1 in
    '' | 0* | *[!0-9]* | ?????????????????*) return 1 ;;
    *) return 0 ;;
  esac
}

asked=$(date +%s%3N)
started=$(up)
# A first start's times are taken only as its run under the journal is
# given them: with output, both numbers, the start no later than this
# one's and within its 17 s, however slow that run was to start. So any
# other that set them is never evaluated, never holds the wait past its
# own 17 s, and leaves a run given no output still moving to the journal;
# one with output given times it doesn't take says so.
if ! [ /proc/self/fd/2 -ef /dev/null ] && number "${OPENS_IN_SESSIONS_ASKED:-}" &&
  number "${OPENS_IN_SESSIONS_STARTED:-}" &&
  [ $((started - OPENS_IN_SESSIONS_STARTED)) -ge 0 ] &&
  [ $((started - OPENS_IN_SESSIONS_STARTED)) -le 1680 ]; then
  asked=$OPENS_IN_SESSIONS_ASKED
  started=$OPENS_IN_SESSIONS_STARTED
elif ! [ /proc/self/fd/2 -ef /dev/null ]; then
  [ -z "${OPENS_IN_SESSIONS_ASKED:-}${OPENS_IN_SESSIONS_STARTED:-}" ] ||
    echo "sessions: a first start's times weren't taken, so it waits from its own" >&2
elif [ /proc/self/fd/2 -ef /dev/null ] && command -v systemd-cat > /dev/null &&
  systemd-cat --identifier=opens-in-sessions true 2> /dev/null; then
  exec env "OPENS_IN_SESSIONS_ASKED=$asked" "OPENS_IN_SESSIONS_STARTED=$started" \
    systemd-cat --identifier=opens-in-sessions sh "$0" "$@"
fi
unset OPENS_IN_SESSIONS_ASKED OPENS_IN_SESSIONS_STARTED
sock=$1
class=$2
shift 2
dir=$HOME
if [ "$1" = --directory ]; then
  dir=$2
  shift 2
fi

# Whether the unit's main process is a kitty from before it listened,
# marking whether this look went unanswered in time (cut), so only the
# last is said: a look cut before others answered isn't why none came.
old() {
  cut=
  pid=$(timeout 2 systemctl --user show --property=MainPID --value sessions-kitty.service) ||
    [ $? -ne 124 ] || cut=yes
  [ "${pid:-0}" -gt 0 ] &&
    tr "\0" " " < "/proc/$pid/cmdline" | grep -q -- "--instance-group pi-sessions"
}

reached=
cause=none
until [ -S "$sock" ]; do
  if old; then
    reached=old
    break
  fi
  now=$(up)
  [ "$now" -lt $((started + 1680)) ] || break
  sleep 0.2
done

if [ -S "$sock" ]; then
  # kitten's words are kept to tell its wait running out from a launch
  # turned down, and reach the journal whether it opened the window or not.
  said=$(kitten @ --to "unix:$sock" launch --response-timeout 60 --type=os-window \
    --os-window-class "$class" --cwd "$dir" --env "MYCELIUM_APP_ID=$class" "$@" \
    2>&1 > /dev/null)
  launched=$?
  [ -z "$said" ] || printf '%s\n' "$said" >&2
  [ "$launched" -ne 0 ] || exit 0
  # Its own last words, never words of the launch's it may repeat.
  case $(printf '%s\n' "$said" | tail -n 1) in
    *"Timed out waiting for a response from kitty"*)
      cause=unanswered
      echo "sessions: the sessions kitty didn't answer for $class in a minute;" \
        "its window may yet come" >&2
      ;;
    # Nothing listened on the socket, as a kitty crashed leaves until
    # systemd clears its folder, so no kitty heard the ask (kitten's
    # tools/cmd/at/socket_io.go).
    *"Failed to connect to "*)
      cause=none
      echo "sessions: the sessions kitty wasn't listening for $class" >&2
      ;;
    *)
      cause=refused
      echo "sessions: the sessions kitty opened no $class" >&2
      ;;
  esac
elif [ "$reached" = old ]; then
  systemd-run --user --scope --collect --quiet --slice=agents.slice -- \
    env "MYCELIUM_APP_ID=$class" kitty -1 --instance-group pi-sessions --class "$class" \
    --directory "$dir" "$@" && exit 0
  cause=refused
  echo "sessions: the sessions kitty opened no $class" >&2
else
  [ -z "$cut" ] ||
    echo "sessions: systemd didn't name the sessions kitty's process within 2 s" >&2
  echo "sessions: no sessions kitty to open $class in" >&2
fi
told="no kitty took $class"
[ "$cause" != unanswered ] || told="the sessions kitty didn't answer for $class"
# Within 5 s, so a shell stalled or starting again leaves no script behind,
# and the shell's answerPatience holds. A shell from before the cause was
# told has no untakenFor, and qs refuses a call of it before running
# anything (src/io/ipccomm.cpp's EntryNotFound), failing only as
# ipc-replies-whole.patch keeps what the call returned (unpatched, qs
# exits 0 whatever it says), so it's told the old way then, within the
# same 5 s; never after a stall, which the cut ends, as
# the first may yet be heard. qs fails too where the shell ran the first
# and its answer was lost (ipc-replies-whole.patch), whose repeat without
# a cause the shell takes once (Sessions' untaken).
# shellcheck disable=SC2016 # The words are the inner shell's, as given.
timeout 5 sh -c 'qs ipc call sessions untakenFor "$1" "$2" "$3" ||
  qs ipc call sessions untaken "$1" "$2"' sh "$class" "$asked" "$cause" > /dev/null 2>&1 ||
  echo "sessions: the shell didn't hear that $told" >&2
exit 1
