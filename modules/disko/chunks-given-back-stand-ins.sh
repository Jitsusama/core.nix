# shellcheck shell=bash # The check that reads it runs under bash.
# What chunks-given-back-check.sh runs chunks-given-back.sh, the script
# named first, among: stand-ins for btrfs, date, timeout and sleep, each
# answering only the calls the script may make, and the accounts'
# runtime folders in a folder of its own, where a mark says someone is
# at the machine. btrfs's usage says the disk's size, the bytes in no
# chunk and what the metadata chunks take and hold, kept in files, and
# each balance step adds what a file of steps gives that step, to the
# bytes in no chunk for a data step and off the metadata chunks for a
# metadata one, named m and its fullness, fails for want of room or
# otherwise, runs until timeout ends it at 06:00, outlives that by a
# minute and is killed, or is killed by day. date reads a clock a step
# can move, on a day whose 06:00 a file can bring forward as a night
# the clocks go forward does, and timeout notes each step's deadline,
# running the step in its own place unless a case asks for the real
# one. sleep's stand-in moves the clock by the script's half minute,
# and a step can be held, which puts the mark up and runs until the
# script's signal ends it, noting that it did. The check sets what
# each case's disk holds (disk, metadata, someone, hold), runs the
# script (give) and says what it expects of the run.

given=$1
work=$(mktemp -d)
mkdir "$work/bin"
gib=$((1024 * 1024 * 1024))
mark="$work/run/1000/someone-at-the-machine"
# The sleep a held step runs on and the timeout one case's step runs
# under, found before the stand-ins take their names.
real_sleep=$(command -v sleep)
real_timeout=$(command -v timeout)

cat >"$work/bin/btrfs" <<EOF
#!$BASH
set -euo pipefail
if [ "\$*" = "filesystem usage -b /" ]; then
  if [ -e "$work/garbled" ]; then
    printf 'Overall:\n    Device size:\t\t952.85GiB\n'
    exit 0
  fi
  printf 'Overall:\n    Device size:\t\t%s\n    Device unallocated:\t\t%s\n' \
    "\$(cat "$work/size")" "\$(cat "$work/free")"
  if [ ! -e "$work/no-metadata" ]; then
    printf '\nData,single: Size:1, Used:1 (100.00%%)\n'
    printf '\nMetadata,DUP: Size:%s, Used:%s (50.00%%)\n' \
      "\$(cat "$work/held")" "\$(cat "$work/filled")"
  fi
  exit 0
fi
if [ "\$#" -ne 4 ] || [ "\$1 \$2" != "balance start" ] || [ "\$4" != / ] \
  || ! [[ \$3 =~ ^-[dm]usage=[0-9]+$ ]]; then
  echo "the stand-in for btrfs was asked: \$*" >&2
  exit 99
fi
# Its room error is matched in English, which only the C locale promises.
if [ "\${LC_ALL:-}" != C ]; then
  echo "the stand-in for btrfs was asked to balance outside the C locale" >&2
  exit 99
fi
# A data step frees room into what's in no chunk, and a metadata step,
# named m and its fullness, takes it off what the metadata chunks hold.
step=\${3#-dusage=}
room="$work/free"
sign=1
if [[ \$3 == -musage=* ]]; then
  step=m\${3#-musage=}
  room="$work/held"
  sign=-1
fi
echo "\$step" >>"$work/steps"
# Runs until a signal ends the step, which it notes, giving the bytes
# named first; or until a minute nothing ended it in, which it notes as
# having outlived them. A minute, since the script asks without waiting
# here and ends it at its first ask. What is named second is done once
# the step can be ended, so no signal comes before it is listened for.
lasts() {
  ended=0
  trap 'ended=1; kill "\$running" 2>/dev/null || true' TERM
  "$real_sleep" 60 &
  running=\$!
  "\$2"
  wait "\$running" || true
  if [ "\$ended" -eq 0 ]; then
    echo "\$step" >>"$work/outlived"
    exit 0
  fi
  echo "\$step" >>"$work/ended"
  echo \$((\$(cat "\$room") + sign * \$1)) >"\$room"
}
comes() {
  : >"$mark"
}
begun() {
  : >"$work/begun"
}
# A held step has someone come to the machine as it runs, for the asks
# the file says first, and runs until it is ended, as one a signal
# killed, having given the bytes the file says second.
if [ -e "$work/hold" ]; then
  read -r stays gives <"$work/hold"
  echo "\$stays" >"$work/stays"
  rm "$work/hold"
  lasts "\$gives" comes
  exit 143
fi
# A step the file doesn't name gives nothing.
read -r gives after < <(awk -v step="\$step" '\$1 == step { print \$2, \$3 }' "$work/gives") || true
if [ -n "\${after:-}" ]; then
  echo "\$after" >"$work/clock"
fi
case "\${gives:-0}" in
fails) exit 1 ;;
fails-full)
  echo "ERROR: error during balancing '/': No space left on device" >&2
  exit 1
  ;;
