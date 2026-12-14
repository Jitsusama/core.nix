# shellcheck shell=bash # The check runs it with bash.
# Runs chunks-given-back.sh, the script named first, among the stand-ins
# of the file named second (chunks-given-back-stand-ins.sh), as
# chunks-given-back-check.sh does, for what it does under a fifth of
# the room wanted in no chunk: data chunks are balanced with someone at
# the machine, a chunk a step and a rest after each, until a GiB past
# that fifth is in no chunk, and what that gave is said; a wait whose
# room falls under the fifth ends for them, packing's too; an ask
# btrfs doesn't answer within a wait is said and waited through; and
# what the night says of the room is what it last read. A night that
# ends under that fifth ends as it otherwise would, says the room and
# the fifth, and keeps them with when it ended in the folder its unit
# names, which a night that ends with the fifth or more removes and
# a start that read no room leaves. It ends with who is taken to be at
# the machine where no account has a folder, and where a mark is a
# link.
set -euo pipefail

# What a night that ends under the floor says of the room it last read.
under="GiB was in no chunk when the night last read it, under the"

# The stand-ins, and what a case expects of a run after them, are
# handed in by their store paths; shellcheck reads them from here.
# shellcheck source=SCRIPTDIR/chunks-given-back-stand-ins.sh
source "$2" "$1"
# shellcheck source=SCRIPTDIR/chunks-given-back-expects.sh
source "$3"

# Under a fifth of the room wanted, data chunks are balanced with
# someone there: a chunk a step, a rest after each, until a GiB past
# that fifth is in no chunk, and the rest waits for them to go.
disk 950 5 "0 1xmost"
someone 100000
CLOCK=05:50:00 give
expect "0 0 0 0 0 0 " 0 "under the floor, data chunks are balanced with someone there, past it"
expect_limits "1 1 1 1 1 1 " "a step with someone there moves one chunk"
expect_rests 6 "a step with someone there is followed by a rest"
expect_said_once \
  "someone is at the machine with 5.0 GiB in no chunk, under the 10.0 that can't wait" \
  "a night that balances with someone there says so as it begins"
expect_said_once "so data chunks are balanced a chunk at a time" \
  "a night that balances with someone there says so once, not at each step"
expect_said_once "since under 10.0 GiB was in no chunk: 5.0 GiB then, 11.0 GiB now" \
  "a night that balanced with someone there says what was in no chunk before and after"
expect_said "someone was at the machine until 06:00 with 11 GiB in no chunk" \
  "a GiB past the floor, the rest waits for someone to go"
expect_unsaid "when btrfs last said" "a wait whose asks btrfs answered says the room as it is"
expect_unsaid "$under" "a night that began under the floor and ended over it says no room short"
expect_kept "" "a night that began under the floor and ended over it keeps no word"

# Such a step isn't ended for whoever is there: they were as it began.
disk 950 9 "0 stays+2"
someone 100000
CLOCK=05:59:00 give
expect "0 " 0 "a step run with someone there runs to its end"
expect_ended "" "a step run with someone there isn't ended for them"

disk 950 10 "0 40"
someone 100000
CLOCK=05:59:00 give
expect "" 0 "at the floor, data chunks wait for someone to go"

disk 200 3 "0 1xmost"
someone 100000
CLOCK=05:59:00 give
expect "0 0 " 0 "a small disk's floor is a fifth of the tenth it wants in no chunk"
expect_said "since under 4.0 GiB was in no chunk: 3.0 GiB then, 5.0 GiB now" \
  "a small disk balanced with someone there says its own floor"

# A floor is said to a tenth of a GiB: in whole ones this one reads 0.
disk 25 0 "0 1xmost"
someone 100000
CLOCK=05:59:00 give
expect "0 0 " 0 "a disk of 25 GiB is balanced with someone there under half a GiB in no chunk"
expect_said "with 0.0 GiB in no chunk, under the 0.5 that can't wait" \
  "a floor under a GiB is said to a tenth of one"
expect_said "since under 0.5 GiB was in no chunk: 0.0 GiB then, 2.0 GiB now" \
  "a stretch under a floor under a GiB runs to a GiB past it"

