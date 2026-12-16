# shellcheck shell=bash
# Starts the shell's notices (notices.qml, in the account's shell folder) on
# the niri tests/lib/nested-niri.sh runs, with the account's calls-heard file
# saying a call is on, written again and again as its keeper writes it
# (modules/calls' heard.rs). A notice that comes then must wait, unshown, and
# take the line once the file says the call is over; a critical one that
# comes in a call must show at once; and a file left saying a call is on,
# its keeper stopped, must go stale and read as no call. As each call ends
# the shell must say how many it held through it, by the daemon's kind.
# usage: notices-wait-out-a-call.sh <shell folder> <logs> <shell-says.sh>
set -euo pipefail

shell=$1
logs=$2
# shellcheck source=SCRIPTDIR/../../../tests/lib/shell-says.sh
source "$3"
said=$logs/shell.log
# How long, in tenths of a second, the shell may take to say each thing,
# the ten seconds a file takes to go stale among them.
saying=300
heard=${XDG_RUNTIME_DIR:?}/calls-heard

# Says whether a call is on as the keeper does: a fresh file moved over the
# one before it.
hears() {
  printf '%s\n' "$1" > "$heard.fresh"
  mv "$heard.fresh" "$heard"
}

# Keeps saying a call is on, twice a second, so a slow builder never leaves
# the file stale under a call that's still on; and stops, once it has
# written whatever it was writing, so nothing it says comes after.
keeps() {
  touch "$heard.kept"
  while [ -e "$heard.kept" ]; do
    hears on
    sleep 0.5
  done &
  keeping=$!
}
stops() {
  rm -f "$heard.kept"
  wait "$keeping"
}

keeps
qs -p "$shell" > "$said" 2>&1 &
drawing=$!
# shellcheck disable=SC2064 # The shell's pid is known now, and is what's ended.
trap "kill $drawing 2> /dev/null || true; rm -f '$heard.kept'" EXIT

says "Configuration Loaded"
says "report[a call is on]"
notify-send --app-name=Check --expire-time=1000 "In a call" "Waits for its end."
says "report[waits out a call In a call]"
shows=$(qs -p "$shell" ipc call notices shows)
if [ "$shows" != "" ] || grep -qF "report[lines notice In a call]" "$said"; then
  echo "The arrival line showed '$shows' of a notice that came in a call:" >&2
  cat "$said" >&2
  exit 1
fi

# The call over, the one that waited takes the line, and then has its time.
stops
hears off
says "report[no call is on]"
says "report[held through the call: 1 (none 1)]"
says "report[lines notice In a call]"
says "report[rests In a call]"

# In a call again, a critical one shows at once.
keeps
says_again "report[a call is on]" 1
notify-send --app-name=Check --urgency=critical "Urgent" "Shows through a call."
says "report[lines notice Urgent]"
if grep -qF "report[waits out a call Urgent]" "$said"; then
  echo "A critical notice was said to wait out a call:" >&2
  cat "$said" >&2
  exit 1
fi

# Its keeper stopped with the file still saying on, the file goes stale and
# no call is on.
stops
says_again "report[no call is on]" 1
says "report[held through the call: 0]"
