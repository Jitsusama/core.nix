# shellcheck shell=bash # The check runs it with bash.
# Runs chunks-given-back.sh, the script named first, among the stand-ins
# of the file named second (chunks-given-back-stand-ins.sh), as
# chunks-given-back-check.sh does, for the room in no chunk a unit
# may name under which a night packs the metadata chunks over 40%
# full too: which way a night goes by it and what it says of that,
# by which reading it is judged and when no more, what a reading
# under what packing wants does, and how a night that stops at 40%
# ends and fails. What isn't such a room is refused in
# chunks-given-back-packing-check.sh, beside packing's other names.
set -euo pipefail

# The stand-ins, and what a case expects of a run after them, are
# handed in by their store paths; shellcheck reads them from here.
# shellcheck source=SCRIPTDIR/chunks-given-back-stand-ins.sh
source "$2" "$1"
# shellcheck source=SCRIPTDIR/chunks-given-back-expects.sh
source "$3"

# A unit may name the GiB in no chunk under which the fuller metadata
# chunks are packed too, those past 40% full, whose packing writes
# many times what it hands back: with that much or more in no chunk
# as packing begins a night packs up to 40% full, says why it goes no
# further and ends as a night at 70% does. With less it packs as far
# as any, and a unit that names none packs so while what packing
# wants is in no chunk, saying nothing of a room. The room is judged as each step up to
# 40% full is about to start, one run again as its first run, read
# again after any wait for someone, whose writes may have taken it,
# and after any step, which hands what it empties back; once a
# fuller step has begun the night is judged no more, and one that
# stops at 40% waits for nobody before it ends. A reading under what
# packing wants sends the night to the data chunks, after a step as
# after a wait, whichever step is next and whether its unit names a
# room or none, so a room no larger than that is said as one that
# never packs the fuller chunks. Such a night ends by the data
# chunks, but where the step before the reading failed otherwise
# than for want of room, or was killed: then it ends failed.
disk 950 136 "m10 1"
metadata 48 22
CHUNKS_GIVEN_BACK_PACKED_FULLER_UNDER=100 give
expect "m10 m25 m40 " 0 "with the room its unit names in no chunk, packing stops at chunks 40% full"
expect_said_once "136 GiB is in no chunk, not under the 100 below which" \
  "packing that stops at chunks 40% full says the room that stops it"
expect_said_once "metadata chunks over 40% full are packed too, so packing stops at those" \
  "packing that stops at chunks 40% full says so as it begins"
expect_said_once "25 GiB is empty in metadata chunks after chunks up to 40% full, which is as" \
  "packing that stops at chunks 40% full says how far it went"
expect_said_once "far as they're packed while 100 GiB or more is in no chunk" \
  "packing that stops at chunks 40% full says why that is as far as it goes"
expect_unsaid "70% full" "packing that stops at chunks 40% full says nothing of 70%"

disk 950 100 "m10 1"
metadata 48 22
CHUNKS_GIVEN_BACK_PACKED_FULLER_UNDER=100 give
expect "m10 m25 m40 " 0 "with just the room its unit names in no chunk, packing stops at 40% too"

disk 950 99 "m10 1"
metadata 48 22
CHUNKS_GIVEN_BACK_PACKED_FULLER_UNDER=100 give
expect "m10 m25 m40 m55 m70 " 0 \
  "with under the room its unit names in no chunk, packing goes to 70%"
expect_said_once "99 GiB is in no chunk, under the 100 below which metadata chunks over 40%" \
  "packing that goes on to the fuller chunks says the room that has it do so"
expect_said "which is as far as they're packed" \
  "packing that goes on to the fuller chunks ends as one whose unit names no room"
expect_unsaid "or more is in no chunk" "packing that went to 70% says no room kept it from more"

disk 950 136 "m10 1"
metadata 48 22
someone 1
echo $((60 * gib)) >"$work/takes"
CHUNKS_GIVEN_BACK_PACKED_FULLER_UNDER=100 give
expect "m10 m25 m40 m55 m70 " 0 \
  "a wait before the first step that leaves under the room named has packing go to 70%"
expect_said_once "60 GiB is in no chunk, under the 100 below which" \
  "the room is judged as it is read after a wait before the first step"
expect_unsaid "136 GiB is in no chunk" "the room as the night began is judged by no step"

disk 950 99 "m10 1"
metadata 48 22
someone 1
echo $((120 * gib)) >"$work/takes"
CHUNKS_GIVEN_BACK_PACKED_FULLER_UNDER=100 give
expect "m10 m25 m40 " 0 \
  "a wait before the first step that leaves the room named has packing stop at 40%"
