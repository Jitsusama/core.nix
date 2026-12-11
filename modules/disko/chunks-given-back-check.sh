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
expect_said "it's past 06:00 with 1 GiB in no chunk, so the rest waits for the next night" \
  "a night that reaches 06:00 between steps says the room as it just read it"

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
expect_unsaid "is at the machine" "a night nobody came to says nothing of anybody"

# One that something else kills as it runs dies of the signal, and bash
# drops a job that did from its table: how it ended is asked by number.
disk 950 0 "0 dies" "5 50"
give
expect "0 5 " 0 "a step something else kills as it runs is passed for the next"
expect_said "was killed, so the next step is tried" \
  "a step something else killed as it ran says it was killed"

# A night with nothing to balance asks for nowhere to keep a step's
# words, and one with a step to run and nowhere says so in its own.
disk 950 50
chmod 555 "$work/kept"
give
expect "" 0 "a night with nothing to balance needs nowhere to keep a step's words"

# The next two cases are an account's to try and not root's, which
# writes and looks where the mode says nobody may: the stand-ins refuse
# root for them.
disk 950 0 "0 50"
chmod 555 "$work/kept"
give
expect "" 1 "a night with nowhere to keep a step's words balances nothing and fails"
expect_said "what a step says can't be kept under $work/kept, so nothing is balanced" \
  "a night with nowhere to keep a step's words says so"

# An account's folder that can't be looked in may hold a mark. It
# stays so all night: the stand-in for sleep can take no mark from it.
# The night ends failed, since its unit is set up wrongly.
disk 950 20 "0 30"
echo 100000 >"$work/stays"
chmod 000 "$work/run/1000"
CLOCK=05:59:00 give
chmod 700 "$work/run/1000"
expect "" 1 "a folder that can't be looked in for a mark is taken for someone there"
expect_said_once "$work/run/1000/ can't be looked in for a mark, so someone is taken to be" \
  "a folder that can't be looked in for a mark is said once"
expect_said "someone was taken to be at the machine until 06:00 with 20 GiB in no chunk" \
  "a night that couldn't look in a folder says whom it waited for as taken to be there"
expect_said_once "so the night ends failed: its unit must see every account's folder" \
  "a night that couldn't look in a folder says why it ends failed"

# So does one that fails by itself, which says both: under the floor
# its steps run with whoever is taken to be there, and none finishes.
disk 950 5 "0 fails" "5 fails" "10 fails" "20 fails" "30 fails" "40 fails" "50 fails"
chmod 000 "$work/run/1000"
give
chmod 700 "$work/run/1000"
expect "0 5 10 20 30 40 50 " 1 "a night that couldn't look in a folder and failed fails"
expect_said "no balance step finished" \
  "a night that couldn't look in a folder and failed says its own failure"
expect_said_once "so the night ends failed: its unit must see every account's folder" \
  "a night that couldn't look in a folder and failed says the folder too"

# One left under the floor that would have ended well ends failed for
# the folder alone, by the trap's own exit, having said and kept the
# room it last read all the same.
disk 950 9 "0 0xmost"
echo 100000 >"$work/stays"
chmod 000 "$work/run/1000"
give
chmod 700 "$work/run/1000"
expect "0 5 10 20 30 40 50 " 1 "a night that couldn't look in a folder, left under the floor, fails"
expect_unsaid "no balance step finished" \
  "a night that couldn't look in a folder, left under the floor, failed for the folder alone"
expect_said_once "9.0 GiB was in no chunk when the night last read it, under the 10.0 GiB" \
  "a night that couldn't look in a folder, left under the floor, says the room it last read"
expect_kept '{"ended":864010870,"free":9663676416,"floor":10737418240}' \
  "a night that couldn't look in a folder, left under the floor, keeps the room it last read"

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

# A unit may name the empty room packing begins over and the room it
# packs down to, each a percentage of the metadata and GiB at the
# least, and a unit that names neither packs as the cases above do.
disk 950 50 "m10 20"
metadata 48 22
CHUNKS_GIVEN_BACK_PACKED_OVER="150 8" give
expect "" 0 "metadata chunks holding empty under the percentage their unit names are left alone"

disk 950 50 "m10 20"
metadata 48 22
CHUNKS_GIVEN_BACK_PACKED_OVER="50 26" give
expect "" 0 "metadata chunks holding empty the GiB their unit names are left alone"

