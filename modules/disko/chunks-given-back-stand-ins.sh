# shellcheck shell=bash # The check that reads it runs under bash.
# What chunks-given-back-check.sh, chunks-given-back-floor-check.sh,
# chunks-given-back-packing-check.sh and
# chunks-given-back-room-check.sh run chunks-given-back.sh,
# the script named first, among: stand-ins for btrfs, date, timeout
# and sleep, each answering only the calls the script may make, the
# accounts' runtime folders in a folder of its own, where a mark says
# someone is at the machine, and a mount table and a folder of block
# devices, where the device the disk is mounted from counts the
# sectors written to it: a step adds to them, and so does a wait for
# someone. btrfs's usage says the disk's size, the bytes in no chunk
# and what the metadata chunks take and hold, kept in files, and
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
# script (give) and says what it expects of the run, in the words of
# chunks-given-back-expects.sh.

# Root writes and looks where the mode says nobody may, so a night
# with nowhere to keep a step's words, one whose word of a short night
# the disk won't take and one with a folder it can't look in for a
# mark can't be tried as root, and those cases are all that hold what
# such a night does: the check fails there and says why, where passing
# them over left a green nothing had earned.
account=$(id -u)
if [ "$account" -eq 0 ]; then
  echo "this check is an account's to run: root writes and looks where the mode says" \
    "nobody may, so a night with nowhere to keep a step's words or the word of a" \
    "short night, and one with a folder it can't look in for a mark, can't be tried" \
    "as root" >&2
  exit 1
fi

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
at=\$(cat "$work/at" && echo .)
at=\${at%\$'\n'.}
if [ "\$*" = "filesystem usage -b \$at" ]; then
  if [ -s "$work/garbled" ]; then
    exit 1
  fi
  if [ -e "$work/garbled" ]; then
    printf 'Overall:\n    Device size:\t\t952.85GiB\n'
    exit 0
  fi
  # Where a step left it so, btrfs says the chunks and nothing of what
  # is in no chunk.
  printf 'Overall:\n    Device size:\t\t%s\n' "\$(cat "$work/size")"
  if [ ! -e "$work/roomless" ]; then
    printf '    Device unallocated:\t\t%s\n' "\$(cat "$work/free")"
  fi
  if [ ! -e "$work/no-metadata" ]; then
    printf '\nData,single: Size:1, Used:1 (100.00%%)\n'
    printf '\nMetadata,DUP: Size:%s, Used:%s (50.00%%)\n' \
      "\$(cat "$work/held")" "\$(cat "$work/filled")"
  fi
  if [ -s "$work/system" ]; then
    read -r size used <"$work/system"
    printf '\nSystem,DUP: Size:%s, Used:%s (0.20%%)\n' "\$size" "\$used"
  fi
  exit 0