expect_said_once "120 GiB is in no chunk, not under the 100 below which" \
  "the room a wait left is the one that stops packing at 40%"

disk 950 136 "m10 1"
metadata 48 22
hold 2
echo $((60 * gib)) >"$work/takes"
CHUNKS_GIVEN_BACK_PACKED_FULLER_UNDER=100 give
expect "m10 m10 m25 m40 m55 m70 " 0 \
  "a wait between two steps that leaves under the room named has packing go on to 70%"
expect_said_once "136 GiB is in no chunk, not under the 100 below which" \
  "packing judged before a wait says what it found then"
expect_said_once "60 GiB is in no chunk, under the 100 below which" \
  "packing judged again after a wait says what differs"
expect_unsaid "or more is in no chunk" \
  "packing that went on to 70% after a wait says no room kept it from more"

disk 950 99 "m10 1" "m55 comes+1"
metadata 48 22
echo $((120 * gib)) >"$work/takes"
CHUNKS_GIVEN_BACK_PACKED_FULLER_UNDER=100 give
expect "m10 m25 m40 m55 m70 " 0 \
  "a wait once a fuller step has begun leaves packing to go on to 70%"
expect_unsaid "120 GiB is in no chunk" "the room isn't judged once a fuller step has begun"

# The judging runs before the steps at 25% and 40% as before the
# first, and before none after: a wait before the step at 40% is
# judged by, and one after it isn't.
disk 950 136 "m10 1" "m25 comes+1"
metadata 48 22
echo $((60 * gib)) >"$work/takes"
CHUNKS_GIVEN_BACK_PACKED_FULLER_UNDER=100 give
expect "m10 m25 m40 m55 m70 " 0 \
  "a wait before the step at 40% that leaves under the room named has packing go on to 70%"
expect_said_once "136 GiB is in no chunk, not under the 100 below which" \
  "packing judged before its first step says what it found then"
expect_said_once "60 GiB is in no chunk, under the 100 below which" \
  "packing judged again before the step at 40% says what differs"

disk 950 99 "m10 1" "m40 comes+1"
metadata 48 22
echo $((120 * gib)) >"$work/takes"
CHUNKS_GIVEN_BACK_PACKED_FULLER_UNDER=100 give
expect "m10 m25 m40 m55 m70 " 0 \
  "a wait once the step at 40% has finished leaves packing to go on to 70%"
expect_unsaid "120 GiB is in no chunk" "the room isn't judged once the step at 40% has finished"

# A step at 40% ended for someone who came finished nothing, so the
# room they left is judged before it is run again, either way.
disk 950 136 "m10 1" "m40 comes-killed" "m40 1"
metadata 48 22
echo $((60 * gib)) >"$work/takes"
CHUNKS_GIVEN_BACK_PACKED_FULLER_UNDER=100 give
expect "m10 m25 m40 m40 m55 m70 " 0 \
  "a step at 40% run again with under the room named left has packing go on to 70%"
expect_said_once "60 GiB is in no chunk, under the 100 below which" \
  "a step at 40% run again is judged by the room its wait left"

disk 950 99 "m10 1" "m40 comes-killed" "m40 1"
metadata 48 22
echo $((120 * gib)) >"$work/takes"
CHUNKS_GIVEN_BACK_PACKED_FULLER_UNDER=100 give
expect "m10 m25 m40 m40 " 0 \
  "a step at 40% run again with the room named left has packing stop there"
expect_said_once "120 GiB is in no chunk, not under the 100 below which" \
  "a night that was to go on says the room that stops it at the step run again"

# What the steps before handed back is in no chunk as the next is
# judged, with nobody come: 3 GiB a copy off the chunks is 6 GiB more
# in no chunk, which here is the room named.
disk 950 95 "m10 3" "m25 1"
metadata 48 22
: >"$work/hands-back"
CHUNKS_GIVEN_BACK_PACKED_FULLER_UNDER=100 give
expect "m10 m25 m40 " 0 "room a step handed back that reaches the room named stops packing at 40%"
expect_said_once "95 GiB is in no chunk, under the 100 below which" \
  "packing judged before its first step says the room it began with"
expect_said_once "101 GiB is in no chunk, not under the 100 below which" \
  "packing judged after a step says the room with what the step handed back"
expect_unsaid "103 GiB is in no chunk" "a judging that finds the same says nothing again"