disk 950 50 "m10 6" "m25 20"
metadata 33 22
CHUNKS_GIVEN_BACK_PACKED_OVER="40 6" give
expect "m10 " 0 "metadata chunks holding empty over what their unit names are packed"

disk 950 50 "m10 6" "m25 14" "m40 4" "m55 20"
metadata 48 22
CHUNKS_GIVEN_BACK_PACKED_TO="40 3" give
expect "m10 m25 " 0 "packing stops at the percentage its unit names, over its GiB"

disk 950 50 "m10 6" "m25 14" "m40 4"
metadata 48 22
CHUNKS_GIVEN_BACK_PACKED_TO="0 6" give
expect "m10 m25 " 0 "packing stops at the GiB its unit names, with no percentage"

# Packing that would stop at no less than it begins over, on a disk
# of any size, and numbers that aren't two whole ones, are refused
# before anything is read or balanced.
for named in "50 8|50 4" "50 8|25 8" "25 4|50 8" "50 8|60 4"; do
  disk 950 50 "m10 20"
  metadata 48 22
  CHUNKS_GIVEN_BACK_PACKED_OVER=${named%|*} CHUNKS_GIVEN_BACK_PACKED_TO=${named#*|} give
  expect "" 64 "packing over '${named%|*}' down to '${named#*|}' is refused"
  expect_said "packs down to less than it packs over, in both numbers" \
    "packing over '${named%|*}' down to '${named#*|}' says why it is refused"
done
for named in "half 8" "50" "50 8 2" "-50 8" "50 8.5" "50000 8" "50 1000000" "050 8" " "; do
  disk 950 50 "m10 20"
  metadata 48 22
  CHUNKS_GIVEN_BACK_PACKED_OVER=$named give
  expect "" 64 "packing over '$named' is refused"
  expect_said "packs by a percentage and GiB, two whole numbers each" \
    "packing over '$named' says what it is named by"
  CHUNKS_GIVEN_BACK_PACKED_TO=$named give
  expect "" 64 "packing down to '$named' is refused"
  expect_said "packs by a percentage and GiB, two whole numbers each" \
    "packing down to '$named' says what it is named by"
done
CHUNKS_GIVEN_BACK_PACKED_OVER="half 8" CLOCK=09:00:00 give
expect "" 64 "packing misnamed is refused by day too, where a unit's fault is seen at once"
expect_said 'OVER="50 8" CHUNKS_GIVEN_BACK_PACKED_TO="25 4" chunks-given-back /' \
  "packing misnamed says a command to try, with both as they are unnamed"

# A night that packs says what the device the disk is mounted from
# was written meanwhile, a GiB a step here, beside what the chunks
# take less, and a night that packs nothing says neither.
disk 950 50 "m10 6" "m25 15" "m40 5"
metadata 48 22
give
expect "m10 m25 " 0 "a night that packs and says its cost packs as any other"
expect_said "packing left metadata chunks taking 21.0 GiB less a copy, and the device" \
  "a night that packs says what the chunks take less"
expect_said "under / was written 2.0 GiB meanwhile, by the packing and by whatever else wrote" \
  "a night that packs says what the chunks take less and what its device was written"

disk 950 50 "m10 1"
metadata 48 22
give
expect_said "taking 1.0 GiB less a copy, and the device under / was written 5.0 GiB" \
  "a night that packs as far as it goes says what all five steps cost"

disk 950 50 "m10 fails" "m25 fails" "m40 fails" "m55 fails" "m70 fails"
metadata 48 22
give
expect_said "taking 0.0 GiB less a copy, and the device under / was written 5.0 GiB" \
  "a night whose every step fails says what they cost all the same"

disk 950 50
metadata 33 22
give
expect_unsaid "was written" "a night that packs nothing says nothing of what was written"

disk 950 0 "0 50" "m10 20"
metadata 48 22
give
expect_unsaid "was written" "a night that balances data alone says nothing of what was written"

# Packing that gives way to data chunks says its cost as it does,
# once, and not what the data steps wrote after.
disk 950 50 "m10 21" "0 50"
metadata 48 22
someone 1
: >"$work/takes"
give
expect "0 " 0 "packing that gives way to data chunks balances them"
expect_said "taking 0.0 GiB less a copy, and the device under / was written 0.0 GiB" \
  "packing that gives way to data chunks says what it cost by then"
said=$(grep -cF "was written" "$work/out") || true
if [ "$said" != 1 ]; then
  echo "packing that gave way to data chunks said its cost $said times, not once"
  cat "$work/out" "$work/err"
  exit 1
fi

# A device whose sectors can't be read, named by no line, no device
# at all or come again as the night packed, is said so, and the night
# packs the same.
for lost in stat-gone stat-garbled unnamed deviceless came-again; do
  disk 950 50 "m10 6" "m25 15"
  metadata 48 22
  case "$lost" in
  stat-gone) rm "$work/blocks/dm-3/stat" ;;
  stat-garbled) echo "9 0 72 3 5 0 many 7" >"$work/blocks/dm-3/stat" ;;
  unnamed) echo "33 29 8:2 / /home rw - ext4 /dev/sda2 rw" >"$work/mounts" ;;
  deviceless) echo "29 21 0:27 / / rw - tmpfs none rw" >"$work/mounts" ;;
  came-again) : >"$work/came-again" ;;
  esac
  give
  expect "m10 m25 " 0 "a night whose device's sectors are lost ($lost) packs the same"
  expect_said "was written while metadata chunks were packed couldn't be read from" \
    "a night whose device's sectors are lost ($lost) says so"
  expect_unsaid "GiB meanwhile" "a night whose device's sectors are lost ($lost) gives no figure"