fi
if [ "\$#" -ne 4 ] || [ "\$1 \$2" != "balance start" ] || [ "\$4" != "\$at" ] \
  || ! [[ \$3 =~ ^-[dm]usage=[0-9]+,limit=[0-9]+$ ]]; then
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
# The chunks a step may move at the most are noted, and it says, as
# btrfs does, how many it moved: one, unless its line says another
# number, "most", for as many as it may, or "unsaid", for none said.
# A metadata step moves a system chunk beside those, and counts it in
# what it says, where the system chunks are emptier than its fullness.
filter=\${3%,limit=*}
most=\${3##*,limit=}
echo "\$most" >>"$work/limits"
step=\${filter#-dusage=}
room="$work/free"
sign=1
beside=0
if [[ \$filter == -musage=* ]]; then
  step=m\${filter#-musage=}
  room="$work/held"
  sign=-1
  if [ -s "$work/system" ]; then
    read -r size used <"$work/system"
    if [ \$((used * 100)) -lt \$((size * \${step#m})) ]; then
      beside=1
    fi
  fi
fi
echo "\$step" >>"$work/steps"
# Where a case says so, whatever else wrote as the step it names ran
# left the bytes it names in no chunk, however the step then ends, and
# a step leaves btrfs saying nothing of what is in no chunk.
if [ -s "$work/step-takes" ]; then
  read -r of left <"$work/step-takes"
  if [ "\$of" = "\$step" ]; then
    echo "\$left" >"$work/free"
  fi
fi
if [ -e "$work/step-hides-room" ]; then
  : >"$work/roomless"
fi
# A step is written to the device the disk is mounted from, a data
# step as a metadata one: a GiB and 100 MiB each, in the sectors the
# kernel's file counts seventh, where the case's device has one. A
# device that came again as the step ran counts from nothing, and one
# that went as it ran has no count: as any step ran, or as the one
# the case names did.
written="$work/blocks/dm-3/stat"
if [ -s "\$written" ]; then
  awk '{ \$7 += 2301952; print }' "\$written" >"\$written.new"
  mv "\$written.new" "\$written"
  if [ -e "$work/came-again" ]; then
    echo "1 0 8 0 1 0 8 0 0 0 0" >"\$written"
  fi
  if [ -e "$work/goes-unread" ]; then
    gone=\$(cat "$work/goes-unread")
    if [ -z "\$gone" ] || [ "\$gone" = "\$step" ]; then
      rm "\$written"
    fi
  fi
fi
if [ -e "$work/step-garbles" ]; then
  : >"$work/garbled"
fi
if [ -e "$work/step-breaks" ]; then
  echo broken >"$work/garbled"
fi
# A script at fault may run a step over and over, where the clock moves
# only as it waits: past sixty steps the night is ended, and noted.
if [ "\$(wc -l <"$work/steps")" -gt 60 ]; then
  echo 06:00:00 >"$work/clock"
  : >"$work/overrun"
  exit 99
fi
# Where the script keeps the step's words as the step runs is noted
# when it is wrong: a temporary file fallen on the disk, or none under
# the runtime folder. Looked at here, since the script takes its file
# away as it ends.
if [ -n "\$(ls -A "$work/tmp")" ] || [ -z "\$(ls -A "$work/kept")" ]; then
  : >"$work/misplaced"
fi
# Ends the step as the signal named does one that listens for none, so
# what ran it sees a step that died of the signal, as btrfs does.
felled() {
  trap - TERM
  kill "-\$1" "\$\$"
}
# What a step gives, the bytes named: to what is in no chunk for a
# data step, and off what the metadata chunks take for a metadata
# one. Where a case says so, what a metadata step takes off its
# chunks goes into no chunk, both copies of it, as chunks handed back
# do, however the step ends. Only where a case says so: the cases
# older than the script's reading after a step hold their bounds with
# the room in no chunk left as the case set it.
gave() {
  echo \$((\$(cat "\$room") + sign * \$1)) >"\$room"
  if [ "\$sign" -eq -1 ] && [ -e "$work/hands-back" ]; then
    echo \$((\$(cat "$work/free") + 2 * \$1)) >"$work/free"
  fi
}
said() {
  case "\${moves:-1}" in
  unsaid) ;;
  most) echo "Done, had to relocate \$((most + beside)) out of 900 chunks" ;;
  *) echo "Done, had to relocate \$((\${moves:-1} + beside)) out of 900 chunks" ;;
  esac
}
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
  # Where a case says so, the step is slow to die: signalled, it
  # stays until the case lets it go, and notes itself as never let go
  # where half a minute passes first, so a script that waits for a
  # step it shouldn't fails its case and hangs nothing.
  if [ -e "$work/dies-slowly" ]; then
    asked=0
    until [ -e "$work/let-die" ]; do
      asked=\$((asked + 1))
      if [ "\$asked" -gt 600 ]; then
        echo "\$step" >>"$work/unreleased"
        break
      fi
      "$real_sleep" 0.05
    done
  fi
  # Where a case says so, the step writes as much again once it is
  # signalled, a moment on, as one that ends the chunk it was moving
  # does, and only then is noted as ended. It heeds the signal no more,
  # nor does its pause, so one sent to its whole group cuts neither.
  if [ -e "$work/writes-on" ]; then
    trap '' TERM
    "$real_sleep" 0.2
    awk '{ \$7 += 2301952; print }' "\$written" >"\$written.new"
    mv "\$written.new" "\$written"
  fi
  echo "\$step" >>"$work/ended"
  gave "\$1"
}
comes() {
  : >"$mark"
  if [ -e "$work/took" ]; then
    echo 0 >"$work/free"
  fi
}
begun() {
  : >"$work/begun"
}
# A held step has someone come to the machine as it runs, for the asks
# the file says first, and runs until it is ended, as one a signal
# killed, having given the bytes the file says second. Where a case
# says they took the room as they came, nothing is in no chunk by then.
if [ -e "$work/hold" ]; then
  read -r stays gives <"$work/hold"
  echo "\$stays" >"$work/stays"
  rm "$work/hold"
  lasts "\$gives" comes
  felled TERM
fi
# A step the file doesn't name gives nothing. One it names on several
# lines takes them a run each, and the last from then on.
runs=\$(grep -cx -- "\$step" "$work/steps")
read -r gives moves after < <(awk -v step="\$step" -v runs="\$runs" '
  \$1 == step { line = \$2 " " \$3 " " \$4; seen++; if (seen == runs) exit }
  END { print line }
' "$work/gives") || true
if [ "\${after:-}" = - ]; then
  after=""
fi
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
  gave "\${gives#ends+}"
  echo 06:00:00 >"$work/clock"
  exit 124
  ;;
killed)
  echo 06:01:00 >"$work/clock"
  exit 137
  ;;
killed-by-day) exit 137 ;;
dies)
  # Killed by something else as it runs, as the kernel kills one for
  # want of memory: after the script has asked after it.
  "$real_sleep" 0.2
  felled KILL
  ;;
comes+*)
  # Someone comes as the step finishes, for two of the script's asks:
  # its signal reaches a step with nothing left to end, which
  # finishes well all the same.
  echo 2 >"$work/stays"
  lasts "\${gives#comes+}" comes
  said
  ;;