# The steps at 10% and 25% together: the room is read before the
# step at 40% as before the one at 25%.
disk 950 95 "m10 1" "m25 2"
metadata 48 22
: >"$work/hands-back"
CHUNKS_GIVEN_BACK_PACKED_FULLER_UNDER=100 give
expect "m10 m25 m40 " 0 "room two steps handed back between them stops packing at 40%"
expect_unsaid "97 GiB is in no chunk" "a step that left under the room named still says nothing"
expect_said_once "101 GiB is in no chunk, not under the 100 below which" \
  "packing judged before the step at 40% says the room both steps left"

# A reading after a step is held to what packing wants, 50 GiB of
# this disk, as one after a wait is: a step that left its chunks
# taking more left less in no chunk, and the night says so, judges
# nothing by it and goes to the data chunks. So a room just what
# packing wants is gone under by no reading. Every night is held so
# after every step but its last, which nothing follows: one whose
# unit names no room, and one whose next step is of chunks over 40%
# full, which a room named no longer judges. The same disk would
# else end its night two ways, packed on or sent to the data chunks,
# by who named what and which step came next.
disk 950 51 "m10 -1"
metadata 48 22
: >"$work/hands-back"
CHUNKS_GIVEN_BACK_PACKED_FULLER_UNDER=51 give
expect "m10 0 5 10 20 30 40 50 " 0 \
  "a step that leaves under what packing wants in no chunk sends the night to the data chunks"
expect_said_once "51 GiB is in no chunk, not under the 51 below which" \
  "a night a step sends to the data chunks says the room it began with"
expect_said_once "49.0 GiB is in no chunk after a step, under the 50.0 packing wants, so packing" \
  "a night a step sends to the data chunks says the reading and what packing wants"
expect_unsaid "49 GiB is in no chunk, under the 51" \
  "a reading under what packing wants is judged by no step"

disk 950 50 "m10 -1"
metadata 48 22
: >"$work/hands-back"
CHUNKS_GIVEN_BACK_PACKED_FULLER_UNDER=50 give
expect "m10 0 5 10 20 30 40 50 " 0 \
  "a room just what packing wants is gone under by no reading after a step"
expect_said_once "with 50 named the fuller chunks are never packed here" \
  "a night a step sends to the data chunks said its room is never gone under"
expect_unsaid "packing goes on to those up to 70% full" \
  "a room just what packing wants has no night say it goes on"

disk 950 51 "m10 -1"
metadata 48 22
: >"$work/hands-back"
give
expect "m10 0 5 10 20 30 40 50 " 0 \
  "a unit that names no room is sent to the data chunks by a step as one that names one"
expect_said_once "49.0 GiB is in no chunk after a step, under the 50.0 packing wants, so packing" \
  "a unit that names no room says the reading and what packing wants"
expect_unsaid "below which" "a unit that names no room judges no step by the reading"

disk 950 52 "m10 -1"
metadata 48 22
: >"$work/hands-back"
give
expect "m10 m25 m40 m55 m70 " 0 \
  "a step that leaves just what packing wants has a unit that names no room pack on"
expect_unsaid "packing gives way" "a reading of just what packing wants sends no night anywhere"

disk 950 60 "m40 -6"
metadata 48 22
: >"$work/hands-back"
CHUNKS_GIVEN_BACK_PACKED_FULLER_UNDER=100 give
expect "m10 m25 m40 0 5 10 20 30 40 50 " 0 \
  "a step at 40% that leaves under what packing wants sends the night to the data chunks"
expect_said_once "48.0 GiB is in no chunk after a step, under the 50.0 packing wants, so packing" \
  "a night the step at 40% sends to the data chunks says the reading"

# A reading before a fuller step is held to what packing wants and
# judged by no room named: the room named, reached only once the step
# at 40% has handed back, stops no night that was to go on.
disk 950 99 "m40 3"
metadata 48 22
: >"$work/hands-back"
CHUNKS_GIVEN_BACK_PACKED_FULLER_UNDER=100 give
expect "m10 m25 m40 m55 m70 " 0 \
  "the room named, reached as the step at 40% hands back, leaves packing to go on to 70%"
expect_unsaid "not under the 100" "a reading before a fuller step is judged by no room named"

disk 950 60 "m55 -6"
metadata 48 22
: >"$work/hands-back"
give
expect "m10 m25 m40 m55 0 5 10 20 30 40 50 " 0 \
  "a step at 55% that leaves under what packing wants sends the night to the data chunks"
expect_said_once "48.0 GiB is in no chunk after a step, under the 50.0 packing wants, so packing" \
  "a night the step at 55% sends to the data chunks says the reading"

disk 950 60 "m70 -6"
metadata 48 22
: >"$work/hands-back"
give
expect "m10 m25 m40 m55 m70 " 0 \
  "a last step that leaves under what packing wants ends the night as packing's end does"