# A fullness with no more to give is passed with someone there as with
# nobody, and a night that ends under the floor says what it gave, and
# the room it last read and the floor, ending as it otherwise would.
# A step of one chunk that left no more room ran out of none:
# someone's writes may have taken what it gave, so nothing is said of
# files.
disk 950 5 "0 2" "0 0"
someone 100000
give
expect "0 0 5 10 20 30 40 50 " 0 "with someone there a fullness that gives no more is passed"
expect_said_once "7.0 $under 10.0 GiB that can't wait: the disk is short of room in no chunk" \
  "a night that ends under the floor says the room and the floor"
expect_rests 8 "each step with someone there is followed by a rest"
expect_said "7 GiB is in no chunk after a step of chunks up to half full that moved as many" \
  "a night left under the floor by steps that gave no more says chunks may be left"
expect_unsaid "needs files gone" \
  "a night left under the floor by steps that gave no more says nothing of files"
expect_said_once "since under 10.0 GiB was in no chunk: 5.0 GiB then, 7.0 GiB now" \
  "a night that ends under the floor says what was in no chunk before and after"

disk 950 5 "0 2" "0 0" "50 0x0"
someone 100000
give
expect "0 0 5 10 20 30 40 50 " 0 "with someone there the half-full step may run out of chunks"
expect_said "7 GiB is in no chunk after chunks up to half full, so what's left needs files gone" \
  "a night left under the floor by full chunks says files must go"

# A step with someone there that 06:00 ends is followed by no rest, and
# one that fails for want of room is passed for the next as any is.
disk 950 5 "0 ends"
someone 100000
CLOCK=05:59:00 give
expect "0 " 0 "a step with someone there that 06:00 ends is the last"
expect_rests 0 "a step with someone there that 06:00 ends is followed by no rest"
expect_said_once "since under 10.0 GiB was in no chunk: 5.0 GiB then, 5.0 GiB now" \
  "a stretch that 06:00 ends in its first step says what it gave"

disk 950 5 "0 fails-full" "5 1xmost"
someone 100000
CLOCK=05:59:40 give
expect "0 5 " 0 "a step with someone there that fails for want of room is passed for the next"
expect_rests 2 "a step with someone there that failed is followed by a rest all the same"
expect_said "balancing data chunks up to 0% full failed for want of room, so the next step" \
  "a step with someone there that fails for want of room says so"

# Someone who comes as a whole step runs under the floor ends it, and
# the chunks don't wait for them to go: they are balanced one a step.
disk 950 5 "0 1xmost"
hold 100000
CLOCK=05:59:40 give
expect "0 0 0 " 0 "a step ended for someone who came under the floor is followed by paced ones"
expect_ended "0 " "a whole step under way as someone comes under the floor is ended"
expect_limits "10 1 1 " "the steps after someone came under the floor move a chunk each"
expect_said_once "since under 10.0 GiB was in no chunk: 5.0 GiB then, 7.0 GiB now" \
  "a stretch begun by someone who came says what it gave"

# Someone who goes leaves the rest to whole steps.
disk 950 5 "0 1xmost" "0 44xmost"
someone 100000
goes
give
expect "0 0 " 0 "once someone has gone, balancing goes on as with nobody there"
expect_limits "1 10 " "a step after someone has gone moves ten chunks at the most"
expect_rests 1 "a step after someone has gone is followed by no rest"
expect_said_once "since under 10.0 GiB was in no chunk: 5.0 GiB then, 6.0 GiB now" \
  "what balancing with someone there gave is said as they go"

# Someone's writes as balancing waits for them can take the room under
# the floor: it is read at each ask.
disk 950 20 "0 1xmost"
someone 100000
: >"$work/takes"
CLOCK=05:59:00 give
expect "0 0 0 " 0 "room that falls under the floor as balancing waits is balanced for"
expect_said_once "since under 10.0 GiB was in no chunk: 0.0 GiB then, 3.0 GiB now" \
  "a night 06:00 ends under the floor says what was in no chunk before and after"

# What such balancing gave is said a GiB past the floor, not kept for
# the night's end: room taken under the floor again is another stretch,
# said with its own figures.
disk 950 5 "0 6xmost"
someone 100000
: >"$work/takes"
CLOCK=05:59:00 give
expect "0 0 0 " 0 "room taken under the floor again is balanced for again"
expect_said_once "since under 10.0 GiB was in no chunk: 5.0 GiB then, 11.0 GiB now" \
  "balancing that passed the floor with someone there says what it gave then"
