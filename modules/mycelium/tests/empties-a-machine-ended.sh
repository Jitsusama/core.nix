#!/usr/bin/env bash
# Holds empties/a-machine.sh to what it makes of a session whose quest
# ended: the machine that asks shares such a quest no longer, so its
# giving ends saying so, in the answer's own word (`reason`), and the
# session is no one passed over. Its carry is asked with no gift, it
# is read back by the list alone, since no arrival's file comes of a
# quest shared no longer, and no row of its scratch is kept once it
# stands on the landing machine. One not read there stops the run and
# keeps the machine left from a release, as any carry not read back.
# How a session of a living quest is moved is held in
# empties-a-machine.sh.
#
# Usage: tests/empties-a-machine-ended.sh EMPTIES [NODE [KIT]]
#
# NODE is the stand-in mycelium, a-node-an-emptying-asks.sh beside this
# unless said, and KIT what the cases stand on, empties-a-machine-kit.sh
# beside this unless said.
set -euo pipefail

# The kit may be handed in by its store path; shellcheck reads it from here.
# shellcheck source=SCRIPTDIR/empties-a-machine-kit.sh
. "${3:-$(dirname "$0")/empties-a-machine-kit.sh}" "$1" \
	"${2:-$(dirname "$0")/a-node-an-emptying-asks.sh}"

one=$(session skiff kestrel Q-ONE)
other=$(session tern kestrel Q-TWO)
ungiven="gives nothing of Q-ONE to osprey: it ended, and this machine shares it no longer,"
ungiven+=" so its carry is asked with no gift"
by_list="its arrival's file: none comes of a quest this machine shares no longer,"
by_list+=" so it is read back by the list alone"
unkept="of skiff's scratch no row is kept: its quest ended, which takes its scratch away"
unkept+=" where it ended"

# A quest that ended is given to no machine, and its session is
# carried all the same: asked with no gift, read on the landing
# machine by the list, with no arrival's file there to read.
case="a session whose quest ended"
fresh
listing "$one" "$other"
touch "$WORK/share-ended.Q-ONE"
echo none >"$WORK/arrival.Q-ONE"
run --all
ends 0 "$case"
ordered "share Q-ONE carry Q-ONE share Q-TWO carry Q-TWO" "$case"
closes "$ungiven" "$case"
never_says "passes over skiff" "$case"
says "moved skiff to osprey" "$case"
closes "$by_list" "$case"
says "moved tern to osprey" "$case"
closes "moved 2, 1 read back whole by an arrival's file and 1 by the list alone; passed over 0" \
	"$case"

# Its scratch went with its quest's end, so no row of it bars the
# machine left once the session stands on the landing machine.
case="the scratch of a session whose quest ended"
fresh
listing "$one"
touch "$WORK/share-ended.Q-ONE"
echo none >"$WORK/arrival.Q-ONE"
run --all
ends 0 "$case"
closes "$unkept" "$case"
never_says "is not to be released" "$case"
[[ ! -e "$WORK/state/stayed-needed.tsv" ]] || fail "$case: a row of its scratch was kept"

# An arrival's file that says it is under way is one of an earlier
# carry, or of another quest: it holds no carry asked with no gift
# for an hour.
case="a session whose quest ended, an arrival's file under way beside it"
fresh
listing "$one"
touch "$WORK/share-ended.Q-ONE" "$WORK/carry-slow.Q-ONE"
run --all --within 4
ends 1 "$case"
never_says "an hour from its asking" "$case"

# Not read on the landing machine, it stops the run as any carry not
# read back does, and the machine left is kept from a release: until
# the list shows it landed, its own file there is the only copy.
case="a session whose quest ended, not read on the landing machine"
fresh
listing "$one" "$other"
touch "$WORK/share-ended.Q-ONE" "$WORK/carry-lost.Q-ONE"
run --all --within 4
ends 1 "$case"
says "STOPS: skiff isn't read on osprey alone" "$case"
says "kestrel is not to be released: all of 1 session's scratch stayed there, of skiff" "$case"
ordered "share Q-ONE carry Q-ONE" "$case"
grep -qF "not read back on osprey" "$WORK/state/stayed-needed.tsv" ||
	fail "$case: no row keeps its scratch on the machine left"

# A giving refused for another cause is passed over as ever, though
# its words speak of an end: the answer's own word is what is read.
case="a quest a person stopped sharing, whose refusal speaks of an end"
fresh
listing "$one" "$other"
touch "$WORK/share-stopped.Q-ONE"
run --all
ends 0 "$case"
ordered "share Q-ONE share Q-TWO carry Q-TWO" "$case"
says "passes over skiff: its quest wasn't given to osprey" "$case"
never_says "its carry is asked with no gift" "$case"
says "moved tern to osprey" "$case"

echo "empties-a-machine-ended: every case held"