done

# Nothing is balanced while someone is at the machine, with a fifth of
# the room wanted in no chunk at the least, and a step under way as they
# come is ended.
disk 950 20 "0 30"
someone 3
give
expect "0 " 0 "a step waits for someone at the machine to go"
expect_said "someone is at the machine, so balancing waits for them to go" \
  "a night that waits for someone to go says so"
expect_deadlines "10710 " "a step that waited three half minutes is given what's left until 06:00"

disk 950 20 "0 30"
someone 100000
CLOCK=05:59:00 give
expect "" 0 "a night someone is at the machine until 06:00 balances nothing and ends well"
expect_said "someone was at the machine until 06:00 with 20 GiB in no chunk" \
  "a night someone is at the machine until 06:00 says so"
expect_unsaid "balancing goes on" "a wait that 06:00 ended doesn't say balancing goes on"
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

disk 950 20 "0 30"
hold 2
give
expect "0 0 " 0 "a step under way as someone comes is run again once they have gone"
expect_ended "0 " "a step under way as someone comes to the machine is ended"
expect_said "balancing data chunks up to 0% full was ended as someone came to the machine" \
  "a step ended for someone who came says so"
expect_deadlines "10800 10740 " "a step run again is given what's left until 06:00"

disk 950 20 "0 30"
hold 100000
CLOCK=05:59:00 give
expect "0 " 0 "a step ended for someone who stays until 06:00 is the last"
expect_ended "0 " "a step under way as someone comes to stay is ended"
expect_said "someone was at the machine until 06:00 with 20 GiB in no chunk" \
  "a night someone came to and stayed until 06:00 says so"

# Waited for twice, before the first step and after it was ended.
disk 950 20 "0 1" "5 30"
someone 2
hold 2
give
expect "0 0 5 " 0 "a step ended is run again, and the steps after it follow"
expect_said_times 2 "someone is at the machine, so balancing waits for them to go" \
  "a night that waits twice says as each wait begins that it waits"
expect_said_times 2 "nobody is at the machine now, so balancing goes on" \
  "a night that waits twice says as each wait ends that balancing goes on"

disk 950 20 "0 comes+30" "5 30"
give
expect "0 " 0 "a step that finished as someone came finished"
expect_ended "0 " "a step finishing as someone comes is signalled all the same"
expect_said "50 GiB is in no chunk now" "a step that freed enough as someone came says so"
expect_unsaid "was ended as someone came" "a step that freed enough as someone came finished"
expect_unsaid "failed" "a step that freed enough as someone came finished"

disk 950 20 "0 comes+1" "5 30"
give
expect "0 5 " 0 "a step that finished short as someone came isn't run again"
expect_unsaid "was ended as someone came" "a step that finished short as someone came finished"
expect_unsaid "failed" "a step that finished short as someone came finished"

