#!/usr/bin/env bash
# Holds empties/a-machine.sh to how it asks the sessions of one quest
# that stand on the machine left: the node carries them in one carry,
# so they are given once, asked once and each read back by itself;
# one in a turn goes with the others, one passed over has them all
# passed over, and none goes that nobody named; each is judged
# again before the giving and before the asking; they count one each
# toward the carries out at once, and a quest of more than that goes
# with none other out; those asked after the others wait for no
# carry of the others to come in; a carry the node made in part has those
# it took read back and the rest asked as the run next goes round;
# and a carry whose answer names an address nobody asked stops the
# asking. How one session is moved is held in empties-a-machine.sh.
#
# Usage: tests/empties-a-machine-together.sh EMPTIES [NODE [KIT]]
#
# NODE and KIT are as empties-a-machine-asks.sh takes them.
set -euo pipefail

# The kit may be handed in by its store path; shellcheck reads it from here.
# shellcheck source=SCRIPTDIR/empties-a-machine-kit.sh
. "${3:-$(dirname "$0")/empties-a-machine-kit.sh}" "$1" \
	"${2:-$(dirname "$0")/a-node-an-emptying-asks.sh}"

# Three of one quest on the machine left, and three each alone in its
# quest, asked in this order.
skiff=$(session skiff kestrel Q-ONE)
tern=$(session tern kestrel Q-ONE)
wren=$(session wren kestrel Q-ONE)
auk=$(session auk kestrel Q-A)
bittern=$(session bittern kestrel Q-B)
yawl=$(session yawl kestrel Q-Y)
moved_all="read back whole by an arrival's file and 0 by the list alone; passed over 0"

# Two of a quest are given once and asked in one carry, and each is
# read back by its own arrival's file.
case="two of a quest"
fresh
listing "$skiff" "$tern"
run --all
ends 0 "$case"
ordered "share Q-ONE carry Q-ONE" "$case"
says "gives Q-ONE to osprey for skiff and tern" "$case"
says "asks the carry of skiff and tern to osprey" "$case"
says "moved skiff to osprey" "$case"
says "moved tern to osprey" "$case"
closes "moved 2, 2 $moved_all" "$case"
closes "asked a carry of 2 of 2: 0 refused it themselves, the node refused it of 0; not asked 0" \
	"$case"
rows=$(wc -l <"$WORK/state/asked.tsv")
((rows == 2)) || fail "$case: it kept $rows rows of what it asked, not 2"

# Asked what it would do, it says them together, and three by name.
case="dry, three of a quest"
fresh
listing "$skiff" "$tern" "$wren"
run --all --dry
ends 0 "$case"
closes "would give Q-ONE to osprey, then carry skiff, tern and wren there together" "$case"
said_times "would give Q-ONE" 1 "$case"
asked_nothing "$case"

# One in a turn, or with a command out, goes with the others of its
# quest in their one carry, asked at once.
case="one of a quest in a turn"
fresh
busy=$(session tern kestrel Q-ONE \
	'{"state":"busy","presence":{"busy":true,"waits":[{"label":"a long build"}]}}')
listing "$skiff" "$busy"
run --all
ends 0 "$case"
ordered "share Q-ONE carry Q-ONE" "$case"
closes "asks the carry of skiff and tern to osprey" "$case"
closes "moved 2, 2 $moved_all" "$case"
never_says "passes over" "$case"

# One passed over for the whole run has each of its quest passed over.
case="one of a quest a terminal is joined to"
fresh
joined=$(session tern kestrel Q-ONE '{"window":"w1"}')
listing "$skiff" "$joined"
run --all
ends 0 "$case"
says "passes over skiff: its quest goes whole, and tern of it is passed over: a terminal is \
joined to it" "$case"
says "passes over tern: a terminal is joined to it" "$case"
asked_nothing "$case"

# One of a quest this program asked thirty times inside thirty
# minutes is asked no more, and the others of its quest with it.
case="one of a quest asked thirty times"
fresh
listing "$skiff" "$tern"
mkdir -p "$WORK/state"
now=$(date -u +%s)
for _ in {1..30}; do
	printf '%s\tid-tern\ttern\tosprey\n' "$now"
done >"$WORK/state/asked.tsv"
run --all
ends 0 "$case"
says "passes over tern: this program asked it 30 times inside thirty minutes" "$case"
says "passes over skiff: its quest goes whole, and this program asked tern of it 30 times \
inside thirty minutes" "$case"
asked_nothing "$case"

# A landing machine that takes no more once a carry was taken: each
# of a quest still to ask is left, said so.
case="a landing machine that takes no more before a quest"
fresh
listing "$auk" "$skiff" "$tern"
echo '.Ok.Machines |= map(if .name == "osprey" then .state = "starting" else . end)' \
	>"$WORK/machines-after-carry"
