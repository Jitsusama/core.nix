# shellcheck shell=bash # The check runs it with bash.
# Runs chunks-given-back.sh, the script named first, with stand-ins for
# btrfs, date and timeout, each answering only the calls the script may
# make. btrfs's usage says the disk's size, the bytes in no chunk and
# what the metadata chunks take and hold, kept in files, and each balance
# step adds what a file of steps gives that step, to the bytes in no
# chunk for a data step and off the metadata chunks for a metadata one,
# named m and its fullness, fails for want of room or otherwise, runs
# until timeout ends it at 06:00, outlives that by a minute and is
# killed, or is killed by day. date reads a clock a step
# can move, on a day whose 06:00 a file can bring forward as a night the
# clocks go forward does, and timeout notes each step's deadline. It
# balances only from 01:00 to 06:00 and while short, ends a step at
# 06:00, stops at the first step that frees enough, goes past a step that
# fails or is killed by day, stops at half-full chunks, ends well when
# left short only by full chunks or 06:00, saying which, and fails when no
# step finished, the half-full one was killed by day or failed for anything
# but room, or it can't read the usage. With enough in no chunk it packs
# metadata chunks holding empty more than half of what's in them and more
# than 8 GiB, until a quarter of it, 4 GiB at least, is empty or the
# chunks left are 70% full, ending and failing as the data steps do.
set -euo pipefail

given=$1
work=$(mktemp -d)
mkdir "$work/bin"
gib=$((1024 * 1024 * 1024))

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
*) echo \$((\$(cat "\$room") + sign * \${gives:-0})) >"\$room" ;;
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

cat >"$work/bin/timeout" <<EOF
#!$BASH
if [ "\$1" != --kill-after=60 ] || ! [[ \$2 =~ ^[0-9]+$ ]] || [ "\$3" != btrfs ]; then
  echo "the stand-in for timeout was asked: \$*" >&2
  exit 99
fi
echo "\$2" >>"$work/deadlines"
shift 2
exec "\$@"
EOF
chmod +x "$work/bin/btrfs" "$work/bin/date" "$work/bin/timeout"

# A disk of SIZE GiB with FREE GiB in no chunk, whose steps give what
# each line of the rest says: a step's fullness, then GiB, "fails",
# "fails-full" (for want of room), "ends", "killed" or "killed-by-day",
# and the clock after it, if the step moves it. Its metadata chunks take
# 10 GiB and hold 8, which nothing packs, until metadata says otherwise.
disk() {
  rm -f "$work/garbled" "$work/no-metadata"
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
    fails | fails-full | ends | killed | killed-by-day)
      echo "$step $gives $after" >>"$work/gives"
      ;;
    ends+*) echo "$step ends+$((${gives#ends+} * gib)) $after" >>"$work/gives" ;;
    *) echo "$step $((gives * gib)) $after" >>"$work/gives" ;;
    esac
  done
}

# The disk's metadata chunks take HELD GiB and hold FILLED GiB.
metadata() {
  echo $(($1 * gib)) >"$work/held"
  echo $(($2 * gib)) >"$work/filled"
}