comes-fails)
  # Someone comes as the step fails by itself.
  echo 2 >"$work/stays"
  lasts 0 comes
  exit 1
  ;;
comes-killed | comes-outlived)
  # Someone comes, and the step outlives the signal by the minute
  # timeout gives it, and ends as timeout says one it killed did, or
  # as timeout says one that died of the signal only after its kill.
  echo 2 >"$work/stays"
  lasts 0 comes
  [ "\$gives" = comes-outlived ] || exit 137
  exit 124
  ;;
lasts)
  # Runs until it is ended, with nobody at the machine.
  lasts 0 begun
  felled TERM
  ;;
stays+*)
  # Runs half a second, which the script asks after it many times in,
  # and gives its room unless a signal ended it, which it notes.
  ended=0
  trap 'ended=1' TERM
  "$real_sleep" 0.5 &
  wait "\$!" || true
  if [ "\$ended" -eq 1 ]; then
    echo "\$step" >>"$work/ended"
    felled TERM
  fi
  gave "\${gives#stays+}"
  said
  ;;
*)
  gave "\${gives:-0}"
  said
  ;;
esac
EOF

# The script's three waits, none of them kept: two seconds between its
# asks of a step under way, half a minute between its asks while
# someone is at the machine, and the ten seconds it rests after a step
# run with them there, which are noted. The half minute and the ten
# seconds move the clock on, and whoever is there goes once the half
# minutes they stay for are spent, or at the first rest where a case
# says so. Where a case says so, their writes take what was in no chunk
# as a half minute passes, all of it or down to the bytes the case
# names; a rest finds the bytes it names in no chunk; or btrfs's usage
# can't be read from then on, garbled or, where the case says a word of
# it, failing with nothing said: for that half minute alone where the
# word is once.
cat >"$work/bin/sleep" <<EOF
#!$BASH
set -euo pipefail
# The clock moved on by the seconds named.
on() {
  IFS=: read -r h m s <"$work/clock"
  now=\$((10#\$h * 3600 + 10#\$m * 60 + 10#\$s + \$1))
  printf '%02d:%02d:%02d\n' \$((now / 3600)) \$((now % 3600 / 60)) \$((now % 60)) \\
    >"$work/clock"
}
case "\$*" in
2) ;;
10)
  on 10
  echo 10 >>"$work/rests"
  if [ -e "$work/goes" ]; then
    rm -f "$mark" "$work/goes"
  fi
  if [ -e "$work/frees" ]; then
    mv "$work/frees" "$work/free"
  fi
  ;;
