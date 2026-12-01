# shellcheck shell=bash
# What a Mac's follower runs to tell its person the Mac can't update
# (src/tell.rs), as a notice in their session. Why it can't comes as the
# one argument. A pause is told in its own words, since it waits for a
# person and trying again passes nothing; anything else is said in a
# person's words instead, with where the follower's log keeps the why.
case "$1" in
  "updates have been paused"* | "updates are paused"*)
    title="This Mac's updates are paused"
    body="$1"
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