ends)
  echo 06:00:00 >"$work/clock"
  exit 124
  ;;
ends+*)
  echo \$((\$(cat "\$room") + sign * \${gives#ends+})) >"\$room"
  echo 06:00:00 >"$work/clock"
  exit 124
  ;;
killed)
  echo 06:01:00 >"$work/clock"
  exit 137
  ;;
killed-by-day) exit 137 ;;
comes+*)
  # Someone comes as the step finishes, for two of the script's asks:
  # its signal reaches a step with nothing left to end, which
  # finishes well all the same.
  echo 2 >"$work/stays"
  lasts "\${gives#comes+}" comes
  ;;
comes-fails)
  # Someone comes as the step fails by itself.
  echo 2 >"$work/stays"
  lasts 0 comes
  exit 1
  ;;
comes-killed)
  # Someone comes, and the step outlives the signal by the minute
  # timeout gives it, and ends as timeout says one it killed did.
  echo 2 >"$work/stays"
  lasts 0 comes
  exit 137
  ;;
lasts)
  # Runs until it is ended, with nobody at the machine.
  lasts 0 begun
  exit 143
  ;;
*) echo \$((\$(cat "\$room") + sign * \${gives:-0})) >"\$room" ;;
esac
EOF

# The script's two waits, neither of them kept: two seconds between its
# asks of a step under way, and half a minute between its asks while
# someone is at the machine. The half minute moves the clock on, and
# whoever is there goes once the asks they stay for are spent. Where a
# case says so, their writes take what was in no chunk meanwhile.
cat >"$work/bin/sleep" <<EOF
#!$BASH
set -euo pipefail
case "\$*" in
2) ;;
30)
  IFS=: read -r h m s <"$work/clock"
  now=\$((10#\$h * 3600 + 10#\$m * 60 + 10#\$s + 30))
  printf '%02d:%02d:%02d\n' \$((now / 3600)) \$((now % 3600 / 60)) \$((now % 60)) \\
    >"$work/clock"
  if [ -e "$work/takes" ]; then
    echo 0 >"$work/free"
  fi
  stays=\$(cat "$work/stays")
  if [ "\$stays" -le 1 ]; then
    rm -f "$mark"
  else
    echo \$((stays - 1)) >"$work/stays"
  fi
  ;;
*)
  echo "the stand-in for sleep was asked: \$*" >&2
  exit 99
  ;;
esac
EOF

# The day starts at a round epoch, and 06:00 falls the seconds in the
# shift file after the hour the clock face says. The clock face's epoch
# is taken as the hours before a change of clocks, which is all a case
# starting at 01:30 needs.
cat >"$work/bin/date" <<EOF
#!$BASH
day=864000000
case "\$*" in
"+%H:%M:%S %s")
  IFS=: read -r h m s <"$work/clock"
  echo "\$h:\$m:\$s \$((day + 10#\$h * 3600 + 10#\$m * 60 + 10#\$s))"
  ;;
"-d 06:00 +%s") echo \$((day + 21600 + \$(cat "$work/shift"))) ;;
*)
  echo "the stand-in for date was asked: \$*" >&2
  exit 99
  ;;
esac
EOF

# The step is run in timeout's place, so the script's signal reaches
# the step itself, but where a case asks for the real timeout: the
# signal then passes through it as it does on a machine.
cat >"$work/bin/timeout" <<EOF
#!$BASH
if [ "\$1" != --kill-after=60 ] || ! [[ \$2 =~ ^[0-9]+$ ]] || [ "\$3" != btrfs ]; then
  echo "the stand-in for timeout was asked: \$*" >&2
  exit 99
fi
echo "\$2" >>"$work/deadlines"
if [ -e "$work/real-timeout" ]; then
  exec "$real_timeout" "\$@"
fi
shift 2
exec "\$@"
EOF
chmod +x "$work/bin/btrfs" "$work/bin/date" "$work/bin/timeout" "$work/bin/sleep"