disk 950 20 "0 comes-fails" "5 30"
give
expect "0 5 " 0 "a step that failed by itself as someone came isn't run again"
expect_said "balancing data chunks up to 0% full failed, so the next step is tried" \
  "a step that failed by itself as someone came is said as failed"
expect_unsaid "was ended as someone came" "a step that failed as someone came failed by itself"

# A step that outlives the signal is killed a minute on, and is ended
# for someone who came all the same.
disk 950 20 "0 comes-killed"
CLOCK=05:59:00 give
expect "0 " 0 "a step killed a minute after someone came is the last of a night they stay"
expect_said "balancing data chunks up to 0% full was ended as someone came to the machine" \
  "a step killed a minute after someone came is said as ended for them"

# Ended, a step may have moved chunks enough already.
disk 950 20 "0 1"
hold 2 30
give
expect "0 " 0 "a step ended with enough freed isn't run again"
expect_ended "0 " "a step under way as someone comes is ended though it frees enough"
expect_said "50 GiB is in no chunk now, after chunks up to 0% full" \
  "a step ended with enough freed says what is in no chunk"

# Under the real timeout, the program the signal passes through: the
# step dies of the signal and timeout of the same after it, as on a
# machine.
disk 950 20 "0 30"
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
env -u JOURNAL_STREAM CHUNKS_GIVEN_BACK_STATE="$work/state" "${as_given[@]}" \
  >"$work/out" 2>"$work/err" &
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
kill -TERM "$script"
status=0
wait "$script" || status=$?
tries=0
until [ -s "$work/ended" ] || [ "$tries" -gt 1200 ]; do
  tries=$((tries + 1))
  "$real_sleep" 0.05
done
expect_ended "0 " "a script ended with a step under way ends the step"
expect_nothing_kept
# It ends by the signal still, under the floor as it is here, having
# said and kept the room it last read.
if [ "$status" -ne 143 ]; then
  echo "a script ended by a signal under the floor ended $status, not by the signal (143)"
  cat "$work/err"
  exit 1
fi
expect_said_once "0.0 GiB was in no chunk when the night last read it, under the 10.0 GiB" \
  "a script ended by a signal under the floor says the room it last read"
expect_kept '{"ended":864010800,"free":0,"floor":10737418240}' \
  "a script ended by a signal under the floor keeps the room it last read"

disk 950 20 "0 comes+1 05:59:00" "5 30"
give
expect "0 " 0 "a night someone comes to between steps, until 06:00, runs no step more"
expect_said "someone was at the machine until 06:00 with 21 GiB in no chunk" \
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

# Ended having packed enough, it isn't waited to be run again.
disk 950 50 "m10 21"
metadata 48 22
hold 100000 21
give
expect "m10 " 0 "a metadata step ended having packed enough is the last"
expect_said "5 GiB is empty in metadata chunks now, after chunks up to 10% full" \
  "a metadata step ended having packed enough says what is empty"
expect_unsaid "balancing waits" "a metadata step ended having packed enough waits for nobody"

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
disk 950 20 "0 30"
mkdir "$work/run/1001"
: >"$work/run/1001/someone-at-the-machine"
CLOCK=05:59:30 give
expect "" 0 "a mark of any account's says someone is at the machine"

# A step moves ten chunks at the most, and a fullness is gone over again
# while its step moved as many and left more in no chunk.
disk 950 0 "0 10xmost" "0 10xmost" "0 5x3" "5 50"
give
expect "0 0 0 5 " 0 "a fullness is gone over again while its step moves the most it may"
expect_limits "10 10 10 10 " "a data step moves ten chunks at the most"
expect_said "balancing data chunks up to 0% full moved 10 of them, leaving 10 GiB in no chunk" \
  "a step says the chunks it moved and what it left in no chunk"
expect_said "balancing data chunks up to 0% full moved 3 of them, leaving 25 GiB in no chunk" \
  "a step that moved fewer than it may says so as any does"

disk 950 0 "0 30xmost"
give
expect "0 0 " 0 "balancing stops within a step of enough, though the fullness holds more"

disk 950 0 "0 0xmost" "5 50"
give
expect "0 5 " 0 "a step that moved its most and left no more in no chunk is passed for the next"