expect_unsaid "packing gives way" "no reading follows a night's last step"

# Nor does one follow the last step of a night that stops at 40%,
# which ends as packing does, by the rule it was judged by and not
# the room that step left.
disk 950 136 "m40 -44"
metadata 48 22
: >"$work/hands-back"
CHUNKS_GIVEN_BACK_PACKED_FULLER_UNDER=100 give
expect "m10 m25 m40 " 0 \
  "a last step at 40% that leaves under what packing wants ends the night as packing's end does"
expect_unsaid "packing gives way" "no reading follows the last step of a night that stops at 40%"

# The reading is made before a step run again as before a fuller
# one: a fullness gone over many times looks at the room each time.
# Here what else wrote as the night's first step first ran left 48
# GiB, so no step before it had the room read.
disk 950 60 "m10 1xmost" "m10 1"
metadata 48 22
taken m10 48
give
expect "m10 0 5 10 20 30 40 50 " 0 \
  "a reading under what packing wants before a step is run again sends the night away"
expect_said_once "48.0 GiB is in no chunk after a step, under the 50.0 packing wants, so packing" \
  "a night sent to the data chunks before a step is run again says the reading"

# A step that failed for want of room and left under what packing
# wants is what the data chunks are for: the night ends by them. One
# that failed otherwise, or was killed by something else, is followed
# by no fuller step either, so the night ends failed once the data
# chunks are done and says which step, after a wait as with nobody
# come, and under the floor with someone still there. A step that
# finished after one that failed tried what a fuller step can find,
# so its night ends by the data chunks.
failed_first="the step of metadata chunks up to 10% full failed, and packing gave way to the data"
disk 950 60 "m10 fails-full"
metadata 48 22
taken m10 48
give
expect "m10 0 5 10 20 30 40 50 " 0 \
  "a step that failed for want of room and left under what packing wants ends by the data chunks"
expect_said_once "balancing metadata chunks up to 10% full failed for want of room" \
  "a step that failed for want of room before packing gave way says so"
expect_said_once "48.0 GiB is in no chunk after a step, under the 50.0 packing wants, so packing" \
  "a night a failed step sends to the data chunks says the reading"
expect_unsaid "so the night ends failed" \
  "a step that failed for want of room before packing gave way fails no night"

disk 950 60 "m10 fails"
metadata 48 22
taken m10 48
give
expect "m10 0 5 10 20 30 40 50 " 1 \
  "a step that failed otherwise and left under what packing wants fails the night"
expect_said_once "$failed_first chunks before a fuller one was tried, so the night ends failed" \
  "a night that fails by a step packing gave way after says which step and why"
expect_said "so what's left needs files gone" \
  "a night that fails by a step packing gave way after runs the data chunks first"

disk 950 60 "m25 killed-by-day"
metadata 48 22
taken m25 48
give
expect "m10 m25 0 5 10 20 30 40 50 " 1 \
  "a step killed by something else that left under what packing wants fails the night"
expect_said_once "the step of metadata chunks up to 25% full was killed, and packing gave way" \
  "a night that fails by a killed step packing gave way after says which step"

disk 950 60 "m10 fails" "m25 1"
metadata 48 22
taken m25 48
give
expect "m10 m25 0 5 10 20 30 40 50 " 0 \
  "a step that finished after one that failed, and left too little, ends by the data chunks"
expect_unsaid "so the night ends failed" \
  "a step that failed before one that finished fails no night packing gave way in"

disk 950 60 "m10 comes-fails"
metadata 48 22
echo $((48 * gib)) >"$work/takes"
give
expect "m10 0 5 10 20 30 40 50 " 1 \
  "a step that failed before a wait that left too little fails the night"
expect_said_once "$failed_first chunks before a fuller one was tried, so the night ends failed" \
  "a night that fails by a step packing gave way after a wait says which step"

disk 950 60 "m10 comes-fails"
metadata 48 22
: >"$work/takes"
give
expect_said_once "$failed_first chunks before a fuller one was tried, so the night ends failed" \
  "a night whose wait gave way under the floor after a failed step says which step"
read -r ended <"$work/status"
if [ "$ended" -ne 1 ]; then
  echo "a night whose wait gave way under the floor after a failed step didn't end failed"
  exit 1
fi

disk 950 136 "m10 1" "m40 comes+1"
metadata 48 22
CHUNKS_GIVEN_BACK_PACKED_FULLER_UNDER=100 give
expect "m10 m25 m40 " 0 "packing that stops at 40% as someone comes ends all the same"
expect_unsaid "balancing waits for them to go" \
  "packing that stops at 40% waits for nobody before it ends"