expect_said_once "since under 10.0 GiB was in no chunk: 0.0 GiB then, 12.0 GiB now" \
  "a second stretch under the floor says its own figures"

# A stretch is over at any reading a GiB past the floor, an ask's in a
# wait as a step's: it is said then, and room that falls back short of
# that GiB, and not under the floor, waits for them to go.
disk 950 5 "0 5"
someone 100000
echo $((gib * 23 / 2)) >"$work/frees"
echo $((gib * 21 / 2)) >"$work/takes"
CLOCK=05:58:00 give
expect "0 " 0 "room a wait finds a GiB past the floor, then short of it, isn't balanced for"
expect_said_once "since under 10.0 GiB was in no chunk: 5.0 GiB then, 11.5 GiB now" \
  "a stretch a wait finds a GiB past the floor is said as it is found"
expect_said "someone was at the machine until 06:00 with 10 GiB in no chunk" \
  "a wait after a stretch reads the room as any does"

# An ask btrfs doesn't answer as balancing waits is said once, and the
# room is taken as it was: the night goes on waiting, and ends well,
# saying the room as last read. So where btrfs fails with nothing said.
for garbles in "" fails; do
  disk 950 20 "0 30"
  someone 100000
  printf '%s' "$garbles" >"$work/garbles"
  CLOCK=05:58:30 give
  expect "" 0 "usage that can't be read as balancing waits doesn't end the night"
  expect_said_once "gave no Device unallocated in bytes as balancing waited" \
    "usage that can't be read as balancing waits is said once"
  expect_said "until 06:00 with 20 GiB in no chunk when btrfs last said, so the rest waits" \
    "a wait whose asks btrfs didn't answer says the room as it was last read"
done

# One ask unanswered and the next answered leaves the room as it is.
disk 950 20 "0 30"
someone 100000
echo once >"$work/garbles"
CLOCK=05:58:00 give
expect "" 0 "one ask btrfs doesn't answer as balancing waits doesn't end the night"
expect_said_once "gave no Device unallocated in bytes as balancing waited" \
  "one ask btrfs doesn't answer as balancing waits is said"
expect_said "someone was at the machine until 06:00 with 20 GiB in no chunk, so the rest waits" \
  "a wait whose last ask btrfs answered says the room as it is"

# A reading btrfs doesn't give after a step ends the night as any such
# reading does, and what the stretch gave is said as it was last read.
disk 950 5 "0 1"
someone 100000
: >"$work/step-garbles"
give
expect "0 " 65 "usage that can't be read after a step with someone there ends the night"
expect_said_once "since under 10.0 GiB was in no chunk: 5.0 GiB then, 5.0 GiB now" \
  "a stretch ended by usage that can't be read says the room as it was last read"
expect_said_once "5.0 $under 10.0 GiB that can't wait" \
  "a night ended under the floor by usage that can't be read says the room it last read"

# Metadata chunks wait for nobody whatever is in no chunk: with room
# that falls under the floor as they wait, data chunks are balanced.
disk 950 50 "m10 21" "0 1xmost"
metadata 48 22
someone 100000
: >"$work/takes"
CLOCK=05:59:00 give
expect "0 0 0 " 0 "packing that waits with room fallen under the floor balances data chunks"
expect_limits "1 1 1 " "data chunks balanced in a wait of packing's move one a step"
expect_said "0 GiB of / is in no chunk, short of 50, so data chunks are balanced" \
  "packing that waits with room fallen under the floor says data chunks are balanced"
expect_unsaid "was written" "packing that gives way under the floor before a step says no cost"

# So does a metadata step ended for someone who came, with the room
# under the floor by then: it isn't run again under their hands.
disk 950 50 "m10 21" "0 1xmost"
metadata 48 22
hold 100000
: >"$work/took"
CLOCK=05:59:00 give
expect "m10 0 0 0 0 0 0 " 0 "a metadata step ended for someone who took the room isn't run again"
expect_ended "m10 " "a metadata step under way as someone comes under the floor is ended"
expect_limits "4 1 1 1 1 1 1 " "the data steps after such a metadata step move a chunk each"
expect_said_once "taking 0.0 GiB less a copy, and the device under / was written 1.0 GiB" \
  "a metadata step ended for someone who took the room is the cost packing says, once"

