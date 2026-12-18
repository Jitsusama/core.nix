# shellcheck shell=bash
# Stands in for the node a pi host runs on, in pi-hosts-recover's VM. It
# takes the host's command line, writes its pid to its kind's starts and the
# harness's program it was given to its kind's entries as it begins, says
# it's ready as the host does once it listens, and pings the
# watchdog each second from its own loop. A file named hang in its folder
# makes one start stop pinging while it stays alive, as a host whose loop
# is wedged does, and one named deaf does the same deaf to the watchdog's
# SIGABRT, as a node does whose loop spins with a JavaScript listener for
# it; one named crash makes every start fail once it's ready,
# and one named refuse makes it exit 78 before it's ready, as a host does
# when it refuses what it was given. One named hog makes one start run a
# command that takes a gigabyte, as a conversation's build might, which
# writes how it ended to hog.status if it gets to. One named fail-stop makes
# one start exit 1 when it's stopped, as a host's stop did when a write
# threw on its way out. One named falls in the version the harness's
# program leads to, where the install's current is a link to one, makes
# every start on that version fail before it's ready, as a host does that
# can't start on a harness swapped in under it.
kind="${*: -1}"
entry="${*: -2:1}"
dir="$HOME/stand-in"
mkdir -p "$dir"
# Only one start fails its stop, so the one it restarts into stops cleanly.
trap 'if mv "$dir/fail-stop" "$dir/failed-stop" 2>/dev/null; then exit 1; fi; exit 0' TERM
echo "$$" >>"$dir/$kind.starts"
echo "$entry" >>"$dir/$kind.entries"
if [ -e "$dir/refuse" ]; then
  exit 78
fi
# The version holds the program in its scripts folder.
program="$(readlink -m "$entry")"
if [ -e "${program%/*/*}/falls" ]; then
  exit 1
fi
systemd-notify --ready "STATUS=ready, serving no conversations"
while true; do
  if [ -e "$dir/crash" ]; then
    exit 1
  fi
  # Only one start hangs, so the next comes back to a loop that turns.
  if mv "$dir/hang" "$dir/hung" 2>/dev/null; then
    exec sleep infinity
  fi
  # An ignored signal stays ignored through exec, so sleep ignores it too.
  if mv "$dir/deaf" "$dir/deafened" 2>/dev/null; then
    trap '' ABRT
    exec sleep infinity
  fi
  if mv "$dir/hog" "$dir/hogged" 2>/dev/null; then
    # tail holds a line until its newline, and /dev/zero never sends one.
    # Its kill fails the pipeline, which would end the subshell unsaid.
    (
      status=0
      # shellcheck disable=SC2312 # pipefail hands the pipeline tail's kill.
      head -c 1G /dev/zero | tail -n 1 >/dev/null || status=$?
      echo "${status}" >"$dir/hog.status"
    ) &
  fi
  systemd-notify WATCHDOG=1
  sleep 1
done