run --all
ordered "share Q-A carry Q-A" "$case"
says "stops asking: osprey takes no arrival now: it is starting, not ready" "$case"
says "left: skiff (Q-ONE): not asked, osprey took no more" "$case"
says "left: tern (Q-ONE): not asked, osprey took no more" "$case"

# A carry of a quest the node refuses moves none of them, and each
# is said and counted so.
case="a carry of a quest the node refuses"
fresh
listing "$skiff" "$tern"
touch "$WORK/carry-refused.Q-ONE"
run --all
ends 0 "$case"
ordered "share Q-ONE carry Q-ONE" "$case"
for at in skiff tern; do
	says "passes over $at: its carry was refused, and nothing moved: its session holds a \
lease, so it stays" "$case"
done
closes "asked a carry of 2 of 2: 0 refused it themselves, the node refused it of 2; not asked 0" \
	"$case"

# A turn the node keeps for another quest leaves each of a quest
# behind it not asked, and each may yet move.
case="a quest behind a turn the node keeps"
fresh
listing "$auk" "$skiff" "$tern"
echo "Q-OLD holds the turn of kestrel and osprey since 2026-01-02T03:04:05Z, so Q-A's carry \
isn't asked" >"$WORK/carry-refused.Q-A"
run --all --again 120
ordered "share Q-A carry Q-A share Q-A carry Q-A" "$case"
says "goes round again a minute after it last began to: 3 sessions may yet move" "$case"
for at in skiff tern; do
	closes "left: $at (Q-ONE): not asked, the node keeps the turn of kestrel and osprey" "$case"
done

# What stays of each one's scratch must have a place in the file kept
# of it: a quest of two is asked only where two have one.
case="a file of what stayed with a place for one"
fresh
listing "$skiff" "$tern"
mkdir -p "$WORK/state"
jq -nr 'range(3970) | "2026-01-02T03:04:05Z\tkestrel\told\tQ\tp\(.)\tw"' \
	>"$WORK/state/stayed-needed.tsv"
run --all
ends 69 "$case"
says "stops asking: $WORK/state/stayed-needed.tsv holds 3970 rows" "$case"
for at in skiff tern; do
	closes "left: $at (Q-ONE): not asked, what stays of its scratch couldn't be kept" "$case"
done
asked_nothing "$case"

# Each of a quest named, they go together; one alone named is held in
# empties-a-machine-asks.sh.
case="each of a quest named"
fresh
listing "$skiff" "$tern" "$auk"
run --only skiff --only tern
ends 0 "$case"
ordered "share Q-ONE carry Q-ONE" "$case"
closes "moved 2, 2 $moved_all" "$case"

# One of a quest fit no more once its quest was given: none of them
# is asked, each said by what keeps it.
case="one of a quest a terminal is joined to once given"
fresh
listing "$skiff" "$tern"
later tern '{"window":"w1"}' >"$WORK/after-share.Q-ONE"
run --all
ends 0 "$case"
ordered "share Q-ONE" "$case"
says "passes over tern: a terminal is joined to it, read again once its quest was given" \
	"$case"
says "passes over skiff: its quest goes whole, and tern of it is passed over: a terminal is \
joined to it, read again once its quest was given" "$case"
never_says "asks the carry of" "$case"

# One of a quest gone from the list once its quest was given: the
# other is asked no carry, and waits for the run to go round.
case="one of a quest gone once given"
fresh
listing "$skiff" "$tern"
echo '.Ok.Sessions |= map(select(.address != "tern"))' >"$WORK/after-share.Q-ONE"
run --all
ends 0 "$case"
ordered "share Q-ONE" "$case"
says "passes over tern: it no longer stands on kestrel by the list" "$case"
says "passes over skiff: its quest goes whole, and a session of it fits no more, read again \
once its quest was given" "$case"

# A session of its quest that came to the machine since the list was
# first read: the quest has others than those gathered, so none is
# given or asked this time round.
case="one more of a quest since the list was read"
fresh
listing "$skiff" "$tern"
printf '.Ok.Sessions += [%s]\n' "$wren" >"$WORK/after-first-list"
run --all
ends 0 "$case"
asked_nothing "$case"
says "passes over skiff: its quest has other sessions on kestrel than it had, read again \
before its asking" "$case"
says "passes over tern: its quest has other sessions on kestrel than it had, read again \
before its asking" "$case"

# Those asked after the others, as one of them is, are asked while a
# carry of the others is out, where no more are out than may be.
case="a quest asked after the others"
fresh
lately=$(date -u -d '1 hour ago' +%Y-%m-%dT%H:%M:%SZ)
spoken=$(session tern kestrel Q-ONE "{\"presence\":{\"spoken_at\":\"$lately\"}}")
listing "$skiff" "$spoken" "$auk"
echo 2 >"$WORK/carry-lands.Q-A"
run --all --at-once 4
ends 0 "$case"
ordered "share Q-A carry Q-A share Q-ONE carry Q-ONE" "$case"
closes "asks skiff and tern after the others, as one of them is: the person spoke to it \
inside a day" "$case"
before "asks the carry of skiff and tern to osprey" "moved auk to osprey" "$case"
closes "moved 3, 3 $moved_all" "$case"