# Runs the script at CLOCK (03:00:00 unless given), on a night whose
# 06:00 is SHIFT seconds off the clock face's, and notes how it ended.
give() {
  local status=0
  echo "${CLOCK:-03:00:00}" >"$work/clock"
  echo "${SHIFT:-0}" >"$work/shift"
  PATH="$work/bin:$PATH" bash "$given" / >"$work/out" 2>"$work/err" || status=$?
  echo "$status" >"$work/status"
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

expect_deadlines() {
  local deadlines
  deadlines=$(tr '\n' ' ' <"$work/deadlines")
  if [ "$deadlines" != "$1" ]; then
    echo "$2, but the steps' deadlines were '$deadlines', not '$1'"
    exit 1
  fi
}

disk 950 50
give
expect "" 0 "a disk with 50 GiB in no chunk is left alone"

disk 200 20
give
expect "" 0 "a small disk with a tenth of it in no chunk is left alone"

disk 950 0 "0 5" "5 10" "10 40" "20 40"
give
expect "0 5 10 " 0 "balancing stops at the first step that frees enough"
expect_deadlines "10800 10800 10800 " "each step at 03:00 is given until 06:00"

disk 950 0 "0 50"
give
expect "0 " 0 "a step that frees exactly enough is the last"

disk 950 0 "0 fails" "5 fails" "10 60"
give
expect "0 5 10 " 0 "a step that fails is passed for the next"

disk 950 0 "0 1"
give
expect "0 5 10 20 30 40 50 " 0 "balancing stops at half-full chunks and ends well short"
expect_said "after chunks up to half full" "a night whose steps gave too little says files must go"

disk 950 0 "0 fails" "5 1" "10 1" "20 1" "30 1" "40 1" "50 1"
give
expect "0 5 10 20 30 40 50 " 0 "an early step's failure doesn't fail a night the rest finish"
expect_said "needs files gone" "a night whose later steps finish short says files must go"

disk 950 0 "0 fails" "5 fails" "10 fails" "20 fails" "30 fails" "40 fails" "50 fails"
give
expect "0 5 10 20 30 40 50 " 1 "a night when every step fails fails"
expect_said "no balance step finished" "a night when every step fails says none finished"

disk 950 0
touch "$work/garbled"
give
expect "" 65 "usage it can't read balances nothing and fails"

disk 950 0 "0 50"
CLOCK=09:00:00 give
expect "" 0 "a start by day balances nothing"

disk 950 0 "0 50"
CLOCK=00:59:59 give
expect "" 0 "a start before 01:00 balances nothing"

disk 950 0 "0 50"
CLOCK=06:00:00 give
expect "" 0 "a start at 06:00 balances nothing"

disk 950 0 "0 50"
CLOCK=01:00:00 give
expect "0 " 0 "a start at 01:00 balances"

disk 950 0 "0 50"
CLOCK=05:59:00 give
expect "0 " 0 "a step begun a minute before 06:00 runs"
expect_deadlines "60 " "a step begun a minute before 06:00 is given that minute"

disk 950 0 "0 1 06:00:00" "5 50"
CLOCK=05:00:00 give
expect "0 " 0 "a night that reaches 06:00 between steps stops and ends well short"

disk 950 0 "0 1 05:00:00" "5 50"
give
expect "0 5 " 0 "a step after the clock moves is run"
expect_deadlines "10800 3600 " "each step is given only until 06:00, read again before it"

disk 950 0 "0 ends" "5 50"
CLOCK=05:30:00 give
expect "0 " 0 "a step ended at 06:00 is the last, and the night ends well short"
expect_said "was ended at 06:00" "a step ended at 06:00 says so"
expect_said "the rest waits for the next night" "a night ended at 06:00 says when the rest runs"

disk 950 0 "0 killed" "5 50"
CLOCK=05:30:00 give
expect "0 " 0 "a step killed a minute past 06:00 is the last, and the night ends short"
expect_said "was killed after 06:00" "a step killed past 06:00 says so"

disk 950 0 "0 killed-by-day" "5 50"
give
expect "0 5 " 0 "a step killed before 06:00 is passed for the next"
expect_said "was killed, so the next step is tried" "a step killed before 06:00 says so"

disk 950 0 "0 1" "5 1" "10 1" "20 1" "30 1" "40 1" "50 ends"
CLOCK=05:30:00 give
expect "0 5 10 20 30 40 50 " 0 "a half-full step ended at 06:00 ends well short"
expect_said "the rest waits for the next night" \
  "a half-full step ended at 06:00 says the rest waits"
if grep -qF "needs files gone" "$work/out" "$work/err"; then
  echo "a half-full step ended at 06:00 said files must go, though the night was cut short"
  exit 1
fi

disk 950 0 "0 ends+50" "5 50"
CLOCK=05:30:00 give
expect "0 " 0 "a step ended at 06:00 that freed enough leaves enough"
expect_said "GiB is in no chunk now" "a step ended at 06:00 that freed enough says so"

disk 950 0 "0 50"
CLOCK=01:30:00 SHIFT=-3600 give
expect_deadlines "12600 " "a night the clocks go forward gives a step only the time until 06:00"

disk 950 0 "0 50"
CLOCK=01:30:00 SHIFT=3600 give
expect_deadlines "19800 " "a night the clocks go back gives a step the hour it gains"

disk 950 0 "0 1" "5 1" "10 1" "20 1" "30 1" "40 1" "50 killed-by-day"
give
expect "0 5 10 20 30 40 50 " 1 "a night whose half-full step is killed by day fails short"
expect_said "up to half full didn't finish" "a half-full step killed by day says it didn't finish"
if grep -qF "needs files gone" "$work/out" "$work/err"; then
  echo "a half-full step killed by day said files must go, though it didn't finish"
  exit 1
fi
if grep -qF "next step is tried" "$work/out" "$work/err"; then
  echo "the half-full step killed by day said a next step is tried, though it is the last"
  exit 1
fi

disk 950 0 "0 1" "5 1" "10 1" "20 1" "30 1" "40 1" "50 fails-full"
give
expect "0 5 10 20 30 40 50 " 0 "a night whose half-full step wants room ends well short"
expect_said "needs files gone" "a half-full step failing for want of room says files must go"
expect_said "No space left on device" "a step's failure is said as btrfs gave it"
if grep -qF "next step is tried" "$work/out" "$work/err"; then
  echo "the half-full step said a next step is tried, though it is the last"
  exit 1
fi

disk 950 0 "0 1" "5 fails" "10 fails" "20 fails" "30 fails" "40 fails" "50 fails"
give
expect "0 5 10 20 30 40 50 " 1 "a night whose half-full step fails but not for room fails"
expect_said "up to half full failed" "a half-full step failing but not for room says so"
if grep -qF "needs files gone" "$work/out" "$work/err"; then
  echo "a half-full step failing but not for room said files must go"
  exit 1
fi
if grep -qF "up to 50% full failed, so the next step" "$work/out" "$work/err"; then
  echo "the half-full step failing said a next step is tried, though it is the last"
  exit 1
fi

# Only the last step's kill is told: an earlier one's, passed for the
# next, leaves a half-full step that wants room saying files must go.
disk 950 0 "0 killed-by-day" "5 1" "10 1" "20 1" "30 1" "40 1" "50 fails-full"
give
expect "0 5 10 20 30 40 50 " 0 "a night whose first step is killed and last wants room ends well"
expect_said "needs files gone" "an early kill leaves a failing half-full step saying files must go"

disk 950 0 "0 1" "5 1" "10 1" "20 1" "30 1" "40 1" "50 killed"
CLOCK=05:30:00 give
expect "0 5 10 20 30 40 50 " 0 "a half-full step killed past 06:00 ends well short"
expect_said "the rest waits for the next night" \
  "a half-full step killed past 06:00 says the rest waits"
if grep -qF "needs files gone" "$work/out" "$work/err"; then
  echo "a half-full step killed past 06:00 said files must go, though the night was cut short"
  exit 1
fi

# Metadata chunks are packed only with enough in no chunk, and only
# while they hold empty more than half of what's in them and 8 GiB.
disk 950 50
metadata 33 22
give
expect "" 0 "metadata chunks holding empty half of what's in them are left alone"

disk 950 50
metadata 12 4
give
expect "" 0 "metadata chunks holding 8 GiB empty are left alone"

disk 950 50 "m10 6" "m25 15" "m40 5"
metadata 48 22
give
expect "m10 m25 " 0 "packing stops at the first step that leaves a quarter empty"
expect_said "26 GiB empty beside 22 GiB of metadata" "a night that packs says what it found"
expect_said "5 GiB is empty in metadata chunks now, after chunks up to 25% full" \
  "a night that packed enough says what's left"
expect_deadlines "10800 10800 " "each metadata step at 03:00 is given until 06:00"

disk 950 50 "m10 5" "m25 5"
metadata 13 4
give
expect "m10 " 0 "packing little metadata stops with 4 GiB empty"

disk 950 0 "0 50" "m10 20"
metadata 48 22
give
expect "0 " 0 "a night short of room in no chunk balances data and packs no metadata"

disk 950 50 "m10 20"
metadata 48 22
CLOCK=09:00:00 give
expect "" 0 "a start by day packs nothing"

disk 950 50 "m10 1"
metadata 48 22
give
expect "m10 m25 m40 m55 m70 " 0 "packing stops at chunks 70% full and ends well"
expect_said "which is as far as they're packed" \
  "a night whose steps packed too little says that's as far as it goes"

disk 950 50 "m10 fails" "m25 fails" "m40 21"
metadata 48 22
give
expect "m10 m25 m40 " 0 "a metadata step that fails is passed for the next"
expect_said "balancing metadata chunks up to 10% full failed, so the next step is tried" \
  "a metadata step that fails says the next is tried"

disk 950 50 "m10 fails" "m25 fails" "m40 fails" "m55 fails" "m70 fails"
metadata 48 22
give
expect "m10 m25 m40 m55 m70 " 1 "a night when every metadata step fails fails"
expect_said "no balance step finished, so metadata chunks still hold 26 GiB empty" \
  "a night when every metadata step fails says none finished"

disk 950 50 "m10 1" "m25 1" "m40 1" "m55 1" "m70 killed-by-day"
metadata 48 22
give
expect "m10 m25 m40 m55 m70 " 1 "a night whose last metadata step is killed by day fails"
expect_said "up to 70% full didn't finish" "a last metadata step killed by day says so"
if grep -qF "next step is tried" "$work/out" "$work/err"; then
  echo "the last metadata step said a next step is tried, though it is the last"
  exit 1
fi

disk 950 50 "m10 1" "m25 fails-full" "m40 1" "m55 1" "m70 fails-full"
metadata 48 22
give
expect "m10 m25 m40 m55 m70 " 1 "a night whose last metadata step wants room fails"
expect_said "No space left on device" "a metadata step's failure is said as btrfs gave it"

disk 950 50 "m10 ends" "m25 20"
metadata 48 22
CLOCK=05:30:00 give
expect "m10 " 0 "a metadata step ended at 06:00 is the last, and the night ends well"
expect_said "balancing metadata chunks up to 10% full was ended at 06:00" \
  "a metadata step ended at 06:00 says so"
expect_said "26 GiB empty in metadata chunks, so the rest waits for the next night" \
  "a night of packing ended at 06:00 says when the rest runs"
expect_deadlines "1800 " "a metadata step at 05:30 is given half an hour"

disk 950 50 "m10 ends+21" "m25 20"
metadata 48 22
CLOCK=05:30:00 give
expect "m10 " 0 "a metadata step ended at 06:00 that packed enough leaves enough"
expect_said "5 GiB is empty in metadata chunks now" \
  "a metadata step ended at 06:00 that packed enough says so"

disk 950 50 "m10 killed" "m25 20"
metadata 48 22
CLOCK=05:30:00 give
expect "m10 " 0 "a metadata step killed a minute past 06:00 is the last"
expect_said "was killed after 06:00" "a metadata step killed past 06:00 says so"

disk 950 50 "m10 1 06:00:00" "m25 20"
metadata 48 22
CLOCK=05:00:00 give
expect "m10 " 0 "a night of packing that reaches 06:00 between steps stops and ends well"

disk 950 50 "m10 20"
metadata 48 22
touch "$work/no-metadata"
give
expect "" 65 "usage that says nothing of metadata chunks packs nothing and fails"
expect_said "gave no metadata chunks' size" "usage with no metadata line says so"