30)
  on 30
  # Whoever the script waits for writes as it waits: 3 GiB a half
  # minute to the device the disk is mounted from.
  if [ -s "$work/blocks/dm-3/stat" ]; then
    awk '{ \$7 += 6291456; print }' "$work/blocks/dm-3/stat" >"$work/blocks/dm-3/stat.new"
    mv "$work/blocks/dm-3/stat.new" "$work/blocks/dm-3/stat"
  fi
  if [ -s "$work/takes" ]; then
    cp "$work/takes" "$work/free"
  elif [ -e "$work/takes" ]; then
    echo 0 >"$work/free"
  fi
  if [ -e "$work/garbles" ]; then
    if [ -e "$work/garbled" ] && grep -qx once "$work/garbles"; then
      rm "$work/garbles" "$work/garbled"
    else
      cp "$work/garbles" "$work/garbled"
    fi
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
"+%s")
  if [ -s "$work/clockless" ]; then
    cat "$work/clockless"
    exit 0
  fi
  if [ -e "$work/clockless" ]; then
    exit 1
  fi
  IFS=: read -r h m s <"$work/clock"
  echo "\$((day + 10#\$h * 3600 + 10#\$m * 60 + 10#\$s))"
  ;;
*)
  echo "the stand-in for date was asked: \$*" >&2
  exit 99
  ;;
esac
EOF

# The machine's own stat, but for a night whose standard error can't
# be looked at, which a file named streamless says.
looks=$(command -v stat)
cat >"$work/bin/stat" <<EOF
#!$BASH
if [ -e "$work/streamless" ]; then
  exit 1
fi
exec "$looks" "\$@"
EOF

# The step is run in timeout's place, so the script's signal reaches
# the step itself, but where a case asks for the real timeout: the
# signal then passes through it as it does on a machine.
cat >"$work/bin/timeout" <<EOF
#!$BASH
if [ "\$1 \$2" != "--foreground --kill-after=60" ] || ! [[ \$3 =~ ^[0-9]+$ ]] ||
  [ "\$4" != btrfs ]; then
  echo "the stand-in for timeout was asked: \$*" >&2
  exit 99
fi
echo "\$3" >>"$work/deadlines"
if [ -e "$work/real-timeout" ]; then
  exec "$real_timeout" "\$@"
fi
exec "\${@:4}"
EOF
chmod +x "$work/bin/btrfs" "$work/bin/date" "$work/bin/timeout" "$work/bin/sleep" "$work/bin/stat"