# A night that ends with under the floor in no chunk ends as it would
# otherwise, with nobody at the machine as with someone: by full
# chunks, by steps that gave no more, or by 06:00. It says the room it
# last read and the floor, on standard error and once, and keeps them
# in the folder its unit names, which it makes, with the second it
# ended.
disk 950 7 "0 1" "50 1x0"
give
expect "0 5 10 20 30 40 50 " 0 "a night left under the floor by full chunks ends well"
expect_said "9 GiB is in no chunk after chunks up to half full, so what's left needs files gone" \
  "a night left under the floor by full chunks says files must go all the same"
expect_said_once "9.0 $under 10.0 GiB that can't wait: the disk is short of room in no chunk" \
  "a night left under the floor by full chunks says the room and the floor"
if ! grep -qF "$under" "$work/err" || grep -qF "$under" "$work/out"; then
  echo "a night left under the floor didn't say so on standard error, or said so beside it"
  exit 1
fi
expect_unsaid "<3>" "a night no journal hears opens no line with a priority"
short='{"ended":864010800,"free":9663676416,"floor":10737418240}'
expect_kept "$short" "a night left under the floor keeps when it ended, the room and the floor"

# The word stays through a start that read no room: one outside the
# night's hours, and one whose usage couldn't be read.
KEPT=1 disk 950 0 "0 50"
CLOCK=09:00:00 give
expect "" 0 "a start by day under the floor balances nothing and ends well"
expect_unsaid "$under" "a start by day says nothing of the room it never read"
expect_kept "$short" "a start by day leaves the word of the night before"

KEPT=1 disk 950 20 "0 30"
: >"$work/garbled"
give
expect "" 65 "a night whose usage can't be read balances nothing"
expect_kept "$short" "a night that read no room leaves the word of the night before"

# A later night that ends short says its own, in the first one's place.
KEPT=1 disk 950 4 "0 1 06:00:00"
CLOCK=05:00:00 give
expect "0 " 0 "a night 06:00 ends under the floor ends well"
expect_said_once "5.0 $under 10.0 GiB that can't wait" \
  "a night 06:00 ends under the floor says the room and the floor"
expect_kept '{"ended":864021600,"free":5368709120,"floor":10737418240}' \
  "a later night left under the floor keeps its own word in the earlier one's place"

# A word that may not be written over is replaced all the same: the
# night's own is written beside it and takes its name.
chmod 444 "$work/state/short"
KEPT=1 disk 950 9 "0 0xmost"
give
expect_kept '{"ended":864010800,"free":9663676416,"floor":10737418240}' \
  "a later night's word takes the place of one that may not be written over"

# A night that can't read the second it ended keeps the room all the
# same, with no second.
disk 950 9 "0 0xmost"
: >"$work/clockless"
give
expect "0 5 10 20 30 40 50 " 0 "a night that can't read the second it ended ends as it would"
expect_kept '{"ended":0,"free":9663676416,"floor":10737418240}' \
  "a night that can't read the second it ended keeps the room with no second"

# Nor is a second read as words kept as one.
disk 950 9 "0 0xmost"
echo soon >"$work/clockless"
give
expect "0 5 10 20 30 40 50 " 0 "a night told its second in words ends as it would"
expect_kept '{"ended":0,"free":9663676416,"floor":10737418240}' \
  "a night told its second in words keeps the room with no second"

# And one that ends with the floor or more removes it: having begun
# under the floor, or with enough in no chunk from the start.
KEPT=1 disk 950 8 "0 1" "50 1x0"
give
expect "0 5 10 20 30 40 50 " 0 "a night that began under the floor and ended at it ends well"
expect_unsaid "$under" "a night that ended at the floor says nothing of being under it"
expect_kept "" "a night that ended at the floor removes the word of the night before"

disk 950 0 "0 0xmost"
give
expect_kept '{"ended":864010800,"free":0,"floor":10737418240}' \
  "a night left with nothing in no chunk keeps its word"
KEPT=1 disk 950 50
give
expect "" 0 "a disk with enough in no chunk is left alone"
expect_kept "" "a night with enough in no chunk removes the word of the night before"