# Each session counts toward the carries out at once: two of a quest
# go beside two others, and the next waits for one to come in.
case="two of a quest beside two others"
fresh
listing "$auk" "$bittern" "$skiff" "$tern" "$yawl"
echo 2 >"$WORK/carry-lands.Q-A"
for quest in Q-B Q-ONE Q-Y; do
	echo 9 >"$WORK/carry-lands.$quest"
done
run --all --at-once 4
ends 0 "$case"
ordered "share Q-A carry Q-A share Q-B carry Q-B share Q-ONE carry Q-ONE share Q-Y carry Q-Y" \
	"$case"
before "asks the carry of skiff and tern to osprey" "moved auk to osprey" "$case"
before "moved auk to osprey" "gives Q-Y to osprey" "$case"
closes "moved 5, 5 $moved_all" "$case"

# A quest of more sessions than may be out at once goes with none
# other out.
case="a quest of more than may be out at once"
fresh
listing "$auk" "$skiff" "$tern" "$wren"
echo 2 >"$WORK/carry-lands.Q-A"
echo 2 >"$WORK/carry-lands.Q-ONE"
run --all --at-once 2
ends 0 "$case"
ordered "share Q-A carry Q-A share Q-ONE carry Q-ONE" "$case"
before "moved auk to osprey" "gives Q-ONE to osprey for skiff, tern and wren" "$case"
closes "moved 4, 4 $moved_all" "$case"

# A carry the node made in part: the one it took is read back, the
# one it told nothing is said so and left, and nothing is asked again
# in a run that goes round once.
case="a carry made in part"
fresh
listing "$skiff" "$tern"
echo skiff >"$WORK/carry-part.Q-ONE"
run --all
ends 0 "$case"
ordered "share Q-ONE carry Q-ONE" "$case"
closes "the carry of skiff and tern was made in part: skiff left for osprey, and tern was \
told nothing" "$case"
says "moved skiff to osprey" "$case"
never_says "passes over skiff" "$case"
never_says "moved tern to osprey" "$case"
says "passes over tern: the node told it nothing of its quest's carry, which took skiff, and \
it is still on kestrel" "$case"
closes "still on kestrel by the list: tern" "$case"

# Going round again, the one left is asked after the one the node
# took, whose standing on the landing machine keeps it from no carry.
case="a carry made in part, asked again"
fresh
listing "$skiff" "$tern"
echo skiff >"$WORK/carry-part.Q-ONE"
run --all --again 120
ends 0 "$case"
ordered "share Q-ONE carry Q-ONE share Q-ONE carry Q-ONE" "$case"
before "moved skiff to osprey" "gives Q-ONE to osprey for tern" "$case"
says "moved tern to osprey" "$case"
never_says "its quest has a session on a second machine" "$case"
closes "went round 2 times, a minute apart, and asked 2 carries" "$case"
closes "still on kestrel by the list: none" "$case"

# One of its quest on the landing machine that this program asked no
# carry of keeps a session from a carry, as one on any second machine.
case="one of a quest on the landing machine unasked"
fresh
there=$(session tern osprey Q-ONE)
listing "$skiff" "$there"
run --all
ends 0 "$case"
says "passes over skiff: its quest has a session on a second machine" "$case"
asked_nothing "$case"

# A carry whose answer says the node handed those asked, in whatever
# case, is read back as any.
case="a carry that says whom it handed"
fresh
listing "$skiff" "$tern"
printf 'SKIFF\nTERN\n' >"$WORK/carry-handed.Q-ONE"
run --all
ends 0 "$case"
never_says "STOPS" "$case"
closes "moved 2, 2 $moved_all" "$case"

# One whose answer names an address this run asked no carry of stops
# the asking: those asked are read back, the other is said and left,
# and no more is asked.
case="a carry that handed one nobody asked"
fresh
listing "$skiff" "$tern" "$yawl"
printf 'SKIFF\nTERN\nGULL09\n' >"$WORK/carry-handed.Q-ONE"
run --all
ordered "share Q-ONE carry Q-ONE" "$case"
closes "STOPS: the node carried GULL09 with skiff and tern, and this run asked no carry of \
that address, so it reads none of it back" "$case"
says "moved skiff to osprey" "$case"
says "moved tern to osprey" "$case"
says "left: GULL09 (Q-ONE): carried by the node unasked, not read back" "$case"

echo "empties-a-machine-together: every case held"
