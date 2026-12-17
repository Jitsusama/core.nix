#!/usr/bin/env bash
# Holds empties/a-machine.sh to what it makes of an order that stands:
# each carry is asked with how long its order stands, twenty minutes;
# a session that refuses a carry whose answer says until when the
# order stands is asked no other while it does, however often the run
# goes round, is out no longer so that another is asked in its place,
# and is read back as any carry once it went; an order whose time
# passed is asked anew; one that still stands as the run ends is taken
# back, a quest once; a node whose answer says no time is asked each
# time round as before, and nothing of it is taken back; and an
# emptying called off takes back the order of each quest on the
# machine left, saying what the node answered and ending 0 whatever
# that was. How a session is moved is held in empties-a-machine.sh.
#
# Usage: tests/empties-a-machine-stands.sh EMPTIES [NODE [KIT]]
#
# NODE is the stand-in mycelium, a-node-an-emptying-asks.sh beside this
# unless said, and KIT what the cases stand on, empties-a-machine-kit.sh
# beside this unless said.
set -euo pipefail

# The kit may be handed in by its store path; shellcheck reads it from here.
# shellcheck source=SCRIPTDIR/empties-a-machine-kit.sh
. "${3:-$(dirname "$0")/empties-a-machine-kit.sh}" "$1" \
	"${2:-$(dirname "$0")/a-node-an-emptying-asks.sh}"

# A clock a case may put ahead: asked the second, it answers that of
# the true clock and as many more as `ahead` holds; asked anything
# else it is the true clock.
clock=$(command -v date)
printf '#!%s\n' "$BASH" >"$WORK/bin/date"
cat >>"$WORK/bin/date" <<EOF
if [[ "\$*" == "-u +%s" && -s "\$WORK/ahead" ]]; then
	now=\$("$clock" -u +%s)
	ahead=\$(cat "\$WORK/ahead")
	echo \$((now + ahead))
else
	exec "$clock" "\$@"
fi
EOF
chmod +x "$WORK/bin/date"

one=$(session skiff kestrel Q-ONE)
other=$(session tern kestrel Q-TWO)
landed=$(session wren osprey Q-SIX)
carry="--to osprey --why emptying a machine --stands 1200"
back="--to osprey --withdrawn"
stood="it refused its carry to osprey, and its order stands until"
own="kestrel cordoned being emptied onto osprey"

# The carries asked that are no taking back, counted.
carries() {
	local asked
	asked=$(grep -E '(^| )carry ' "$WORK/calls" | grep -cv -- ' --withdrawn$') || asked=0
	((asked == $1)) || fail "$2: it asked $asked carries, not $1"
}

# The takings back asked, counted.
taken_back() {
	local asked
	asked=$(grep -c -- ' --withdrawn$' "$WORK/calls") || asked=0
	((asked == $1)) || fail "$2: it asked $asked takings back, not $1"
}

# A session that refuses and whose order stands: its quest's carry
# answers until when, and it says it refused.
refuses_standing() {
	touch "$WORK/carry-refuses.$1" "$WORK/carry-stands.$1"
}

# Called off from kestrel by a file of taints that holds these lines.
calls_off() {
	file="$WORK/taints"
	printf '%s\n' "$@" >"$file"
	ended=0
	bash "$empties" --from kestrel --cordons "$file" --calls-off \
		>"$WORK/out" 2>"$WORK/err" || ended=$?
}

# Each carry says how long its order stands, twenty minutes.
case="a carry asked"
fresh
listing "$one"
run --all
ends 0 "$case"
asked "carry Q-ONE $carry" "$case"
taken_back 0 "$case"

# A session that refuses an order that stands is asked no other while
# it does: the run goes round, looks, and reads it back once it went.
case="one that refuses an order that stands, and goes"
fresh
listing "$one"
refuses_standing Q-ONE
echo 30 >"$WORK/carry-goes.Q-ONE"
run --all --again 600
ends 0 "$case"
carries 1 "$case"
taken_back 0 "$case"
says "passes over skiff: $stood" "$case"
says ": it is in a turn" "$case"
says "moved skiff to osprey" "$case"
closes "moved 1, 1 read back whole by an arrival's file and 0 by the list alone; passed over 0" \
	"$case"
never_says "left: skiff" "$case"
never_says "STOPS" "$case"

# One that refuses and never goes is asked once, and its order is
# taken back as the run ends, once.
case="one that refuses an order that stands until the run ends"
fresh
listing "$one"
refuses_standing Q-ONE
run --all --again 180
ends 0 "$case"
carries 1 "$case"
said_times "passes over skiff: $stood" 1 "$case"
taken_back 1 "$case"
asked "carry Q-ONE $back" "$case"
says "takes back the order of Q-ONE to osprey: the node told skiff" "$case"
says "passes over skiff: it refused its carry to osprey, and its order is taken back as the run ends: it is in a turn" \
	"$case"