disk 950 136 "m10 1"
metadata 48 22
give
expect "m10 m25 m40 m55 m70 " 0 \
  "a unit that names no room packs to 70% with more than packing wants left by every step"
expect_unsaid "below which" "a unit that names no room says nothing of one"

disk 950 50 "m10 1"
metadata 48 22
CHUNKS_GIVEN_BACK_PACKED_FULLER_UNDER=0 give
expect "m10 m25 m40 " 0 "a unit that names no GiB at all never packs the fuller chunks"
expect_said_once "50 GiB is in no chunk, not under the 0 below which" \
  "a unit that names no GiB at all says the room is not under it"
expect_unsaid "a night packs only with" "no GiB at all is said as no room a night might go under"
expect_unsaid "or more is in no chunk" "no GiB at all ends as no room a fuller night goes under"

# A room no larger than a night wants in no chunk before it packs, a
# tenth of the disk and 50 GiB at the most, is never gone under where
# it is judged, and the night says so, with what it wants to a tenth
# of a GiB; a larger one says nothing of the kind.
disk 950 136 "m10 1"
metadata 48 22
CHUNKS_GIVEN_BACK_PACKED_FULLER_UNDER=50 give
expect "m10 m25 m40 " 0 "a room just what packing wants never packs the fuller chunks"
expect_said_once "with 50 named the fuller chunks are never packed here" \
  "a room just what packing wants says the fuller chunks are never packed"
expect_unsaid "or more is in no chunk" \
  "a room just what packing wants ends as no room a fuller night goes under"
disk 950 136 "m10 1"
metadata 48 22
CHUNKS_GIVEN_BACK_PACKED_FULLER_UNDER=51 give
expect "m10 m25 m40 " 0 "a room larger than packing wants stops packing at 40% as any"
expect_said_once "136 GiB is in no chunk, not under the 51 below which" \
  "a room larger than packing wants says the room that stops packing"
expect_unsaid "never packed here" "a room larger than packing wants says nothing of never"
expect_said_once "far as they're packed while 51 GiB or more is in no chunk" \
  "a room larger than packing wants ends as one a fuller night goes under"
disk 475 136 "m10 1"
metadata 48 22
CHUNKS_GIVEN_BACK_PACKED_FULLER_UNDER=47 give
expect "m10 m25 m40 " 0 "a room under a tenth of a smaller disk never packs the fuller chunks"
expect_said_once "40% full; a night packs only with 47.5 GiB or more in no chunk, so with 47" \
  "a room under a tenth of a smaller disk says what packing wants there, and the room"
disk 475 136 "m10 1"
metadata 48 22
CHUNKS_GIVEN_BACK_PACKED_FULLER_UNDER=48 give
expect "m10 m25 m40 " 0 "a room over a tenth of a smaller disk stops packing at 40% as any"
expect_unsaid "never packed here" "a room over a tenth of a smaller disk says nothing of never"

# A night that stops at 40% ends and fails by its last step as one at
# 70% does by its own: the step at 40% says no next is tried, and one
# that didn't finish, or none that did, fails the night.
disk 950 136 "m10 1" "m25 1" "m40 fails"
metadata 48 22
CHUNKS_GIVEN_BACK_PACKED_FULLER_UNDER=100 give
expect "m10 m25 m40 " 1 "a night that stops at 40% whose last step fails fails"
expect_said "balancing metadata chunks up to 40% full didn't finish" \
  "a night that stops at 40% whose last step fails says which didn't finish"
expect_said "balancing metadata chunks up to 25% full moved" \
  "a night that stops at 40% says its earlier steps as any night does"
expect_unsaid "up to 40% full failed, so the next step is tried" \
  "a last step at 40% says no next step is tried"

disk 950 136 "m10 fails" "m25 fails" "m40 fails"
metadata 48 22
CHUNKS_GIVEN_BACK_PACKED_FULLER_UNDER=100 give
expect "m10 m25 m40 " 1 "a night that stops at 40% whose every step fails fails"
expect_said "no balance step finished, so metadata chunks still hold 26 GiB empty" \
  "a night that stops at 40% whose every step fails says none finished"

disk 950 136 "m10 1" "m40 0xmost"
metadata 48 22
CHUNKS_GIVEN_BACK_PACKED_FULLER_UNDER=100 give
expect "m10 m25 m40 " 0 "a last step at 40% that moved its most for nothing ends well"
expect_said "25 GiB is empty in metadata chunks after a step of chunks up to 40% full that moved" \
  "a last step at 40% that moved its most for nothing says chunks as full may be left"