# A disk of SIZE GiB with FREE GiB in no chunk, whose steps give what
# each line of the rest says: a step's fullness, then GiB, "fails",
# "fails-full" (for want of room), "ends", "killed", "killed-by-day",
# "comes+" and GiB (given as someone comes to the machine a minute),
# "comes-fails" (failing by itself as they come), "comes-killed"
# (killed a minute after the signal) or "lasts" (running until it is
# ended, with nobody there), and the clock after it, if the step
# moves it. Its metadata chunks take
# 10 GiB and hold 8, which nothing packs, until metadata says otherwise.
# Nobody is at the machine, whose one account has no mark up, until
# someone or hold says otherwise.
disk() {
  rm -f "$work/garbled" "$work/no-metadata" "$work/hold" "$work/outlived"
  rm -f "$work/real-timeout" "$work/begun" "$work/takes"
  rm -rf "$work/run" "$work/kept" "$work/tmp"
  mkdir -p "$work/run/1000" "$work/kept" "$work/tmp"
  echo 0 >"$work/stays"
  : >"$work/ended"
  echo $(($1 * gib)) >"$work/size"
  echo $(($2 * gib)) >"$work/free"
  metadata 10 8
  shift 2
  : >"$work/steps"
  : >"$work/gives"
  : >"$work/deadlines"
  for line in "$@"; do
    read -r step gives after <<<"$line"
    case "$gives" in
    fails | fails-full | ends | killed | killed-by-day | comes-fails | comes-killed | lasts)
      echo "$step $gives $after" >>"$work/gives"
      ;;
    ends+*) echo "$step ends+$((${gives#ends+} * gib)) $after" >>"$work/gives" ;;
    comes+*) echo "$step comes+$((${gives#comes+} * gib)) $after" >>"$work/gives" ;;
    *) echo "$step $((gives * gib)) $after" >>"$work/gives" ;;
    esac
  done
}

# Someone is at the machine as the script starts, and goes after ASKS
# of its half-minute asks.
someone() {
  echo "$1" >"$work/stays"
  : >"$mark"
}

# The next step run is held: someone comes to the machine as it runs,
# and goes after ASKS of the script's half-minute asks. Ended, it has
# given GIVES GiB, or nothing.
hold() {
  echo "$1 $((${2:-0} * gib))" >"$work/hold"
}

# The disk's metadata chunks take HELD GiB and hold FILLED GiB.
metadata() {
  echo $(($1 * gib)) >"$work/held"
  echo $(($2 * gib)) >"$work/filled"
}

# The script as a machine's unit runs it, with the folder a step's
# words are kept in a folder of the check's own, and another where a
# temporary file falls on a machine's disk.
as_given=(
  env CHUNKS_GIVEN_BACK_RUNTIME="$work/run" RUNTIME_DIRECTORY="$work/kept"
  TMPDIR="$work/tmp" PATH="$work/bin:$PATH" bash "$given" /
)

# However the script ended, it leaves none of a step's words behind,
# and has put none where a machine's disk would have to take them.
expect_nothing_kept() {
  local kept
  kept=$(ls -A "$work/kept" "$work/tmp")
  if [ "$kept" != "$work/kept:

$work/tmp:" ]; then
    echo "the script left a step's words behind, or kept them on the disk: $kept"
    exit 1
  fi
}

# Runs the script at CLOCK (03:00:00 unless given), on a night whose
# 06:00 is SHIFT seconds off the clock face's, and notes how it ended.
give() {
  local status=0
  echo "${CLOCK:-03:00:00}" >"$work/clock"
  echo "${SHIFT:-0}" >"$work/shift"
  "${as_given[@]}" >"$work/out" 2>"$work/err" || status=$?
  echo "$status" >"$work/status"
  expect_nothing_kept
}

expect() {
  local steps status
  steps=$(tr '\n' ' ' <"$work/steps")
  status=$(cat "$work/status")
  if [ "$steps" != "$1" ] || [ "$status" != "$2" ]; then
    echo "$3, but the steps run were '$steps' and it ended $status, not '$1' and $2"
    cat "$work/err"
    exit 1
  fi
}

expect_said() {
  if ! grep -qF "$1" "$work/out" "$work/err"; then
    echo "$2, but it didn't say '$1'"
    cat "$work/out" "$work/err"
    exit 1
  fi
}

# The steps the script's signal ended, and none that ran on past it.
expect_ended() {
  local ended
  ended=$(tr '\n' ' ' <"$work/ended")
  if [ "$ended" != "$1" ] || [ -e "$work/outlived" ]; then
    echo "$2, but the steps ended were '$ended', not '$1', or one ran on unended"
    cat "$work/out" "$work/err"
    exit 1
  fi
}

expect_said_once() {
  local times
  times=$(cat "$work/out" "$work/err" | grep -cF "$1" || true)
  if [ "$times" != 1 ]; then
    echo "$2, but it said '$1' $times times"
    cat "$work/out" "$work/err"
    exit 1
  fi
}

expect_deadlines() {
  local deadlines
  deadlines=$(tr '\n' ' ' <"$work/deadlines")
  if [ "$deadlines" != "$1" ]; then
    echo "$2, but the steps' deadlines were '$deadlines', not '$1'"
    exit 1
  fi
}

expect_unsaid() {
  if grep -qF "$1" "$work/out" "$work/err"; then
    echo "$2, but it said '$1'"
    cat "$work/out" "$work/err"
    exit 1
  fi
}
