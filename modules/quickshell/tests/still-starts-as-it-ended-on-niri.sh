# shellcheck shell=bash
# Starts the shell's word on how long Joel's keys have been still (still.qml,
# in the account's shell folder) on the niri tests/lib/nested-niri.sh runs,
# six times over, each from what the shell before it left in the runtime
# folder: its last line, and whether someone is marked at the machine.
# Nothing types here, so each start's first second passes with no key, and a
# key bringing him back stays the desktop's to show (docs/testing.md, The
# Desktop on niri). A start that owes a look is read once the shell has said
# how the look ended, and one that owes none once it has said two seconds
# passed with no key.
# usage: still-starts-as-it-ended-on-niri.sh <shell folder> <logs> <shell-says.sh>
set -euo pipefail

shell=$1
logs=$2
# shellcheck source=SCRIPTDIR/../../../tests/lib/shell-says.sh
source "$3"

# How long, in tenths of a second, the shell may take to say each thing.
saying=300
line=${XDG_RUNTIME_DIR:?}/quickshell-still
someone=$XDG_RUNTIME_DIR/someone-at-the-machine
drawing=
said=

# Ends the shell. Its line stays, as it does when the shell's unit stops.
ended() {
  if [ -n "$drawing" ]; then
    kill "$drawing" 2> /dev/null || true
    wait "$drawing" 2> /dev/null || true
    drawing=
  fi
}
trap ended EXIT

# Starts a shell logging to a file of its own: `started <name>`.
started() {
  said=$logs/$1.log
  qs -p "$shell" > "$said" 2>&1 &
  drawing=$!
  says "Configuration Loaded"
}

# Fails unless the line the shell wrote comes to match: `reads <pattern>
# <of what start>`. The shell says a thing in its journal and writes its
# line after (Still.qml's take), so as `says` returns the line may still
# be the one the check laid for it, which no pattern here matches. Read
# once, a start that had said the right thing failed at a gate where the
# write came a moment later, the line it printed being the one it asked
# for (2026-12-12). The line is given as long to say a thing as the shell
# is, and looked at each tenth of a second, as `says` looks at the log.
reads() {
  local tries
  for tries in $(seq "$saying"); do
    grep -qE "$1" "$line" 2> /dev/null && return 0
    sleep 0.1
  done
  echo "quickshell-still doesn't say $1 for $2, in $((tries / 10)) s:" >&2
  cat "$line" >&2 || true
  cat "$said" >&2
  exit 1
}

# Fails unless the shell last said the hour so: `hour <gone|not gone> <of what start>`.
hour() {
  local last
  last=$(grep -F "still check: the hour is" "$said" | tail -n 1)
  if [ "${last##*the hour is }" != "$1" ]; then
    echo "The shell last said '${last:-nothing of the hour}' rather than '$1' for $2:" >&2
    cat "$said" >&2
    exit 1
  fi
}

now=$(date +%s%3N)
two_hours_ago=$((now - 7200000))
half_an_hour_ago=$((now - 1800000))
unmarked="nobody is marked at the machine"
marked="someone is marked at the machine"
# How each line ends: when it was said, and the lock's word, which no lock
# here ever puts true.
ends='"said":[0-9]+,"locked":false\}$'

# The first shell of a session finds no line, and says him here with no
# stillness seen.
rm -f "$line" "$someone"
started first
says "still check: two seconds with no key"
reads "^\{\"word\":\"here\",\"since\":0,\"still_from\":0,$ends" "a shell with none before it"
hour "not gone" "a shell with none before it"
ended

# A shell whose last one said his keys still two hours ago, with nobody
# marked at the machine, says they're still from then, the hour gone, though
# its own count of his keys began a moment ago.
printf '{"word":"still","since":%s,"said":%s}\n' "$two_hours_ago" "$now" > "$line"
started long
says "$unmarked"
reads "^\{\"word\":\"still\",\"since\":$two_hours_ago,$ends" \
  "a shell started two hours into a stillness, nobody marked there"
hour "gone" "a shell started two hours into a stillness, nobody marked there"
ended

# One started half an hour into a stillness keeps that too, the hour not
# yet gone.
printf '{"word":"still","since":%s,"said":%s}\n' "$half_an_hour_ago" "$now" > "$line"
started short
says "$unmarked"
reads "^\{\"word\":\"still\",\"since\":$half_an_hour_ago,$ends" \
  "a shell started half an hour into a stillness, nobody marked there"
hour "not gone" "a shell started half an hour into a stillness, nobody marked there"
ended

# Two hours into a stillness with someone marked at the machine, as a key
# since would have: he's here from now, and the stillness that ended is
# kept beside it.
printf '{"word":"still","since":%s,"said":%s}\n' "$two_hours_ago" "$now" > "$line"
touch "$someone"
started marked
says "$marked"
reads "^\{\"word\":\"here\",\"since\":[1-9][0-9]*,\"still_from\":$two_hours_ago,$ends" \
  "a shell started two hours into a stillness, someone marked there"
hour "not gone" "a shell started two hours into a stillness, someone marked there"
ended

# A shell whose last one said him here keeps its times and looks for nobody.
rm -f "$someone"
printf '{"word":"here","since":%s,"still_from":%s,"said":%s}\n' \
  "$half_an_hour_ago" "$two_hours_ago" "$now" > "$line"
started here
says "still check: two seconds with no key"
reads "^\{\"word\":\"here\",\"since\":$half_an_hour_ago,\"still_from\":$two_hours_ago,$ends" \
  "a shell started where the last said him here"
hour "not gone" "a shell started where the last said him here"
if grep -qF "the shell before said his keys still" "$said"; then
  echo "A shell whose last one said him here looked for him as if it had said still:" >&2
  cat "$said" >&2
  exit 1
fi
ended

# A line that says neither word is no word kept: the shell starts as the
# first of a session does.
printf 'still\n' > "$line"
started torn
says "still check: two seconds with no key"
reads "^\{\"word\":\"here\",\"since\":0,\"still_from\":0,$ends" "a shell that found a torn line"
hour "not gone" "a shell that found a torn line"
if grep -qF "the shell before said his keys still" "$said"; then
  echo "A shell that found a torn line looked for him as if it had said still:" >&2
  cat "$said" >&2
  exit 1
fi
