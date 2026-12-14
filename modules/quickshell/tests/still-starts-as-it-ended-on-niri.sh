# shellcheck shell=bash
# Starts the shell's word on how long Joel's keys have been still (still.qml,
# in the account's shell folder) on the niri tests/lib/nested-niri.sh runs,
# thirteen times over, the first six each from what the shell before it left
# in the runtime folder: its last line, and whether someone is marked at the
# machine. The last seven start with no line and then stand in for a machine
# that slept (still.qml says how). Nothing types here, so each start's first
# second passes with no key; where one of the seven has a key come, the
# check's root stands it in by calling what the shell's own monitor calls,
# and a key the compositor tells of stays the desktop's to show
# (docs/testing.md, The Desktop on niri). A start that owes a look is read once the shell has said
# how the look ended, and one that owes none once it has said two seconds
# passed with no key. The check's root (tests/still.qml) says each write of
# the line with the line as it read it back, so what was in the file as a
# look was said, and whether a start owed a look, are read from the order
# of its log and wait on nothing.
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

# Fails unless the line the shell wrote matches: `reads <pattern> <of what
# start>`. It is read once, after `says`, and the line judged is the line
# shown: read again to show it, a failed start showed the line it was
# asked for, the shell having written between the two (a council,
# 2026-12-12). The line there before a look ends is no line the check
# laid but the shell's own, written as it started with the lock's word
# and all, which the two starts with nobody marked would match, so this
# read can't tell whether their look wrote: `looked` does.
reads() {
  local got
  got=$(cat "$line" 2>&1 || true)
  if ! grep -qE "$1" <<< "$got"; then
    echo "quickshell-still doesn't say $1 for $2, but:" >&2
    printf '%s\n' "$got" >&2
    cat "$said" >&2
    exit 1
  fi
}