# A disk of SIZE GiB with FREE GiB in no chunk, whose steps give what
# each line of the rest says: a step's fullness, then GiB, "fails",
# "fails-full" (for want of room), "ends", "killed", "killed-by-day",
# "dies" (killed by something else as it runs), "comes+" and GiB
# (given as someone comes to the machine a minute), "comes-fails"
# (failing by itself as they come), "comes-killed" (killed a minute
# after the signal), "comes-outlived" (dead of the signal after that
# minute, which timeout says as timed out), "lasts" (running until
# it is ended, with nobody there) or "stays+" and GiB (given after
# half a second, unless a signal ends it), and the clock after it,
# if the step moves it. GiB
# may be followed by "x" and the chunks the step says it moved: a
# number, "most" for as many as it may, or "unsaid" for a step that
# says none; one, left out. A step named on several lines takes them
# a run each, and the last from then on. Its metadata chunks take 10
# GiB and hold 8, which nothing packs, until metadata says otherwise,
# and its system chunks take 8 MiB and hold 16 KiB, until system says
# otherwise. Nobody is at the machine, whose one account has no mark
# up, until someone or hold says otherwise. The folder its unit names
# for the word of a short night is gone, for the night to make, unless
# KEPT says the word of the night before stays in it.
disk() {
  if [ -z "${KEPT:-}" ]; then
    chmod -R u+w "$work/state" 2>/dev/null || true
    rm -rf "$work/state"
  fi
  rm -f "$work/clockless" "$work/streamless" "$work/garbled" "$work/no-metadata" "$work/hold"
  rm -f "$work/real-timeout" "$work/begun" "$work/takes" "$work/goes" "$work/outlived"
  rm -f "$work/overrun" "$work/misplaced" "$work/garbles" "$work/took"
  rm -f "$work/step-garbles" "$work/frees" "$work/came-again" "$work/goes-unread"
  rm -f "$work/hands-back" "$work/step-takes" "$work/step-hides-room" "$work/roomless"
  rm -f "$work/step-breaks" "$work/writes-on" "$work/dies-slowly" "$work/let-die" "$work/unreleased"
  rm -rf "$work/run" "$work/kept" "$work/tmp"
  mkdir -p "$work/run/1000" "$work/kept" "$work/tmp"
  echo 0 >"$work/stays"
  echo / >"$work/at"
  : >"$work/ended"
  echo $(($1 * gib)) >"$work/size"
  echo $(($2 * gib)) >"$work/free"
  device
  metadata 10 8
  system 8388608 16384
  shift 2
  : >"$work/steps"
  : >"$work/gives"
  : >"$work/deadlines"
  : >"$work/limits"
  : >"$work/rests"
  for line in "$@"; do
    read -r step gives after <<<"$line"
    moves=1
    if [[ $gives == *x* ]]; then
      moves=${gives#*x}
      gives=${gives%x*}
    fi
    after=${after:--}
    case "$gives" in
    fails | fails-full | ends | killed | killed-by-day | dies | comes-[a-z]* | lasts)
      echo "$step $gives $moves $after" >>"$work/gives"
      ;;
    ends+*) echo "$step ends+$((${gives#ends+} * gib)) $moves $after" >>"$work/gives" ;;
    comes+*) echo "$step comes+$((${gives#comes+} * gib)) $moves $after" >>"$work/gives" ;;
    stays+*) echo "$step stays+$((${gives#stays+} * gib)) $moves $after" >>"$work/gives" ;;
    *) echo "$step $((gives * gib)) $moves $after" >>"$work/gives" ;;
    esac
  done
}

# Someone is at the machine as the script starts, and goes after ASKS
# of its half-minute asks.
someone() {
  echo "$1" >"$work/stays"
  : >"$mark"
}

# Whoever is at the machine goes at the script's first rest of ten
# seconds.
goes() {
  : >"$work/goes"
}

# As the step named STEP runs, each run of it, whatever else writes
# leaves GIB in no chunk, however the step ends: a step that fails or
# is killed gives nothing itself, and one that packs its chunks hands
# room back, so neither can take the room a reading after it finds.
taken() {
  echo "$1 $(($2 * gib))" >"$work/step-takes"
}

# The next step run is held: someone comes to the machine as it runs,
# and goes after ASKS of the script's half-minute asks. Ended, it has
# given GIVES GiB, or nothing.
hold() {
  echo "$1 $((${2:-0} * gib))" >"$work/hold"
}

