#!/usr/bin/env bash
# Holds empties/a-machine.sh to how many carries it has out at once:
# four unless said and sixteen at the most, each looked at beside the
# others, and one more
# asked only once one came in; a carry not read back stops the asking
# and those still out are read back; a session that refuses its carry
# takes no other's place; a node that refuses one more a turn of the
# two machines is asked again once a carry of the run came in, and no
# more are out at once from there than were; a turn the node keeps
# for a session's own quest stops no other's asking; and the file of
# what stayed has a place for each carry out; and the node is asked
# its list once a look however many are out. How a session is moved
# is held in empties-a-machine.sh.
#
# Usage: tests/empties-a-machine-at-once.sh EMPTIES [NODE [KIT]]
#
# NODE and KIT are as empties-a-machine-asks.sh takes them.
set -euo pipefail

# The kit may be handed in by its store path; shellcheck reads it from here.
# shellcheck source=SCRIPTDIR/empties-a-machine-kit.sh
. "${3:-$(dirname "$0")/empties-a-machine-kit.sh}" "$1" \
	"${2:-$(dirname "$0")/a-node-an-emptying-asks.sh}"

# Six sessions, each alone in its quest, asked in this order.
auk=$(session auk kestrel Q-A)
bittern=$(session bittern kestrel Q-B)
crane=$(session crane kestrel Q-C)
dunlin=$(session dunlin kestrel Q-D)
egret=$(session egret kestrel Q-E)
fulmar=$(session fulmar kestrel Q-F)

# The carry of each quest named lands as many sleeps after its asking.
lands() {
	local sleeps=$1 quest
	shift
	for quest in "$@"; do
		echo "$sleeps" >"$WORK/carry-lands.$quest"
	done
}

# Once a carry was first taken, osprey says it is as BUSY as this.
then_at_work() {
	printf '.Ok.Machines |= map(if .name == "osprey" then .cpu = {cores: 16, busy: %s} else . end)\n' \
		"$1" >"$WORK/machines-after-carry"
}

# Four carries are out at once: the fourth is asked before the first
# is read back, the fifth only once one came in, and while the others
# are still out.
case="four at once"
fresh
listing "$auk" "$bittern" "$crane" "$dunlin" "$egret" "$fulmar"
lands 2 Q-A
lands 9 Q-B Q-C Q-D Q-E Q-F
run --all --at-once 4
ends 0 "$case"
ordered "share Q-A carry Q-A share Q-B carry Q-B share Q-C carry Q-C share Q-D carry Q-D \
share Q-E carry Q-E share Q-F carry Q-F" "$case"
before "asks the carry of dunlin to osprey" "moved auk to osprey" "$case"
before "moved auk to osprey" "gives Q-E to osprey" "$case"
before "asks the carry of egret to osprey" "moved bittern to osprey" "$case"
closes "moved 6, 6 read back whole by an arrival's file and 0 by the list alone; passed over 0" \
	"$case"
closes "asked a carry of 6 of 6: 0 refused it themselves, the node refused it of 0; not asked 0" \
	"$case"

# Asking crane after auk came in spends part or all of the second
# before the next look. The first look still waits its full second.
between_looks() {
	local case="$1 ms between looks" slept
	fresh
	listing "$auk" "$bittern" "$crane"
	echo "Q-C $1" >"$WORK/between"
	run --all --at-once 2
	ends 0 "$case"
	before "moved auk to osprey" "gives Q-C to osprey" "$case"
	slept=$(paste -sd, "$WORK/sleeps")
	[[ "$slept" == "$2" ]] || fail "$case: the sleeps were '$slept', not '$2'"
}
between_looks 1000 1
between_looks 2100 1
between_looks 350 1,0.650
between_looks 0 1,1
between_looks -100 1,1

# The second spent asking bittern was not spent waiting for it.
# Its first, early look finds it still out. It has a second yet.
case="a new carry at an early look"
fresh
listing "$auk" "$bittern"
lands 1 Q-B
echo "Q-B 1000" >"$WORK/between"
ended=0
bash "$empties" --from kestrel --to osprey --state "$WORK/state" \
	--again 0 --all --within 1 --at-once 1 >"$WORK/out" 2>"$WORK/err" || ended=$?