# The writes of the line the check's root said, each with what it read
# back: all of them, or with words given only those said before the shell
# first said the words: `writes [words]`.
writes() {
  local wrote="still check: the line written at"
  if [ $# -eq 0 ]; then
    grep -F "$wrote" "$said" || true
  else
    sed -n "/still: .*$1/q;p" "$said" | grep -F "$wrote" || true
  fi
}

# Fails unless the look's line was in the file before the shell said how
# the look ended: `looked <words said> <pattern> <of what start>`. The
# last write said before those words must be the look's own, which owes
# no look, must read back as the pattern, and must read back the time it
# was said written at, so the write had landed as it returned. With the
# word said first, the last write before it is the start's, which owes a
# look: every case passed that order, which a gate once failed on, and
# the starts with nobody marked passed a look that never wrote (a
# council, 2026-12-12).
looked() {
  local last at read
  last=$(writes "$1" | tail -n 1)
  read=${last##*, reads }
  at=${last##*the line written at }
  at=${at%%,*}
  if [[ $last != *", a look owed no, reads "* ]] || ! grep -qE "$2" <<< "$read" \
    || [[ $read != *"\"said\":$at,"* ]]; then
    echo "Before the shell said '$1' for $3, the last write of its line was" >&2
    echo "'${last:-none}' and not the look's own, reading back $2 as written then:" >&2
    cat "$said" >&2
    exit 1
  fi
}

# Fails unless the shell began owing no look: `owes_none <of what start>`.
# Its first write says so as the shell starts, where no look said two
# seconds on was all that showed it, a look begun late on a stalled
# builder passing unseen (a council, 2026-12-12).
owes_none() {
  local first
  first=$(writes | head -n 1)
  if [[ $first != *", a look owed no, reads "* ]]; then
    echo "The shell's first write was '${first:-none}', not one owing no look, for $1:" >&2
    cat "$said" >&2
    exit 1
  fi
}

# Fails unless the shell last said the hour so: `hour <gone|not gone> <of what start>`.
# A log with no word of the hour is said as that: unguarded, the grep that
# found none ended the script there, with neither the sentence nor the log.
hour() {
  local last
  last=$(grep -F "still check: the hour is" "$said" | tail -n 1 || true)
  if [ "${last##*the hour is }" != "$1" ]; then
    echo "The shell last said '${last:-nothing of the hour}' rather than '$1' for $2:" >&2
    cat "$said" >&2
    exit 1
  fi
}

# Fails unless the shell's word on keys in use last moved so: `in_use
# <how it ends> <of what start>`, the end a pattern over the word and
# times the line held as it moved.
in_use() {
  local last
  last=$(grep -F "still check: keys in use" "$said" | tail -n 1 || true)
  if ! grep -qE "keys in use $1\$" <<< "$last"; then
    echo "The shell last said '${last:-nothing of keys in use}' rather than" >&2
    echo "'keys in use $1' for $2:" >&2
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

# The first shell of a session finds no line, and says him here from its
# start with no stillness seen: since no time at all, nothing that asks
# since when he's been back could read it.
rm -f "$line" "$someone"
started first
says "still check: two seconds with no key"
owes_none "a shell with none before it"
from_start="^\{\"word\":\"here\",\"since\":[1-9][0-9]*,\"still_from\":0,$ends"
reads "$from_start" "a shell with none before it"
hour "not gone" "a shell with none before it"
if ! grep -qF "still: no line was kept by a shell before" "$said"; then
  echo "A shell with none before it didn't say in its journal that it found no line:" >&2
  cat "$said" >&2
  exit 1
fi
ended

# A shell whose last one said his keys still two hours ago, with nobody
# marked at the machine, says they're still from then, the hour gone, though
# its own count of his keys began a moment ago.
printf '{"word":"still","since":%s,"said":%s}\n' "$two_hours_ago" "$now" > "$line"
started long
says "$unmarked"
looked "$unmarked" "^\{\"word\":\"still\",\"since\":$two_hours_ago,$ends" \
  "a shell started two hours into a stillness, nobody marked there"
reads "^\{\"word\":\"still\",\"since\":$two_hours_ago,$ends" \
  "a shell started two hours into a stillness, nobody marked there"
hour "gone" "a shell started two hours into a stillness, nobody marked there"
ended

# One started half an hour into a stillness keeps that too, the hour not
# yet gone.
printf '{"word":"still","since":%s,"said":%s}\n' "$half_an_hour_ago" "$now" > "$line"
started short
says "$unmarked"
looked "$unmarked" "^\{\"word\":\"still\",\"since\":$half_an_hour_ago,$ends" \
  "a shell started half an hour into a stillness, nobody marked there"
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
looked "$marked" \
  "^\{\"word\":\"here\",\"since\":[1-9][0-9]*,\"still_from\":$two_hours_ago,$ends" \
  "a shell started two hours into a stillness, someone marked there"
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
owes_none "a shell started where the last said him here"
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
owes_none "a shell that found a torn line"
reads "$from_start" "a shell that found a torn line"
hour "not gone" "a shell that found a torn line"
if grep -qF "the shell before said his keys still" "$said"; then
  echo "A shell that found a torn line looked for him as if it had said still:" >&2
  cat "$said" >&2
  exit 1
fi
ended

# A machine asleep says nothing, so a line last said eleven minutes ago
# is a sleep to the first thing the shell hears after it: his keys are
# still from that last saying, and the line says so before the journal
# does. Four times, for the things heard that would each hide it: the
# minute's own saying of the line, a lock asked for, from whose asking
# the stillness would begin were the lock weighed first, a key, which
# weighed first finds him here from before the sleep and says nothing,
# and ten still minutes, which weighed first begin the stillness ten
# minutes before the waking. The key then says him here again, from
# when it came, with the stillness the sleep was kept beside it, and
# the shell says his keys in use only once the line holds that: said
# first, what counts his keys read the word from before the sleep.
#
# Twice more for keys in use as the machine slept, which a lid closed on
# his last touch leaves standing: the tick after it has the shell forget
# them, and a lock asked for before the sleep and let go after it, with
# a key at it before, says nobody here, his keys still from the lock's
# asking (a council, 2026-12-14).
unsaid="the line went unsaid ten minutes or more"
for heard in tick lock key ten used unlock; do
  of="a shell whose line went unsaid eleven minutes before a $heard"
  ended
  rm -f "$line"
  export STILL_CHECK_SLEPT=$heard
  started "asleep-$heard"
  unset STILL_CHECK_SLEPT
  says "$unsaid"
  last=$(grep -F "still check: asleep, the line last said at" "$said" | tail -n 1 || true)
  last=${last##*last said at }
  if [[ ! $last =~ ^[1-9][0-9]*$ ]]; then
    echo "The check's root didn't say when it put the line's last saying, but '$last':" >&2
    cat "$said" >&2
    exit 1
  fi
  locked=false
  if [ "$heard" = lock ]; then
    locked=true
  fi
  since=$last
  if [ "$heard" = unlock ]; then
    since='[1-9][0-9]*'
  fi
  slept="^\{\"word\":\"still\",\"since\":$since,\"said\":[0-9]+,\"locked\":$locked\}$"
  looked "$unsaid" "$slept" "$of"
  case $heard in
    key)
      says "a key, so Joel is at the machine again"
      slept="^\{\"word\":\"here\",\"since\":[1-9][0-9]*,\"still_from\":$last,\"said\":[0-9]+"
      slept="$slept,\"locked\":false\}$"
      says "keys in use yes"
      in_use "yes, the word here since [1-9][0-9]* with a stillness from $last" "$of"
      ;;
    used | unlock)
      says "keys in use no"
      in_use "no, the word still since $since with a stillness from 0" "$of"
      ;;
    *) ;;
  esac
  reads "$slept" "$of"
  hour "not gone" "$of"
done

# A gap is found once. A stillness said before the sleep leaves the gap
# nothing to say, so no step's write closes it: left open, a key at the
# locked screen on waking and then the lock those keys let go were each
# weighed as the first thing heard after the sleep, and his own
# unlocking said nobody here.
of="a shell whose line went unsaid eleven minutes under a lock, his keys still before it"
ended
rm -f "$line"
export STILL_CHECK_SLEPT=pressed
started asleep-pressed
unset STILL_CHECK_SLEPT
says "the lock let go with keys in use, so Joel is at the machine again"
reads "^\{\"word\":\"here\",\"since\":[1-9][0-9]*,\"still_from\":[1-9][0-9]*,$ends" "$of"
hour "not gone" "$of"
