# shellcheck shell=bash # The check runs it with bash.
# Runs chunks-given-back.sh, the script named first, among the stand-ins
# of the file named second (chunks-given-back-stand-ins.sh), as
# chunks-given-back-check.sh does, for what it does under a fifth of
# the room wanted in no chunk: data chunks are balanced with someone at
# the machine, a chunk a step and a rest after each, until a GiB past
# that fifth is in no chunk, and what that gave is said; a wait whose
# room falls under the fifth ends for them, packing's too; an ask
# btrfs doesn't answer within a wait is said and waited through; and
# what the night says of the room is what it last read. It
# ends with who is taken to be at the machine where no account has a
# folder, and where a mark is a link.
set -euo pipefail

# What a night that ends under the floor says of the room it last read.
under="GiB was in no chunk when the night last read it, under the"

# The stand-ins are handed in by their store path; shellcheck reads
# them from here.
# shellcheck source=SCRIPTDIR/chunks-given-back-stand-ins.sh
source "$2" "$1"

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
expect_unsaid "so the night ends failed" \
  "a night that began under the floor and ended over it says nothing of failing"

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
# ends failed, saying the room it last read and the floor. A step of
# one chunk that left no more room ran out of none: someone's writes
# may have taken what it gave, so nothing is said of files.
disk 950 5 "0 2" "0 0"
someone 100000
give
expect "0 0 5 10 20 30 40 50 " 1 "with someone there a fullness that gives no more is passed"
expect_said_once "7.0 $under 10.0 GiB that can't wait, so the night ends failed: the disk is" \
  "a night that ends under the floor says the room, the floor and that it ends failed"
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
expect "0 0 5 10 20 30 40 50 " 1 "with someone there the half-full step may run out of chunks"
expect_said "7 GiB is in no chunk after chunks up to half full, so what's left needs files gone" \
  "a night left under the floor by full chunks says files must go"

# A step with someone there that 06:00 ends is followed by no rest, and
# one that fails for want of room is passed for the next as any is.
disk 950 5 "0 ends"
someone 100000
CLOCK=05:59:00 give
expect "0 " 1 "a step with someone there that 06:00 ends is the last"
expect_rests 0 "a step with someone there that 06:00 ends is followed by no rest"
expect_said_once "since under 10.0 GiB was in no chunk: 5.0 GiB then, 5.0 GiB now" \
  "a stretch that 06:00 ends in its first step says what it gave"

disk 950 5 "0 fails-full" "5 1xmost"
someone 100000
CLOCK=05:59:40 give
expect "0 5 " 1 "a step with someone there that fails for want of room is passed for the next"
expect_rests 2 "a step with someone there that failed is followed by a rest all the same"
expect_said "balancing data chunks up to 0% full failed for want of room, so the next step" \
  "a step with someone there that fails for want of room says so"

# Someone who comes as a whole step runs under the floor ends it, and
# the chunks don't wait for them to go: they are balanced one a step.
disk 950 5 "0 1xmost"
hold 100000
CLOCK=05:59:40 give
expect "0 0 0 " 1 "a step ended for someone who came under the floor is followed by paced ones"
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
expect "0 0 0 " 1 "room that falls under the floor as balancing waits is balanced for"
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
expect "0 0 0 " 1 "packing that waits with room fallen under the floor balances data chunks"
expect_limits "1 1 1 " "data chunks balanced in a wait of packing's move one a step"
expect_said "0 GiB of / is in no chunk, short of 50, so data chunks are balanced" \
  "packing that waits with room fallen under the floor says data chunks are balanced"

# So does a metadata step ended for someone who came, with the room
# under the floor by then: it isn't run again under their hands.
disk 950 50 "m10 21" "0 1xmost"
metadata 48 22
hold 100000
: >"$work/took"
CLOCK=05:59:00 give
expect "m10 0 0 0 0 0 0 " 1 "a metadata step ended for someone who took the room isn't run again"
expect_ended "m10 " "a metadata step under way as someone comes under the floor is ended"
expect_limits "4 1 1 1 1 1 1 " "the data steps after such a metadata step move a chunk each"

# A night that ends with under the floor in no chunk ends failed, with
# nobody at the machine as with someone, however it would have ended
# otherwise: by full chunks, by steps that gave no more, or by 06:00.
# One that ends at the floor ends well, having begun under it.
disk 950 7 "0 1" "50 1x0"
give
expect "0 5 10 20 30 40 50 " 1 "a night left under the floor by full chunks ends failed"
expect_said "9 GiB is in no chunk after chunks up to half full, so what's left needs files gone" \
  "a night left under the floor by full chunks says files must go all the same"
expect_said_once "9.0 $under 10.0 GiB that can't wait, so the night ends failed: the disk is" \
  "a night left under the floor by full chunks says the room and the floor"

disk 950 8 "0 1" "50 1x0"
give
expect "0 5 10 20 30 40 50 " 0 "a night that began under the floor and ended at it ends well"
expect_unsaid "$under" "a night that ended at the floor says nothing of being under it"

disk 950 9 "0 0xmost"
give
expect "0 5 10 20 30 40 50 " 1 "a night left under the floor by steps that gave no more ends failed"
expect_said_once "9.0 $under 10.0 GiB that can't wait" \
  "a night left under the floor by steps that gave no more says the room and the floor"

disk 950 4 "0 1 06:00:00"
CLOCK=05:00:00 give
expect "0 " 1 "a night 06:00 ends under the floor ends failed"
expect_said_once "5.0 $under 10.0 GiB that can't wait" \
  "a night 06:00 ends under the floor says the room and the floor"

# A small disk's floor is its own, said to a tenth of a GiB.
disk 25 0 "0 0xmost"
give
expect "0 5 10 20 30 40 50 " 1 "a small disk left under its floor ends failed"
expect_said_once "0.0 $under 0.5 GiB that can't wait" \
  "a small disk left under its floor says its own floor"

# One that fails by itself keeps its own failure and says the room
# too, and one whose usage can't be read keeps that exit.
disk 950 0 "0 fails" "5 fails" "10 fails" "20 fails" "30 fails" "40 fails" "50 fails"
give
expect "0 5 10 20 30 40 50 " 1 "a night that failed under the floor fails"
expect_said "no balance step finished" "a night that failed under the floor says its own failure"
expect_said_once "0.0 $under 10.0 GiB that can't wait" \
  "a night that failed under the floor says the room and the floor too"

# A start outside the night's hours reads no room, so says none.
disk 950 0 "0 50"
CLOCK=09:00:00 give
expect "" 0 "a start by day under the floor balances nothing and ends well"
expect_unsaid "$under" "a start by day says nothing of the room it never read"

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