# The disk is mounted from an opened volume, named as the kernel names
# one, by a link to it, on the last of the lines for its mount point:
# an earlier one names what it was mounted over, and another mount
# point's another device, whose sectors written never move. The
# volume's have been written 3 GiB and 300 MiB as the night starts.
device() {
  rm -rf "$work/devices" "$work/blocks"
  mkdir -p "$work/devices/mapper" "$work/blocks/dm-3" "$work/blocks/sda1" "$work/blocks/sda2"
  : >"$work/devices/dm-3"
  ln -s ../dm-3 "$work/devices/mapper/root"
  echo "9 0 72 3 5 0 6905856 7 0 3 10" >"$work/blocks/dm-3/stat"
  echo "9 0 72 3 5 0 8192 7 0 3 10" >"$work/blocks/sda1/stat"
  echo "9 0 72 3 5 0 8192 7 0 3 10" >"$work/blocks/sda2/stat"
  printf '%s\n' \
    "21 1 8:1 / / rw,relatime shared:1 - ext4 /dev/sda1 rw" \
    "29 21 0:27 /root / rw,noatime shared:2 master:1 - btrfs $work/devices/mapper/root rw,ssd" \
    "33 29 8:2 / /home rw,relatime shared:3 - ext4 /dev/sda2 rw" >"$work/mounts"
}

# The disk's metadata chunks take HELD GiB and hold FILLED GiB.
metadata() {
  echo $(($1 * gib)) >"$work/held"
  echo $(($2 * gib)) >"$work/filled"
}

# The disk's system chunks take HELD bytes and hold FILLED, or Btrfs
# says nothing of them where HELD is "unsaid".
system() {
  if [ "$1" = unsaid ]; then
    : >"$work/system"
  else
    echo "$1 $2" >"$work/system"
  fi
}

# The script as a machine's unit runs it, with the folder a step's
# words are kept in a folder of the check's own, and another where a
# temporary file falls on a machine's disk.
as_given=(
  env CHUNKS_GIVEN_BACK_RUNTIME="$work/run" RUNTIME_DIRECTORY="$work/kept"
  CHUNKS_GIVEN_BACK_MOUNTS="$work/mounts" CHUNKS_GIVEN_BACK_BLOCKS="$work/blocks"
  TMPDIR="$work/tmp" PATH="$work/bin:$PATH" bash "$given" /
)

