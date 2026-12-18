# shellcheck shell=bash
# What a Mac's follower runs to tell its person the Mac can't update
# (src/tell.rs), as a notice in their session. Why it can't comes as the
# one argument. A pause is told with what ends it first, since it waits
# for a person and trying again passes nothing, and a banner keeps only
# its opening; the follower's log keeps the whole why. A held file that
# couldn't be read is told first that its holds are gone, since resuming
# is then the last guard dropped, and without sending them to the log,
# whose refusal names only how to resume. These openings are src/tell.rs's
# PAUSE_OPENINGS, and its tests hold them here. A Mac that has taken no
# system built elsewhere for an hour is told what updates it meanwhile,
# since the next one built is refused the same way (NOT_TAKEN_OPENING).
# Anything else is said in a person's words instead. None names a command
# to type, since a notice has nowhere to type one, which src/tell.rs's
# tests hold here too.
case "$1" in
  "updates have been paused"*)
    title="This Mac's updates are paused"
    body="It updates itself again once they're resumed. Why is in Library/Logs/update-to-main-follows.log."
    ;;
  "updates are paused, since the file keeping what's held couldn't be read"*)
    title="This Mac's updates are paused"
    body="Its held commits were lost with an unreadable file. Hold any again before updates are resumed."
    ;;
  "this machine has taken no system built elsewhere for"*)
    title="This Mac hasn't updated in an hour"
    body="Every system built for it elsewhere was refused. An update asked for on this Mac builds main here; Library/Logs/update-to-main-follows.log says why."
    ;;
  *)
    title="This Mac couldn't update"
    body="It tries again once there's something newer. Why is in Library/Logs/update-to-main-follows.log."
    ;;
esac
exec /usr/bin/osascript \
  -e 'on run argv' \
  -e 'display notification (item 2 of argv) with title (item 1 of argv)' \
  -e 'end run' \
  "$title" "$body"