# Words of btrfs's that give no count show no fullness run out of:
# each is gone over while it gives more room, and the night says once
# that it counts nothing, and nothing of files where it ends short.
disk 950 0 "0 10xunsaid" "0 10xunsaid" "0 0xunsaid" "5 50"
give
expect "0 0 0 5 " 0 "a fullness whose steps give no count is gone over while it gives more"
expect_said_once "btrfs said no count of the chunks it moved" \
  "a night whose steps give no count says so once"
expect_said "balancing data chunks up to 0% full finished, leaving 10 GiB in no chunk" \
  "a step that gives no count says none"

disk 950 0 "0 1" "50 1xunsaid" "50 0xunsaid"
give
expect "0 5 10 20 30 40 50 50 " 0 "a half-full step that gives no count ends the night well"
expect_said "2 GiB is in no chunk after a step of chunks up to half full that gave no count" \
  "a half-full step that gives no count says so, and that chunks as full may be left"
expect_unsaid "needs files gone" "a half-full step that gives no count says nothing of files"

# So does one that moved its most and left no more room: it ran out of
# no chunks, and only one that did shows the chunks left are fuller.
disk 950 0 "0 1" "50 0xmost"
give
expect "0 5 10 20 30 40 50 " 0 "a half-full step that moved its most for no room ends well"
expect_said "so chunks as full may be left for the next night" \
  "a half-full step that moved its most for no room says chunks as full may be left"
expect_unsaid "needs files gone" \
  "a half-full step that moved its most for no room says nothing of files"

# A metadata step moves the system chunks too, where they are emptier
# than its fullness, and counts them in what it says: one of the count
# is taken as theirs. So a step that says one more than its most moved
# its most of metadata chunks and is gone over again, and one that says
# its most ran out a chunk short and is passed for the next fullness.
disk 950 50 "m10 8xmost" "m10 8x3" "m25 5"
metadata 48 22
give
expect "m10 m10 m25 " 0 "a metadata step that says its most with a system chunk among them ran out"
expect_limits "4 4 4 " "a metadata step moves four chunks at the most"
expect_said "up to 10% full moved 5 chunks, counting any of the system's, leaving 18 GiB empty" \
  "a metadata step says the chunks btrfs counted and what it left empty"
expect_said "up to 10% full moved 4 chunks, counting any of the system's, leaving 10 GiB empty" \
  "a metadata step a chunk short of its most says what btrfs counted"

# System chunks as full as the step's fullness aren't balanced by it,
# nor counted: a step that says its most then moved its most of metadata
# chunks, and is gone over again. So where they are just as full as the
# fullness, which btrfs balances only chunks under, and where Btrfs
# says nothing of them, when a step is at worst gone over once more.
for beside in "8388608 4194304" "100 10" unsaid; do
  disk 950 50 "m10 8xmost" "m10 8x3" "m25 5"
  metadata 48 22
  read -r beside_held beside_filled <<<"$beside" || true
  system "$beside_held" "$beside_filled"
  give
  expect "m10 m10 m25 " 0 \
    "a metadata step that says its most with no system chunk moved ($beside) didn't run out"
  expect_said "up to 10% full moved 4 chunks, counting any of the system's, leaving 18 GiB empty" \
    "a metadata step with no system chunk moved ($beside) says the chunks btrfs counted"
done

disk 950 50 "m10 1" "m70 0xmost"
metadata 48 22
give
expect "m10 m25 m40 m55 m70 " 0 "a last metadata step that moved its most for nothing ends well"
expect_said "25 GiB is empty in metadata chunks after a step of chunks up to 70% full that moved" \
  "a last metadata step that moved its most for nothing says chunks as full may be left"
expect_unsaid "which is as far as they're packed" \
  "a last metadata step that moved its most for nothing doesn't say packing went as far as it goes"

disk 950 50 "m10 1" "m70 0xunsaid"
metadata 48 22
give
expect "m10 m25 m40 m55 m70 " 0 "a last metadata step that gives no count ends well"
expect_said "after a step of chunks up to 70% full that gave no count of the chunks it moved" \
  "a last metadata step that gives no count says so"

disk 950 50 "m10 0xmost" "m25 21"
metadata 48 22
give
expect "m10 m25 " 0 "a metadata step that moved its most and left no less empty is passed"