ends 0 "$case"
says "moved bittern to osprey" "$case"
slept=$(paste -sd, "$WORK/sleeps")
[[ "$slept" == 1,1 ]] || fail "$case: the sleeps were '$slept', not '1,1'"

# Unless said it is four.
case="four unless said"
fresh
listing "$auk" "$bittern" "$crane" "$dunlin" "$egret"
lands 3 Q-A Q-B Q-C Q-D Q-E
ended=0
bash "$empties" --from kestrel --to osprey --state "$WORK/state" \
	--arrivals "$WORK/arrivals" --again 0 --all >"$WORK/out" 2>"$WORK/err" || ended=$?
ends 0 "$case"
before "asks the carry of dunlin to osprey" "moved auk to osprey" "$case"
before "moved auk to osprey" "gives Q-E to osprey" "$case"

# Said two, two are out at the most.
case="two at once"
fresh
listing "$auk" "$bittern" "$crane"
lands 2 Q-A
lands 9 Q-B Q-C
run --all --at-once 2
ends 0 "$case"
before "asks the carry of bittern to osprey" "moved auk to osprey" "$case"
before "moved auk to osprey" "gives Q-C to osprey" "$case"
before "asks the carry of crane to osprey" "moved bittern to osprey" "$case"
closes "moved 3, 3 read back whole by an arrival's file and 0 by the list alone; passed over 0" \
	"$case"

# Asked for more than four, as many are out at once: the sixth is
# asked before the first is read back.
case="six at once"
fresh
listing "$auk" "$bittern" "$crane" "$dunlin" "$egret" "$fulmar"
lands 9 Q-A Q-B Q-C Q-D Q-E Q-F
run --all --at-once 6
ends 0 "$case"
before "asks the carry of fulmar to osprey" "moved auk to osprey" "$case"
closes "moved 6, 6 read back whole by an arrival's file and 0 by the list alone; passed over 0" \
	"$case"
fresh
listing "$auk"
run --all --at-once 16
ends 0 "sixteen at once"
says "moved auk to osprey" "sixteen at once"
# Asked for none, for more than sixteen or for no number, it ends 64
# and asks the node nothing.
for many in 0 17 016 some; do
	fresh
	run --all --at-once "$many"
	ends 64 "at once $many"
	grep -qxF "empties-a-machine: --at-once wants how many carries are out at once, 1 to 16, \
and $many is none" "$WORK/err" || fail "at once $many: it isn't told so"
	[[ ! -e "$WORK/calls" ]] || fail "at once $many: the node was asked"
done
bash "$empties" --help >"$WORK/out" || fail "its help: it ended $?"
says "  --at-once CARRIES  how many carries are out at once" "its help"

# A carry not read back stops the asking, and those still out are
# read back all the same: the run ends 1 with each said.
case="one not read back beside two that are"
fresh
listing "$auk" "$bittern" "$crane" "$dunlin"
touch "$WORK/carry-lost.Q-A"
lands 20 Q-B Q-C
run --all --at-once 3 --within 10
ends 1 "$case"
before "STOPS: auk isn't read on osprey alone after" "moved bittern to osprey" "$case"
says "moved crane to osprey" "$case"
never_says "gives Q-D" "$case"
closes "moved 2, 2 read back whole by an arrival's file and 0 by the list alone; passed over 0" \
	"$case"
says "left: auk (Q-A): asked at " "$case"
closes ", not read back on osprey" "$case"

# A session that refuses its carry takes no other's place: the others
# are asked and read back, and it is left with its why.
case="one that refuses beside two that move"
fresh
listing "$auk" "$bittern" "$crane"
touch "$WORK/carry-refuses.Q-A"
lands 3 Q-B Q-C
run --all --at-once 2
ends 0 "$case"
says "passes over auk: it refused its carry to osprey, and nothing moved: it is in a turn" \
	"$case"
before "passes over auk: it refused" "gives Q-C to osprey" "$case"
closes "moved 2, 2 read back whole by an arrival's file and 0 by the list alone; passed over 1" \
	"$case"
closes "asked a carry of 3 of 3: 1 refused it themselves, the node refused it of 0; not asked 0" \
	"$case"