said_times "left: skiff (Q-ONE): " 1 "$case"
closes "asked a carry of 1 of 1: 1 refused it themselves, the node refused it of 0; not asked 0" \
	"$case"
closes "went round 3 times, a minute apart, and asked 1 carry" "$case"
never_says "STOPS" "$case"

# Asked once, with no going round, the order is taken back at once.
case="one that refuses an order that stands, asked once"
fresh
listing "$one"
refuses_standing Q-ONE
run --all
ends 0 "$case"
carries 1 "$case"
taken_back 1 "$case"

# An order that stands keeps no other carry waiting: it is out no
# longer, so with one carry at a time the next quest is asked.
case="another asked while an order stands"
fresh
listing "$one" "$other"
refuses_standing Q-ONE
run --all
ends 0 "$case"
asked "carry Q-TWO $carry" "$case"
says "moved tern to osprey" "$case"
before "passes over skiff: $stood" "asks the carry of tern to osprey" "$case"

# An order whose time passed stands no longer: the session is said
# to have refused, and is asked anew as the run next goes round. The
# clock is put twenty-one minutes ahead at the second wait, the first
# being the look that finds the refusal.
case="an order whose time passed"
fresh
listing "$one"
refuses_standing Q-ONE
cat >"$WORK/on-sleep" <<'EOF'
echo 'echo 1260 >"$WORK/ahead"' >"$WORK/on-sleep"
EOF
run --all --again 1800
ends 0 "$case"
carries 2 "$case"
before "passes over skiff: $stood" \
	"passes over skiff: it refused its carry to osprey, and nothing moved: it is in a turn" \
	"$case"
taken_back 1 "$case"

# A node whose answer says no time spends its order by a refusal, as
# before: the session is asked each time round and nothing is taken
# back.
case="one that refuses, of a node that says no time"
fresh
listing "$one"
touch "$WORK/carry-refuses.Q-ONE"
run --all --again 120
ends 0 "$case"
carries 2 "$case"
taken_back 0 "$case"
never_says "its order stands" "$case"

# A taking back the node refuses is said and ends no run otherwise.
case="a taking back the node refuses"
fresh
listing "$one"
refuses_standing Q-ONE
echo "kestrel's node is from before a carry's taking back, so nothing was taken back there" \
	>"$WORK/withdrawn-refused.Q-ONE"
run --all
ends 0 "$case"
says "the order of Q-ONE to osprey isn't taken back, and lapses at its time: kestrel's node is from before" \
	"$case"

# An emptying called off takes back the order of each quest with a
# session on the machine left, to the machine its line names, once
# the cordon is lifted, and no other machine's.
case="an emptying called off"
fresh
listing "$one" "$other" "$landed"
calls_off "$own"
ends 0 "$case"
asked "carry Q-ONE $back" "$case"
asked "carry Q-TWO $back" "$case"
taken_back 2 "$case"
before "lifts kestrel's cordon" "takes back the order of Q-ONE to osprey: the node told skiff" \
	"$case"
says "takes back the order of Q-TWO to osprey: the node told tern" "$case"

# With no line of this program's for the machine, it knows no machine
# an order went to, and says so.
case="called off with no line of its own"
fresh
listing "$one"
calls_off "kestrel cordoned by a hand"
ends 0 "$case"
taken_back 0 "$case"
says "takes back no order: no line of this program's in $file names a machine kestrel was emptied onto" \
	"$case"

# A list that can't be read, and a taking back refused, end it 0 all
# the same: the cordon is lifted, and an order lapses at its time.
case="called off with no list read"
fresh
touch "$WORK/no-sessions"
calls_off "$own"
ends 0 "$case"
taken_back 0 "$case"
says "takes back no order: the node's list of sessions can't be read" "$case"
case="called off with no session left on the machine"
fresh
listing "$landed"
calls_off "$own"
ends 0 "$case"
taken_back 0 "$case"
says "takes back no order: no session of a quest is on kestrel by the node's list" "$case"
case="called off with a taking back refused"
fresh
listing "$one"
echo "skiff takes back only a carry that a program in an agents' unit asked" \
	>"$WORK/withdrawn-refused.Q-ONE"
calls_off "$own"
ends 0 "$case"
says "the order of Q-ONE to osprey isn't taken back, and lapses at its time: skiff takes back only" \
	"$case"

echo "empties-a-machine-stands: every case held"