# However the script ended, it leaves none of a step's words behind,
# and as each step ran it kept them under the runtime folder, where
# memory holds them, and not where a machine's disk would have to.
expect_nothing_kept() {
  local kept
  kept=$(ls -A "$work/kept" "$work/tmp")
  if [ "$kept" != "$work/kept:

$work/tmp:" ]; then
    echo "the script left a step's words behind: $kept"
    exit 1
  fi
  if [ -e "$work/misplaced" ]; then
    echo "a step's words weren't kept under the runtime folder as it ran"
    exit 1
  fi
}

# Runs the script at CLOCK (03:00:00 unless given), on a night whose
# 06:00 is SHIFT seconds off the clock face's, and notes how it ended.
# It is given the mount AT names, / unless one is, and the stand-in
# for btrfs answers for that one alone.
# It runs with the folder its unit names for the word of a short
# night, or by hand with none named where STATELESS says so. What it
# says goes to no journal, and it is told of none, unless JOURNAL says
# otherwise: "own" names its standard error as the journal's stream,
# by device and inode as systemd does, and anything else is given as
# the name of a stream that isn't its own, as a night run by hand from
# a unit's terminal inherits one.
give() {
  local status=0 journal=(-u JOURNAL_STREAM) folder=(-u CHUNKS_GIVEN_BACK_STATE) stream
  local but_mount=$((${#as_given[@]} - 1))
  : >"$work/err"
  printf '%s\n' "${AT:-/}" >"$work/at"
  if [ "${JOURNAL:-}" = own ]; then
    stream=$(stat -c %d:%i "$work/err")
    journal=("JOURNAL_STREAM=$stream")
  elif [ -n "${JOURNAL:-}" ]; then
    journal=("JOURNAL_STREAM=$JOURNAL")
  fi
  if [ -z "${STATELESS:-}" ]; then
    folder=("CHUNKS_GIVEN_BACK_STATE=$work/state")
  fi
  echo "${CLOCK:-03:00:00}" >"$work/clock"
  echo "${SHIFT:-0}" >"$work/shift"
  env "${journal[@]}" "${folder[@]}" "${as_given[@]:0:but_mount}" "${AT:-/}" \
    >"$work/out" 2>"$work/err" || status=$?
  echo "$status" >"$work/status"
  expect_nothing_kept
  if [ -e "$work/overrun" ]; then
    echo "the script ran more than sixty steps in a night"
    cat "$work/out" "$work/err"
    exit 1
  fi
}

# Runs the script by night as give does, and ends it by the signal a
# unit stopped sends, or the one ENDED_BY names, once its first step
# is under way, noting how it ended. An interrupt is the script's to
# take, where a shell starts what it doesn't wait for deaf to one.
# Both waits ask twenty times a second, a minute at most: the
# step's start and its noted end each come in their own time. A step
# slow to die is let go by what its case names: "left", once the
# script has ended; "forgotten", once the word of the night before
# is gone and the wait is said, with the script still there; and
# "hurried", once the script has ended after those and a second
# signal, the one named after it, sent until it ends since one
# before its wait ends none. Let go late, it is noted so, and a
# script that stayed through them all is killed, to fail its case
# and hang nothing.
give_ended() {
  local script status=0 asked=0 slow="" again="" running
  echo 03:00:00 >"$work/clock"
  echo 0 >"$work/shift"
  env -u JOURNAL_STREAM --default-signal=INT CHUNKS_GIVEN_BACK_STATE="$work/state" \
    "${as_given[@]}" >"$work/out" 2>"$work/err" &
  script=$!
  until [ -e "$work/begun" ]; do
    asked=$((asked + 1))
    if [ "$asked" -gt 1200 ]; then
      echo "a step the script was to be ended under never began"
      exit 1
    fi
    "$real_sleep" 0.05
  done
  kill "-${ENDED_BY:-TERM}" "$script"
  { read -r slow again <"$work/dies-slowly"; } 2>/dev/null || true
  if [ "$slow" = forgotten ] || [ "$slow" = hurried ]; then
    asked=0
    until [ ! -e "$work/state/short" ] && grep -qF "waits for the step" "$work/err"; do
      asked=$((asked + 1))
      if [ "$asked" -gt 600 ]; then
        echo "the word stayed or the wait went unsaid" >>"$work/unreleased"
        break
      fi
      "$real_sleep" 0.05
    done
  fi
  if [ "$slow" = hurried ]; then
    asked=0
    while :; do
      # Unheard, since bash says here, of itself, that the script was killed.
      { running=$(jobs -pr); } 2>/dev/null
      if [ -z "$running" ]; then
        break
      fi
      kill "-$again" "$script" 2>/dev/null || true
      asked=$((asked + 1))
      if [ "$asked" -gt 600 ]; then
        echo "the script stayed" >>"$work/unreleased"
        kill -KILL "$script" 2>/dev/null || true
        break
      fi
      "$real_sleep" 0.05
    done
  fi
  [ "$slow" != forgotten ] || : >"$work/let-die"
  wait "$script" || status=$?
  : >"$work/let-die"
  asked=0
  until [ -s "$work/ended" ] || [ "$asked" -gt 1200 ]; do
    asked=$((asked + 1))
    "$real_sleep" 0.05
  done
  echo "$status" >"$work/status"
  expect_nothing_kept
}