# An older node keeps one turn of two machines: the second carry is
# refused while the first is out, asked again once that one came in,
# and one at a time from there, so the third is refused by nobody. No
# second row is kept for the carry asked again.
case="a node that keeps one turn a pair"
fresh
listing "$auk" "$bittern" "$crane"
lands 2 Q-A Q-B Q-C
echo 1 >"$WORK/turns-a-pair"
run --all --at-once 4
ends 0 "$case"
ordered "share Q-A carry Q-A share Q-B carry Q-B carry Q-B share Q-C carry Q-C" "$case"
said_times "asks one carry at a time from here: the node kept the turn of kestrel and \
osprey from one more" 1 "$case"
before "moved auk to osprey" "asks the carry of bittern again: a carry of this run came in" \
	"$case"
before "moved bittern to osprey" "gives Q-C to osprey" "$case"
never_says "its carry was refused" "$case"
closes "moved 3, 3 read back whole by an arrival's file and 0 by the list alone; passed over 0" \
	"$case"
closes "asked a carry of 3 of 3: 0 refused it themselves, the node refused it of 0; not asked 0" \
	"$case"
rows=$(wc -l <"$WORK/state/asked.tsv")
((rows == 3)) || fail "$case: it kept $rows rows of what it asked, not 3"

# A node whose pair of machines holds its most with two of this run's
# carries out: the third is asked again once one came in, and two at
# once from there.
case="a pair that holds its most"
fresh
listing "$auk" "$bittern" "$crane" "$dunlin"
lands 2 Q-A
lands 5 Q-B Q-C Q-D
echo 2 >"$WORK/turns-a-pair"
run --all --at-once 4
ends 0 "$case"
ordered "share Q-A carry Q-A share Q-B carry Q-B share Q-C carry Q-C carry Q-C share Q-D \
carry Q-D" "$case"
said_times "asks 2 carries at once from here: the node kept the turn of kestrel and osprey \
from one more" 1 "$case"
before "moved auk to osprey" "asks the carry of crane again: a carry of this run came in" \
	"$case"
before "asks the carry of crane again" "moved bittern to osprey" "$case"
before "moved bittern to osprey" "gives Q-D to osprey" "$case"
closes "moved 4, 4 read back whole by an arrival's file and 0 by the list alone; passed over 0" \
	"$case"

# A carry asked again and not read back stops the asking as any does,
# and the one refused a turn is asked no more.
case="a turn waited for behind a carry not read back"
fresh
listing "$auk" "$bittern"
touch "$WORK/carry-lost.Q-A"
echo 1 >"$WORK/turns-a-pair"
run --all --at-once 4 --within 10
ends 1 "$case"
ordered "share Q-A carry Q-A share Q-B carry Q-B" "$case"
says "STOPS: auk isn't read on osprey alone after" "$case"
never_says "asks the carry of bittern again" "$case"

# A turn the node keeps for a session's own quest is its own carry
# still under way by the node: it is left for the next time round,
# the others are asked all the same, and the run ends 75. It is told
# as its own by the quest the node names, as the node says the line
# and as the command does, which opens it with its own name.
held="holds the turn of kestrel and osprey since 2026-01-02T03:04:05Z, an hour at most: \
ask again once its carry ends or the hour has gone"
for opens in "" "mycelium: "; do
	case="a turn of its own quest, said opening with '$opens'"
	fresh
	listing "$auk" "$bittern"
	echo "${opens}Q-A $held" >"$WORK/carry-refused.Q-A"
	run --all --at-once 4
	ends 75 "$case"
	never_says "stops asking" "$case"
	says "moved bittern to osprey" "$case"
	closes "stopped short for a turn the node keeps: ask again once the node lets it go, an \
hour at most after it was taken" "$case"

	# Refused so while a carry of this run is out, it is no turn of
	# this run's either: nothing waits for a carry to come in, and as
	# many are asked at once after it as before.
	case="a turn of its own quest while a carry is out, said opening with '$opens'"
	fresh
	listing "$auk" "$bittern" "$crane"
	lands 2 Q-A Q-C
	echo "${opens}Q-B $held" >"$WORK/carry-refused.Q-B"
	run --all --at-once 4
	ends 75 "$case"
	ordered "share Q-A carry Q-A share Q-B carry Q-B share Q-C carry Q-C" "$case"
	never_says "asks the carry of bittern again" "$case"
	never_says "from here: the node kept the turn" "$case"
	before "asks the carry of crane to osprey" "moved auk to osprey" "$case"
	closes "moved 2, 2 read back whole by an arrival's file and 0 by the list alone; passed \
over 1" "$case"
done