# So does one that last read enough and then couldn't read: packing's
# reading after a wait, which btrfs didn't give, ends the night with the
# room as it was last read, and not with none read.
disk 950 0 "0 0xmost"
give
KEPT=1 disk 950 50 "m10 21"
metadata 48 22
someone 2
printf fails >"$work/garbles"
give
expect "" 65 "packing whose reading after a wait btrfs didn't give ends the night"
expect_kept "" "a night that last read enough, and then couldn't read, removes the earlier word"

# A reading after a step that btrfs didn't give ends the night the
# same way, with nobody come: a room that can't be read is never
# taken for enough to pack on with.
disk 950 0 "0 0xmost"
give
KEPT=1 disk 950 60 "m10 1"
metadata 48 22
: >"$work/step-hides-room"
give
expect "m10 " 65 "packing whose reading after a step btrfs didn't give ends the night"
expect_said "gave no Device unallocated in bytes, so nothing is balanced" \
  "packing whose reading after a step btrfs didn't give says what it wasn't given"
expect_kept "" "a night that read enough, and then couldn't read after a step, removes the word"

# A reading after a step may be the night's first under the floor,
# with nobody come: the night goes to the data chunks, and left
# there by full chunks it keeps the word of the room that step left.
disk 950 50 "m10 -21"
metadata 48 22
: >"$work/hands-back"
give
expect "m10 0 5 10 20 30 40 50 " 0 \
  "a step that leaves under the floor sends the night to the data chunks, which end it"
expect_said_once "8.0 $under 10.0 GiB that can't wait: the disk is short of room in no chunk" \
  "a night a step left under the floor says the room and the floor"
expect_kept '{"ended":864010800,"free":8589934592,"floor":10737418240}' \
  "a night a step left under the floor keeps the room that step left"

disk 950 9 "0 0xmost"
give
expect "0 5 10 20 30 40 50 " 0 "a night left under the floor by steps that gave no more ends well"
expect_said_once "9.0 $under 10.0 GiB that can't wait" \
  "a night left under the floor by steps that gave no more says the room and the floor"

# The room is said to a tenth of a GiB, rounded down, and kept whole.
disk 950 7 "0 0xmost"
echo $((7 * gib + gib * 3 / 4)) >"$work/free"
give
expect_said_once "7.7 $under 10.0 GiB that can't wait" \
  "a night left under the floor says the room to a tenth of a GiB, rounded down"
expect_kept '{"ended":864010800,"free":8321499136,"floor":10737418240}' \
  "a night left under the floor keeps the room in bytes"

# A small disk's floor is its own, said to a tenth of a GiB.
disk 25 0 "0 0xmost"
give
expect "0 5 10 20 30 40 50 " 0 "a small disk left under its floor ends well"
expect_said_once "0.0 $under 0.5 GiB that can't wait" \
  "a small disk left under its floor says its own floor"
expect_kept '{"ended":864010800,"free":0,"floor":536870912}' \
  "a small disk left under its floor keeps its own floor"

# One that fails by itself keeps its own failure, and says and keeps
# the room too.
disk 950 0 "0 fails" "5 fails" "10 fails" "20 fails" "30 fails" "40 fails" "50 fails"
give
expect "0 5 10 20 30 40 50 " 1 "a night that failed under the floor fails"
expect_said "no balance step finished" "a night that failed under the floor says its own failure"
expect_said_once "0.0 $under 10.0 GiB that can't wait" \
  "a night that failed under the floor says the room and the floor too"
expect_kept '{"ended":864010800,"free":0,"floor":10737418240}' \
  "a night that failed under the floor keeps the room and the floor too"

# Where its standard error is the journal's own stream, the line opens
# with the priority of an error, which systemd takes off as it files
# the line; where it is told of a journal's stream that isn't its own,
# as by hand from a unit's terminal, it opens with none.
whole="9.0 $under 10.0 GiB that can't wait: the disk is short of room in no chunk"
disk 950 9 "0 0xmost"
JOURNAL=own give
if ! grep -qxF "<3>$whole" "$work/err"; then
  echo "a night left under the floor didn't open the line with an error's priority" \
    "where its standard error is the journal's"
  cat "$work/err"
  exit 1
fi
expect_said_times 1 "<3>" "a night left under the floor gives a priority to that line alone"

disk 950 9 "0 0xmost"
JOURNAL=8:1 give
expect_said_once "$whole" "a night told of a stream that isn't its own says the room"
expect_unsaid "<3>" "a night told of a stream that isn't its own opens no line with a priority"

