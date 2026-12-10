# shellcheck shell=bash # The check runs it with bash.
# Runs chunks-given-back.sh, the script named first, among the stand-ins
# of the file named second (chunks-given-back-stand-ins.sh). It
# balances only from 01:00 to 06:00 and while short, ends a step at
# 06:00, stops at the first step that frees enough, goes past a step that
# fails or is killed by day, stops at half-full chunks, ends well when
# left short only by full chunks or 06:00, saying which, and fails when no
# step finished, the half-full one was killed by day or failed for anything
# but room, or it can't read the usage. With enough in no chunk it packs
# metadata chunks holding empty more than half of what's in them and more
# than 8 GiB, until a quarter of it, 4 GiB at least, is empty or the
# chunks left are 70% full, ending and failing as the data steps do.
# It starts no step while someone is at the machine, asking each half
# minute until they go or 06:00 comes; and a step under way as someone
# comes is ended and run again once they have gone. One case runs its
# step under the real timeout, the program the signal passes through on
# a machine, and one ends the script itself with a step under way.
set -euo pipefail

# The stand-ins are handed in by their store path; shellcheck reads
# them from here.
# shellcheck source=SCRIPTDIR/chunks-given-back-stand-ins.sh
source "$2" "$1"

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

# Nothing is balanced while someone is at the machine, and a step under
# way as they come is ended.
disk 950 0 "0 50"
someone 3
give
expect "0 " 0 "a step waits for someone at the machine to go"
expect_said "someone is at the machine, so balancing waits for them to go" \
  "a night that waits for someone to go says so"
expect_deadlines "10710 " "a step that waited three half minutes is given what's left until 06:00"

disk 950 0 "0 50"
someone 100000
CLOCK=05:59:00 give
expect "" 0 "a night someone is at the machine until 06:00 balances nothing and ends well"
expect_said "someone was at the machine until 06:00 with 0 GiB in no chunk" \
  "a night someone is at the machine until 06:00 says so"
expect_said "the rest waits for the next night" \
  "a night someone is at the machine until 06:00 says when the rest runs"

disk 950 50
someone 100000
give
expect "" 0 "a disk with enough in no chunk waits for nobody"
if grep -qF "someone" "$work/out" "$work/err"; then
  echo "a night with nothing to balance said it waited for someone to go"
  exit 1
fi

disk 950 0 "0 50"
hold 2
give
expect "0 0 " 0 "a step under way as someone comes is run again once they have gone"
expect_ended "0 " "a step under way as someone comes to the machine is ended"
expect_said "balancing data chunks up to 0% full was ended as someone came to the machine" \
  "a step ended for someone who came says so"
expect_deadlines "10800 10740 " "a step run again is given what's left until 06:00"

disk 950 0 "0 50"
hold 100000
CLOCK=05:59:00 give
expect "0 " 0 "a step ended for someone who stays until 06:00 is the last"
expect_ended "0 " "a step under way as someone comes to stay is ended"
expect_said "someone was at the machine until 06:00 with 0 GiB in no chunk" \
  "a night someone came to and stayed until 06:00 says so"

# Waited for twice, before the first step and after it was ended.
disk 950 0 "0 1" "5 50"
someone 2
hold 2
give
expect "0 0 5 " 0 "a step ended is run again, and the steps after it follow"
expect_said_once "someone is at the machine, so balancing waits for them to go" \
  "a night that waits twice says that it waits once"

disk 950 0 "0 comes+50" "5 50"
give
expect "0 " 0 "a step that finished as someone came finished"
expect_ended "0 " "a step finishing as someone comes is signalled all the same"
expect_said "50 GiB is in no chunk now" "a step that freed enough as someone came says so"
expect_unsaid "was ended as someone came" "a step that freed enough as someone came finished"
expect_unsaid "failed" "a step that freed enough as someone came finished"

disk 950 0 "0 comes+1" "5 50"
give
expect "0 5 " 0 "a step that finished short as someone came isn't run again"
expect_unsaid "was ended as someone came" "a step that finished short as someone came finished"
expect_unsaid "failed" "a step that finished short as someone came finished"

disk 950 0 "0 comes-fails" "5 50"
give
expect "0 5 " 0 "a step that failed by itself as someone came isn't run again"
expect_said "balancing data chunks up to 0% full failed, so the next step is tried" \
  "a step that failed by itself as someone came is said as failed"
expect_unsaid "was ended as someone came" "a step that failed as someone came failed by itself"