# The file of what stayed has a place for the rows of each carry out
# and of the one asked: with one out and a place for one, no second
# is asked, the first is read back and the run ends 69.
case="a file with a place for one carry's rows"
fresh
listing "$auk" "$bittern"
lands 3 Q-A Q-B
mkdir -p "$WORK/state"
awk 'BEGIN { for (row = 0; row < 3967; row++) print "row" }' >"$WORK/state/stayed-needed.tsv"
run --all --at-once 2
ends 69 "$case"
ordered "share Q-A carry Q-A" "$case"
says "stops asking: $WORK/state/stayed-needed.tsv holds 3967 rows, 4096 at the most" "$case"
says "moved auk to osprey" "$case"
case="a file with a place for two carries' rows"
fresh
listing "$auk" "$bittern"
lands 3 Q-A Q-B
mkdir -p "$WORK/state"
awk 'BEGIN { for (row = 0; row < 3966; row++) print "row" }' >"$WORK/state/stayed-needed.tsv"
run --all --at-once 2
ends 0 "$case"
ordered "share Q-A carry Q-A share Q-B carry Q-B" "$case"

# A landing machine at work on over half its cores while carries of
# this run are out may be at work on their arrivals: the next session
# is asked once one came in and the machine is at work on a half or
# less, and as many are out at once from there as before.
case="a landing machine at work while a carry is out"
fresh
listing "$auk" "$bittern"
lands 2 Q-A
then_at_work 0.8
cat >"$WORK/on-sleep" <<'EOF'
jq -c '.Ok.Machines |= map(.cpu = {cores: 16, busy: 0.2})' "$WORK/machines" >"$WORK/machines.next"
mv "$WORK/machines.next" "$WORK/machines"
EOF
run --all --at-once 2
ends 0 "$case"
at_it="osprey is at work on 0.8 of its cores, and nothing lands past a half"
closes "asks bittern once a carry of this run came in: $at_it" "$case"
before "moved auk to osprey" "gives Q-B to osprey" "$case"
never_says "passes over" "$case"
never_says "from here" "$case"
closes "moved 2, 2 read back whole by an arrival's file and 0 by the list alone; passed over 0" \
	"$case"

# Still so once its carries came in, the session is passed over as
# one a minute may free, and the run ends 75.
case="a landing machine at work still once its carries came in"
fresh
listing "$auk" "$bittern"
lands 2 Q-A
then_at_work 0.8
run --all --at-once 2
ends 75 "$case"
ordered "share Q-A carry Q-A" "$case"
said_times "asks bittern once a carry of this run came in: $at_it" 1 "$case"
before "moved auk to osprey" "passes over bittern: $at_it" "$case"
closes "left: bittern (Q-B): $at_it" "$case"

# A carry that stops the run while the next waits on it is the last
# word: the run ends 1, and nothing is said of a machine at work.
case="a carry not read back while the landing machine is at work"
fresh
listing "$auk" "$bittern"
touch "$WORK/carry-lost.Q-A"
then_at_work 0.8
run --all --at-once 2 --within 10
ends 1 "$case"
ordered "share Q-A carry Q-A" "$case"
says "STOPS: auk isn't read on osprey alone after" "$case"
never_says "passes over bittern" "$case"
never_says "left: bittern" "$case"

# How many times the node was asked its list of sessions after the
# last carry was asked: the looks at the carries out, and no more.
lists_once_asked() {
	awk '/^carry / { lists = 0; next } /^sessions / { lists++ } END { print lists + 0 }' \
		"$WORK/calls"
}

# The node is asked its list once a look, however many carries are
# out: three out together cost it as many lists as one alone does.
case="one list a look"
fresh
listing "$auk"
lands 4 Q-A
run --all --at-once 3
ends 0 "$case, one out"
alone=$(lists_once_asked)
fresh
listing "$auk" "$bittern" "$crane"
lands 4 Q-A Q-B Q-C
run --all --at-once 3
ends 0 "$case"
together=$(lists_once_asked)
((alone > 0)) || fail "$case: the node was asked no list once one carry was out"
((together == alone)) ||
	fail "$case: three carries out cost the node $together lists, not the $alone one costs"
closes "moved 3, 3 read back whole by an arrival's file and 0 by the list alone; passed over 0" \
	"$case"

echo "empties-a-machine-at-once: every case held"