# Nor where it is told of none and its standard error can't be looked
# at: nothing read is no stream named.
disk 950 9 "0 0xmost"
: >"$work/streamless"
give
expect_said_once "$whole" "a night whose standard error can't be looked at says the room"
expect_unsaid "<3>" "a night whose standard error can't be looked at opens no line with a priority"

# Run by hand it is named no folder, and says the room all the same.
disk 950 9 "0 0xmost"
STATELESS=1 give
expect "0 5 10 20 30 40 50 " 0 "a night by hand left under the floor ends well"
expect_said_once "$whole" "a night by hand left under the floor says the room and the floor"
expect_kept "" "a night by hand keeps no word"
expect_unsaid "kept in" "a night by hand looks for no folder to keep its word in"

# A folder that takes no file is said, at the priority the word has,
# and changes nothing else. So is one that can't be made, and a word
# that can't take its name, which leaves nothing half written beside.
lost="that couldn't be kept in $work/state/short, so only these words hold it"
disk 950 9 "0 0xmost"
mkdir "$work/state"
chmod 555 "$work/state"
JOURNAL=own give
chmod 755 "$work/state"
expect "0 5 10 20 30 40 50 " 0 "a night whose word can't be kept ends as it otherwise would"
if ! grep -qxF "<3>$lost" "$work/err"; then
  echo "a night whose word can't be kept didn't say so at an error's priority"
  cat "$work/err"
  exit 1
fi
expect_said_once "$whole" "a night whose word can't be kept says the room all the same"
expect_kept "" "a night whose word can't be kept leaves nothing half written"

disk 950 9 "0 0xmost"
: >"$work/state"
give
expect "0 5 10 20 30 40 50 " 0 "a night whose folder can't be made ends as it otherwise would"
expect_said_once "$lost" "a night whose folder can't be made says its word couldn't be kept"
rm "$work/state"

disk 950 9 "0 0xmost"
mkdir -p "$work/state/short"
give
expect "0 5 10 20 30 40 50 " 0 "a night whose word can't take its name ends as it otherwise would"
expect_said_once "$lost" "a night whose word can't take its name says it couldn't be kept"
beside=$(ls -A "$work/state" "$work/state/short")
if [ "$beside" != "$work/state:
short

$work/state/short:" ]; then
  echo "a night whose word can't take its name left it half written: $beside"
  exit 1
fi
rmdir "$work/state/short"

disk 950 9 "0 0xmost"
give
chmod 555 "$work/state"
KEPT=1 disk 950 50
JOURNAL=own give
chmod 755 "$work/state"
expect "" 0 "a night whose earlier word can't be removed ends as it otherwise would"
if ! grep -qxF "<3>the word of an earlier night couldn't be removed from $work/state/short" \
  "$work/err"; then
  echo "a night whose earlier word can't be removed didn't say so at an error's priority"
  cat "$work/err"
  exit 1
fi

# A night whose words nothing takes keeps its word and ends as it
# otherwise would: the word is kept before it is said, and nothing the
# night says as it ends can fail it.
disk 950 9 "0 0xmost"
echo 03:00:00 >"$work/clock"
echo 0 >"$work/shift"
status=0
env -u JOURNAL_STREAM CHUNKS_GIVEN_BACK_STATE="$work/state" "${as_given[@]}" \
  >"$work/out" 2>&- || status=$?
: >"$work/err"
if [ "$status" -ne 0 ]; then
  echo "a night left under the floor whose words nothing takes ended $status, not well"
  cat "$work/out"
  exit 1
fi
expect_kept '{"ended":864010800,"free":9663676416,"floor":10737418240}' \
  "a night left under the floor whose words nothing takes keeps its word"

# A machine with no account's folder has nobody at it, and a mark that
# is a link is a mark, whatever it points at.
disk 950 0 "0 50"
rmdir "$work/run/1000"
give
expect "0 " 0 "a machine with no account's folder has nobody at it"
expect_unsaid "is at the machine" "a machine with no account's folder says nothing of anybody"

disk 950 20 "0 30"
ln -s /nowhere "$work/run/1000/someone-at-the-machine"
CLOCK=05:59:30 give
expect "" 0 "a mark that is a link to nothing says someone is at the machine"