# A step that outlives the signal is killed a minute on, and is ended
# for someone who came all the same.
disk 950 0 "0 comes-killed"
CLOCK=05:59:00 give
expect "0 " 0 "a step killed a minute after someone came is the last of a night they stay"
expect_said "balancing data chunks up to 0% full was ended as someone came to the machine" \
  "a step killed a minute after someone came is said as ended for them"

# Ended, a step may have moved chunks enough already.
disk 950 0 "0 1"
hold 2 50
give
expect "0 " 0 "a step ended with enough freed isn't run again"
expect_ended "0 " "a step under way as someone comes is ended though it frees enough"
expect_said "50 GiB is in no chunk now, after chunks up to 0% full" \
  "a step ended with enough freed says what is in no chunk"

# Under the real timeout, the program the signal passes through.
disk 950 0 "0 50"
hold 2
: >"$work/real-timeout"
give
expect "0 0 " 0 "a step under the real timeout is ended as someone comes, and run again"
expect_ended "0 " "the script's signal reaches a step through timeout"
expect_said "balancing data chunks up to 0% full was ended as someone came to the machine" \
  "a step ended through timeout says so"

# The script ended with a step under way, as a hand at its terminal
# ends it. Both waits ask twenty times a second, a minute at most: the
# step's start and its noted end each come in their own time.
disk 950 0 "0 lasts"
echo 03:00:00 >"$work/clock"
echo 0 >"$work/shift"
"${as_given[@]}" >"$work/out" 2>"$work/err" &
script=$!
tries=0
until [ -e "$work/begun" ]; do
  tries=$((tries + 1))
  if [ "$tries" -gt 1200 ]; then
    echo "a step the script was to be ended under never began"
    exit 1
  fi
  "$real_sleep" 0.05
done
# As it runs, the step's words are kept where memory holds them, and
# not where a temporary file falls on the disk.
kept=$(ls -A "$work/kept")
fallen=$(ls -A "$work/tmp")
if [ -z "$kept" ] || [ -n "$fallen" ]; then
  echo "a step's words are kept under the runtime folder, but it held '$kept'" \
    "and a temporary file fell on the disk as '$fallen'"
  exit 1
fi
kill -TERM "$script"
wait "$script" || true
tries=0
until [ -s "$work/ended" ] || [ "$tries" -gt 1200 ]; do
  tries=$((tries + 1))
  "$real_sleep" 0.05
done
expect_ended "0 " "a script ended with a step under way ends the step"
expect_nothing_kept

disk 950 0 "0 comes+1 05:59:00" "5 50"
give
expect "0 " 0 "a night someone comes to between steps, until 06:00, runs no step more"
expect_said "someone was at the machine until 06:00 with 1 GiB in no chunk" \
  "a night someone came to between steps and stayed says so"

disk 950 50 "m10 21"
metadata 48 22
someone 2
give
expect "m10 " 0 "packing waits for someone at the machine to go"
expect_deadlines "10740 " "a metadata step that waited is given what's left until 06:00"

disk 950 50 "m10 21"
metadata 48 22
hold 1
give
expect "m10 m10 " 0 "a metadata step under way as someone comes is run again once they go"
expect_ended "m10 " "a metadata step under way as someone comes to the machine is ended"
expect_said "balancing metadata chunks up to 10% full was ended as someone came to the machine" \
  "a metadata step ended for someone who came says so"

# A wait is hours of someone's writes: what is in no chunk is read
# again after it, and short, data chunks are balanced.
disk 950 50 "m10 21" "0 50"
metadata 48 22
someone 2
: >"$work/takes"
give
expect "0 " 0 "packing that waited goes on only with enough still in no chunk"
expect_said "0 GiB of / is in no chunk, short of 50, so data chunks are balanced" \
  "a wait that left too little in no chunk says data chunks are balanced"

disk 950 50 "m10 21"
metadata 48 22
someone 100000
CLOCK=05:59:30 give
expect "" 0 "a night of packing someone is at the machine until 06:00 packs nothing"
expect_said "someone was at the machine until 06:00 with 26 GiB empty in metadata chunks" \
  "a night of packing someone is at the machine until 06:00 says so"

# A second account's mark says someone is there as the first's does.
disk 950 0 "0 50"
mkdir "$work/run/1001"
: >"$work/run/1001/someone-at-the-machine"
CLOCK=05:59:30 give
expect "" 0 "a mark of any account's says someone is at the machine"
