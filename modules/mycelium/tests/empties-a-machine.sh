#!/usr/bin/env bash
# Holds empties/a-machine.sh to what emptying a machine needs of it: a
# session is carried only once its quest is given to the landing
# machine, the next is asked only once the one before is read on the
# landing machine alone and its arrival's file says it came whole, a
# carry not read back so stops the run at 1 with nothing more asked,
# a session that says it refused its carry is passed over and the
# next is asked, however many refuse, a carry the
# node refuses for a turn it keeps stops the run short at 75,
# each is judged again from a list read just before its asking, and no
# run asks a session past thirty times in thirty minutes. Whom it asks and
# where it lands them is held in empties-a-machine-asks.sh.
#
# Usage: tests/empties-a-machine.sh EMPTIES [NODE [KIT]]
#
# NODE is the stand-in mycelium, a-node-an-emptying-asks.sh beside this
# unless said, and KIT what the cases stand on, empties-a-machine-kit.sh
# beside this unless said.
set -euo pipefail

# The kit may be handed in by its store path; shellcheck reads it from here.
# shellcheck source=SCRIPTDIR/empties-a-machine-kit.sh
. "${3:-$(dirname "$0")/empties-a-machine-kit.sh}" "$1" \
	"${2:-$(dirname "$0")/a-node-an-emptying-asks.sh}"

gives="--to osprey --for-a-session --wait --within 1"
carries="--to osprey --why emptying a machine --stands 1200"

# Asked wrongly, it ends 64 and asks the node nothing.
fresh
ended=0
bash "$empties" --from kestrel >"$WORK/out" 2>"$WORK/err" || ended=$?
ends 64 "with one machine named"
grep -qxF "empties-a-machine: say two machines, --from and --to" "$WORK/err" ||
	fail "with one machine named: it isn't told to say two"
[[ ! -e "$WORK/calls" ]] || fail "with one machine named: the node was asked"
run --all --to kestrel
ends 64 "with one machine named twice"
grep -qxF "empties-a-machine: kestrel is named as both machines; say another for --to" \
	"$WORK/err" || fail "with one machine named twice: it isn't told to say another"
run
ends 64 "with no session named"
run --all --only skiff
ends 64 "with --all and --only both"
run --all --quickly
ends 64 "with a word it doesn't take"
grep -qF -- "--quickly is no word of this program" "$WORK/err" ||
	fail "with a word it doesn't take: the word isn't said back"
run --all --within soon
ends 64 "with a wait that is no number"
[[ ! -e "$WORK/calls" ]] || fail "asked wrongly: the node was asked"
bash "$empties" --help >"$WORK/out" || fail "its help: it ended $?"
says "USAGE" "its help"
says "the person spoke to inside a day, or" "its help"

# Kept without a part of its own, it ends 69 naming the part and asks
# the node nothing; its help needs none.
fresh
mkdir "$WORK/alone"
cp "$empties" "$WORK/alone/a-machine.sh"
ended=0
bash "$WORK/alone/a-machine.sh" --from kestrel --to osprey --all \
	>"$WORK/out" 2>"$WORK/err" || ended=$?
ends 69 "kept without its parts"
lacks="empties-a-machine: its part $WORK/alone/judges.sh can't be read; take its folder whole"
grep -qxF "$lacks" "$WORK/err" || fail "kept without its parts: it never said «$lacks»"
[[ ! -e "$WORK/calls" ]] || fail "kept without its parts: the node was asked"
bash "$WORK/alone/a-machine.sh" --help >"$WORK/out" ||
	fail "kept without its parts: its help ended $?"
says "USAGE" "kept without its parts: its help"

# One session is given its quest, carried, read back and said moved.
fresh
one=$(session skiff kestrel Q-ONE)
listing "$one"
run --all
ends 0 "one session"
asked "share Q-ONE $gives" "one session"
asked "carry Q-ONE $carries" "one session"
ordered "share Q-ONE carry Q-ONE" "one session"
says "moved skiff to osprey" "one session"
says "its arrival's file: whole" "one session"
says "still on kestrel by the list: none" "one session"
closes "moved 1, 1 read back whole by an arrival's file and 0 by the list alone; passed over 0" \
	"one session"
says "no machine was stopped" "one session"
kept=$(cut -f2-4 "$WORK/state/asked.tsv" 2>/dev/null) || kept=""
[[ "$kept" == "id-skiff	skiff	osprey" ]] || fail "one session: what it asked isn't kept"
[[ ! -s "$WORK/read" ]] || fail "one session: a call read something as its input"

# The realm and the reason said go into every call.
fresh
listing "$one"
run --all --realm work --why "the machine is spare"
ends 0 "a realm named"
asked "--realm work machines -o json" "a realm named"
asked "--realm work sessions -o json" "a realm named"
asked "--realm work share Q-ONE $gives" "a realm named"
asked "--realm work carry Q-ONE --to osprey --why the machine is spare --stands 1200" \
	"a realm named"

# Two sessions: the second is asked only after the first is read back,
# the one nobody drives first though the other's id sorts ahead of it,
# and neither call reads the list still to come as its input.
long_ago=$(date -u -d '2 days ago' +%Y-%m-%dT%H:%M:%S.123Z)
fresh
driven=$(session gull kestrel Q-DRIVEN '{"presence":{"driven":true}}')
once=$(session gull kestrel Q-DRIVEN \
	"{\"presence\":{\"driven\":true,\"spoken_at\":\"$long_ago\"}}")
listing "$once" "$one"
run --all
ends 0 "two sessions"
ordered "share Q-ONE carry Q-ONE share Q-DRIVEN carry Q-DRIVEN" "two sessions"
closes "moved 2, 2 read back whole by an arrival's file and 0 by the list alone; passed over 0" \
	"two sessions"
[[ ! -s "$WORK/read" ]] || fail "two sessions: a call read the sessions to come as its input"

# Asked for every session, one the person wrote in that can't say when
# is passed over for that never, though it may have been inside the
# day: it is asked after the others, and said so once.
fresh
listing "$driven"
run --all
ends 0 "one that can't say when the person wrote"
closes "asks gull after the others: it can't say when the person last wrote in it" \
	"one that can't say when the person wrote"
says "moved gull to osprey" "one that can't say when the person wrote"

# So is one whose presence doesn't say whether the person wrote in it.
fresh
unsaid=$(session gull kestrel Q-DRIVEN '{"presence":{"driven":null}}')
listing "$unsaid"
run --all
ends 0 "one that doesn't say whether the person wrote"
closes "asks gull after the others: it can't say when the person last wrote in it" \
	"one that doesn't say whether the person wrote"
says "moved gull to osprey" "one that doesn't say whether the person wrote"

# A session named that isn't on the machine is said, and nothing asked.
fresh
listing "$one"
run --only wren
ends 0 "one named that isn't there"
closes "passes over wren: no session of that address stands on kestrel by the list" \
	"one named that isn't there"
asked_nothing "one named that isn't there"
# One named is one the run was to move, there or not.
none="0 refused it themselves, the node refused it of 0"
closes "asked a carry of 0 of 1: $none; not asked 1" "one named that isn't there"

# A session named is the only one asked, and the others aren't said.
fresh
listing "$driven" "$one"
run --only gull
ends 0 "one named"
ordered "share Q-DRIVEN carry Q-DRIVEN" "one named"
if grep -qF "passes over skiff" "$WORK/out"; then
	fail "one named: the one not named is said passed over"
fi
says "still on kestrel by the list: skiff" "one named"
# And one not named is none of those it was to move.
closes "asked a carry of 1 of 1: $none; not asked 0" "one named"

# A dry run says what it would ask and asks neither.
fresh
listing "$one"
run --all --dry
ends 0 "a dry run"
says "would give Q-ONE to osprey, then carry skiff there" "a dry run"
asked_nothing "a dry run"
[[ ! -e "$WORK/state/asked.tsv" ]] || fail "a dry run: it kept an asking"

# A carry never read back on the landing machine stops the run at 1:
# the list is read once each second for as long as was said, and
# the session after it is never asked.
fresh
other=$(session tern kestrel Q-TWO)
listing "$one" "$other"
touch "$WORK/carry-lost.Q-ONE"
run --all --within 20
ends 1 "a carry not read back"
says "STOPS: skiff isn't read on osprey alone" "a carry not read back"
says "the list has it on kestrel" "a carry not read back"
ordered "share Q-ONE carry Q-ONE" "a carry not read back"
waits=$(wc -l <"$WORK/sleeps")
((waits == 20)) || fail "a carry not read back: it waited $waits times a second, not twenty"
if grep -qvx 1 "$WORK/sleeps"; then
	fail "a carry not read back: a wait inside two minutes was longer than a second"
fi
says "left: skiff (Q-ONE): asked at" "a carry not read back"
# The end counts the one asked whose carry stopped the run, and the
# one after it as not asked.
closes "asked a carry of 1 of 2: $none; not asked 1" "a carry not read back"

# What skiff says of its own carry, as its harness lays it in its
# presence: STATE of a carry to MACHINE, and whatever MORE lays over
# that.
carry_said() {
	jq -nc --arg state "$1" --arg to "${2:-osprey}" --argjson more "${3:-{\}}" '
		{presence: {carry: ({to: $to, at: "2026-01-02T03:04:05.000Z", state: $state,
			since: "2026-01-02T03:04:06.000Z"} * $more)}}'
}

# During the wait a mark counts, the first unless said, the list lays
# LAYS over skiff.
during_wait() {
	later skiff "$1" >"$WORK/lays"
	cat >"$WORK/laying" <<'EOF'
jq -c -f "$WORK/lays" "$WORK/sessions" >"$WORK/sessions.next"
mv "$WORK/sessions.next" "$WORK/sessions"
EOF
	if [[ "${2:-first}" == first ]]; then
		mv "$WORK/laying" "$WORK/on-sleep"
	else
		cat >"$WORK/on-sleep" <<'EOF'
mv "$WORK/laying" "$WORK/on-sleep"
EOF
	fi
}

# During the first wait skiff says STATE of a carry to MACHINE, with
# MORE laid over that, in a list that holds skiff alone, and the run
# is asked for every session.
says_then() {
	local lays
	fresh
	listing "$one"
	touch "$WORK/carry-lost.Q-ONE"
	lays=$(carry_said "$@")
	during_wait "$lays"
	run --all --within 20
}

# A session that says it refused the carry asked of it is passed over
# at the look that reads it, with its own why, and said left. The
# node lets the two machines go as it hears that word, so the session
# after it is given its quest and asked, and the run stops for no
# turn.
fresh
listing "$one" "$other"
touch "$WORK/carry-lost.Q-ONE"
said=$(carry_said refused osprey '{"why": "it holds a tree with work not pushed"}')
during_wait "$said"
run --all --within 20
ends 0 "a session that refused"
closes "passes over skiff: it refused its carry to osprey, and nothing moved: it holds a tree \
with work not pushed" "a session that refused"
ordered "share Q-ONE carry Q-ONE share Q-TWO carry Q-TWO" "a session that refused"
waits=$(wc -l <"$WORK/sleeps")
((waits == 2)) || fail "a session that refused: it waited $waits times, not once for each"
if grep -qE "stops asking|stopped short|STOPS" "$WORK/out"; then
	fail "a session that refused: the run stopped for it"
fi
closes "left: skiff (Q-ONE): it refused its carry to osprey, and nothing moved: it holds a \
tree with work not pushed" "a session that refused"
says "moved tern to osprey in" "a session that refused"
closes "moved 1, 1 read back whole by an arrival's file and 0 by the list alone; passed over 1" \
	"a session that refused"
# The end says how far the run got, a refusal stopping none.
closes "asked a carry of 2 of 2: 1 refused it themselves, the node refused it of 0; not asked 0" \
	"a session that refused"

# A second session that refuses stops no run, nor does any count of
# them: each is passed over with its own why and said left, the
# session after them is given its quest and asked, and none of them
# is asked a second time.
fresh
third=$(session wren kestrel Q-THREE)
listing "$one" "$other" "$third"
touch "$WORK/carry-lost.Q-ONE" "$WORK/carry-lost.Q-TWO"
later skiff "$said" >"$WORK/lays"
next=$(carry_said refused osprey '{"at": "2026-01-02T05:04:05.000Z"}')
later tern "$next" >"$WORK/lays-next"
cat >"$WORK/on-sleep" <<'EOF'
jq -c -f "$WORK/lays" "$WORK/sessions" >"$WORK/sessions.next"
mv "$WORK/sessions.next" "$WORK/sessions"
cat >"$WORK/on-sleep" <<'NEXT'
jq -c -f "$WORK/lays-next" "$WORK/sessions" >"$WORK/sessions.next"
mv "$WORK/sessions.next" "$WORK/sessions"
NEXT
EOF
run --all --within 20
ends 0 "a second session that refused"
closes "passes over tern: it refused its carry to osprey, and nothing moved: it says no more" \
	"a second session that refused"
if grep -qE "stops asking|stopped short|STOPS" "$WORK/out"; then
	fail "a second session that refused: the run stopped for it"
fi
ordered "share Q-ONE carry Q-ONE share Q-TWO carry Q-TWO share Q-THREE carry Q-THREE" \
	"a second session that refused"
closes "left: skiff (Q-ONE): it refused its carry to osprey, and nothing moved: it holds a \
tree with work not pushed" "a second session that refused"
closes "left: tern (Q-TWO): it refused its carry to osprey, and nothing moved: it says no more" \
	"a second session that refused"
says "moved wren to osprey in" "a second session that refused"
closes "still on kestrel by the list: skiff tern" "a second session that refused"
closes "moved 1, 1 read back whole by an arrival's file and 0 by the list alone; passed over 2" \
	"a second session that refused"
closes "asked a carry of 3 of 3: 2 refused it themselves, the node refused it of 0; not asked 0" \
	"a second session that refused"

# It is heard at whichever look reads it, not the first alone.
fresh
listing "$one"
touch "$WORK/carry-lost.Q-ONE"
during_wait "$said" second
run --all --within 20
ends 0 "a session that refused at the second look"
waits=$(wc -l <"$WORK/sleeps")
((waits == 2)) || fail "a session that refused at the second look: it waited $waits times"

# One that says no why is said to say no more; a why reaches no
# terminal with an escape in it, and 400 characters of it at the most.
says_then refused
ends 0 "a refusal with no why"
closes "passes over skiff: it refused its carry to osprey, and nothing moved: it says no more" \
	"a refusal with no why"
says_then refused osprey '{"why": "a\u001b[2Jb\nc"}'
ends 0 "a refusal with an escape in it"
closes "passes over skiff: it refused its carry to osprey, and nothing moved: a [2Jb c" \
	"a refusal with an escape in it"
long=$(printf 'w%.0s' {1..401})
says_then refused osprey "{\"why\": \"$long\"}"
ends 0 "a long refusal"
closes "passes over skiff: it refused its carry to osprey, and nothing moved: ${long:0:400}" \
	"a long refusal"

# The landing machine is the one named, in whatever case.
says_then refused OSPREY
ends 0 "a refusal naming the machine in capitals"
closes "passes over skiff: it refused its carry to osprey, and nothing moved: it says no more" \
	"a refusal naming the machine in capitals"

# What a session says of a carry is not this carry's refusal where it
# names another machine, says another state, is no object, or stood
# so before the asking, which is an earlier carry's word: the run
# waits out its bound and stops at 1 as for any carry not read back.
# CASE, what the list lays over skiff during the first wait, what
# skiff said from the start, and what the line of the bound ends on.
# Where `from_before` is set, kestrel's node is from before it
# answers of its own sessions.
from_before=""
waited_out() {
	local skiff
	fresh
	if [[ -n "$from_before" ]]; then
		echo "mycelium: kestrel's node is from before the ask" >"$WORK/older-there"
	fi
	skiff=$(session skiff kestrel Q-ONE "${3:-{\}}")
	listing "$skiff" "$other"
	touch "$WORK/carry-lost.Q-ONE"
	during_wait "$2"
	run --all --within 10
	ends 1 "$1"
	closes "${4:-the list has it on kestrel}" "$1"
	ordered "share Q-ONE carry Q-ONE" "$1"
	waits=$(wc -l <"$WORK/sleeps")
	((waits == 10)) || fail "$1: it waited $waits times a second, not ten"
}
lays=$(carry_said refused heron)
waited_out "a refusal of a carry to another machine" "$lays"
lays=$(carry_said ended)
waited_out "a carry said in a state unknown" "$lays"
waited_out "a carry said in a word" '{"presence": {"carry": "refused"}}'
waited_out "a carry said in a list" '{"presence": {"carry": ["refused"]}}'
waited_out "a refusal that stood before the asking" "$said" "$said"

# A refusal that stood before the asking and is said anew, of a later
# order, is this carry's.
fresh
skiff=$(session skiff kestrel Q-ONE "$said")
listing "$skiff"
touch "$WORK/carry-lost.Q-ONE"
lays=$(carry_said refused osprey '{"at": "2026-01-02T04:04:05.000Z"}')
during_wait "$lays"
run --all --within 20
ends 0 "a refusal said anew"
closes "passes over skiff: it refused its carry to osprey, and nothing moved: it holds a tree \
with work not pushed" "a refusal said anew"
waits=$(wc -l <"$WORK/sleeps")
((waits == 1)) || fail "a refusal said anew: it waited $waits times, not once"

# At its bound the run says what the session says of its carry, where
# it says it waits to begin or that it is under way, and since when.
lays=$(carry_said waiting)
waited_out "a carry said to wait" "$lays" '{}' \
	"the list has it on kestrel; it says it waits to carry since 2026-01-02T03:04:06.000Z"
lays=$(carry_said carrying)
waited_out "a carry said under way" "$lays" '{}' \
	"the list has it on kestrel; it says its carry is under way since 2026-01-02T03:04:06.000Z"
# A machine's own node says no carry whose `since` names no instant,
# so one that does is read only from the list of the node asked,
# where the machine left runs a node from before it answers of its
# own sessions.
from_before=1
lays=$(carry_said carrying osprey '{"since": "a\u001b[2Jb"}')
waited_out "a carry under way since a word with an escape" "$lays" '{}' \
	"the list has it on kestrel; it says its carry is under way since a [2Jb"
lays=$(carry_said carrying osprey '{"since": null}')
waited_out "a carry under way that says no since" "$lays" '{}' \
	"the list has it on kestrel; it says its carry is under way"
from_before=""

# One read back whose arrival's file says it didn't come whole, is
# older than the asking, isn't there or holds no record stops the run
# at 1 too, and says which.
# How the arrival is laid, then what the run says its file is.
unwhole() {
	fresh
	listing "$one" "$other"
	echo "$1" >"$WORK/arrival.Q-ONE"
	run --all
	ends 1 "an arrival $1"
	says "STOPS: skiff stands on osprey" "an arrival $1"
	closes "and its arrival's file $2" "an arrival $1"
	closes "left: skiff (Q-ONE): on osprey, its arrival's file $2" "an arrival $1"
	ordered "share Q-ONE carry Q-ONE" "an arrival $1"
}
unwhole unwhole "says it didn't come whole"
unwhole stale "is older than the asking"
unwhole none "isn't there"
unwhole scrawl "holds no record that reads"

# An arrival's file that isn't there when the session is first read on
# the landing machine is waited for, five seconds at a time, and read
# once it is. The first wait is for the list, so the file comes during
# the second.
fresh
listing "$one"
echo none >"$WORK/arrival.Q-ONE"
cat >"$WORK/on-sleep" <<'EOF'
cat >"$WORK/on-sleep" <<'LATER'
mkdir -p "$WORK/arrivals/Q-ONE/outbox.from-osprey"
at=$(date -u +%Y-%m-%dT%H:%M:%S.000Z)
echo "{\"at\":\"$at\",\"whole\":true}" \
	>"$WORK/arrivals/Q-ONE/outbox.from-osprey/id-skiff.arrival.json"
LATER
EOF
run --all
ends 0 "an arrival's file that comes late"
closes "its arrival's file: whole" "an arrival's file that comes late"
waits=$(wc -l <"$WORK/sleeps")
if ((waits != 2)); then
	fail "an arrival's file that comes late: it waited $waits times, not twice"
fi

# Each session is judged again from a list read just before its
# asking: one that took a terminal while the one before it was
# carried, or that left the machine, is passed over and never asked,
# and so is the first where it changed since the run's first read.
# One that put a command out or began a turn is asked all the same
# (empties-a-machine-again.sh).
# CASE and what it says of tern, then what the list lays over tern
# once skiff's quest was carried.
judged_again() {
	fresh
	listing "$one" "$other"
	later tern "$3" >"$WORK/after-carry.Q-ONE"
	run --all
	ends 0 "$1"
	ordered "share Q-ONE carry Q-ONE" "$1"
	says "passes over tern: $2" "$1"
	says "left: tern (Q-TWO): $2" "$1"
	closes "moved 1, 1 read back whole by an arrival's file and 0 by the list alone; passed over 1" \
		"$1"
}
judged_again "a terminal joined since the run began" \
	"a terminal is joined to it, read again before its asking" '{"window":"w1"}'
judged_again "gone from the machine since the run began" \
	"it no longer stands on kestrel by the list" '{"machine":"heron"}'
fresh
listing "$one"
later skiff '{"window":"w1"}' >"$WORK/after-first-list"
run --all
ends 0 "the first changed since the first read"
says "passes over skiff: a terminal is joined to it, read again before its asking" \
	"the first changed since the first read"
asked_nothing "the first changed since the first read"

# And once more when its quest was given, which may take minutes
# where its gift was waited for: one that changed during the giving
# is passed over, its carry never asked.
# CASE and what it says of skiff, then what the list lays over skiff
# once its quest was given.
judged_once_given() {
	fresh
	listing "$one"
	later skiff "$3" >"$WORK/after-share.Q-ONE"
	run --all
	ends 0 "$1"
	ordered "share Q-ONE" "$1"
	says "passes over skiff: $2" "$1"
	closes "moved 0, 0 read back whole by an arrival's file and 0 by the list alone; passed over 1" \
		"$1"
}
judged_once_given "a terminal joined during the giving" \
	"a terminal is joined to it, read again once its quest was given" '{"window":"w1"}'
judged_once_given "gone from the machine during the giving" \
	"it no longer stands on kestrel by the list" '{"machine":"heron"}'

# A list that can't be read once a quest was given stops the asking at
# 69, the carry never asked. The third read is that one: the run's
# first and the session's own before its giving come ahead of it.
fresh
listing "$one"
echo 3 >"$WORK/no-sessions-at"
run --all
ends 69 "a list unread once the quest was given"
ordered "share Q-ONE" "a list unread once the quest was given"
says "left: skiff (Q-ONE): not asked, the list of sessions wasn't read" \
	"a list unread once the quest was given"

# A list that can't be read before a session's asking stops the asking
# at 69: the one before it stays moved and said, and nothing more is
# asked. The fifth read is the second session's: the run's first, the
# first session's own two, and one that found it on the landing
# machine.
fresh
listing "$one" "$other"
echo 5 >"$WORK/no-sessions-at"
run --all
ends 69 "a list unread before the second's asking"
ordered "share Q-ONE carry Q-ONE" "a list unread before the second's asking"
says "moved skiff to osprey" "a list unread before the second's asking"
closes "stops asking: the node's list of sessions can't be read" \
	"a list unread before the second's asking"
says "left: tern (Q-TWO): not asked, the list of sessions wasn't read" \
	"a list unread before the second's asking"
says "still on kestrel by the list: tern" "a list unread before the second's asking"

# With no folder of arrivals named the list alone is read, and said so.
fresh
listing "$one"
echo none >"$WORK/arrival.Q-ONE"
ended=0
bash "$empties" --from kestrel --to osprey --state "$WORK/state" --all \
	>"$WORK/out" 2>"$WORK/err" || ended=$?
ends 0 "no folder of arrivals"
closes "its arrival's file: not read, since no folder of arrivals was named" \
	"no folder of arrivals"
closes "moved 1, 0 read back whole by an arrival's file and 1 by the list alone; passed over 0" \
	"no folder of arrivals"

# A list that can't be read once while a carry is awaited is read again.
fresh
listing "$one"
touch "$WORK/flaky"
run --all
ends 0 "a list unread once"
says "moved skiff to osprey" "a list unread once"

# A quest that isn't given, or that the landing machine doesn't say it
# holds, is no carry: its session is passed over and the next is asked.
not_given() {
	fresh
	listing "$one" "$other"
	touch "$WORK/$1.Q-ONE"
	run --all
	ends 0 "a quest marked $1"
	ordered "share Q-ONE share Q-TWO carry Q-TWO" "a quest marked $1"
	says "passes over skiff: $2" "a quest marked $1"
	says "moved tern to osprey" "a quest marked $1"
}
not_given share-refused \
	"its quest wasn't given to osprey: this machine made no machine of that name"
not_given share-unheld "osprey doesn't say it holds its quest: {\"held\":false}"

# A giving says its answer and then, apart from it, what of the
# quest's scratch stays on the machine that gave it. The answer alone
# is read for whether the quest is held, so the session is carried;
# the note is said on as the node said it, and nothing the giving was
# read through is left in the program's folder.
fresh
listing "$one"
touch "$WORK/share-noted.Q-ONE"
run --all
ends 0 "a giving that says a note after its answer"
ordered "share Q-ONE carry Q-ONE" "a giving that says a note after its answer"
says "moved skiff to osprey" "a giving that says a note after its answer"
noted="mycelium: osprey, a worker, is given a seat on Q-ONE, so it is sent nothing"
grep -qxF "$noted of its scratch unasked" "$WORK/err" ||
	fail "a giving that says a note after its answer: the note isn't said on"
for left in "$WORK"/state/given.*; do
	[[ ! -e "$left" ]] ||
		fail "a giving that says a note after its answer: what it was read through is left"
done

# A carry the node refuses moves nothing, is said with the node's
# words, is waited on by no read, and the next is asked.
fresh
listing "$one" "$other"
touch "$WORK/carry-refused.Q-ONE"
run --all
ends 0 "a carry refused"
says "passes over skiff: its carry was refused, and nothing moved: its session holds a lease" \
	"a carry refused"
ordered "share Q-ONE carry Q-ONE share Q-TWO carry Q-TWO" "a carry refused"
closes "moved 1, 1 read back whole by an arrival's file and 0 by the list alone; passed over 1" \
	"a carry refused"

# A carry the node refuses because it keeps the turn of the two
# machines for another stops the run short at 75 as well: the session
# after it is given nothing and asked nothing, and is said left, and
# one passed over for a reason of its own is still said with it.
fresh
gull=$(session gull kestrel Q-THREE '{"window": "w1"}')
listing "$one" "$other" "$gull"
kept="Q-OLD holds the turn of kestrel and osprey since 2026-01-02T03:04:05Z, so Q-ONE's \
carry isn't asked"
echo "$kept" >"$WORK/carry-refused.Q-ONE"
run --all
ends 75 "a turn the node keeps"
closes "passes over skiff: its carry was refused, and nothing moved: $kept" \
	"a turn the node keeps"
closes "stops asking: the node keeps the turn of kestrel and osprey for another carry, so no \
other is asked between them" "a turn the node keeps"
ordered "share Q-ONE carry Q-ONE" "a turn the node keeps"
closes "left: tern (Q-TWO): not asked, the node keeps the turn of kestrel and osprey" \
	"a turn the node keeps"
closes "passes over gull: a terminal is joined to it" "a turn the node keeps"
closes "moved 0, 0 read back whole by an arrival's file and 0 by the list alone; passed over 2" \
	"a turn the node keeps"
closes "asked a carry of 1 of 3: 0 refused it themselves, the node refused it of 1; not asked 2" \
	"a turn the node keeps"
closes "stopped short for a turn the node keeps: ask again once the node lets it go, an hour \
at most after it was taken" "a turn the node keeps"
[[ ! -s "$WORK/sleeps" ]] || fail "a turn the node keeps: it waited"

# What a refusal says reaches no terminal with an escape in it.
fresh
listing "$one"
printf 'its session said \033[31mno\007 \302\233so\n' >"$WORK/carry-refused.Q-ONE"
run --all
ends 0 "a refusal whose words hold an escape"
closes "its carry was refused, and nothing moved: its session said  [31mno   so" \
	"a refusal whose words hold an escape"
if grep -q $'[\x1b\x07]\|\xc2\x9b' "$WORK/out"; then
	fail "a refusal whose words hold an escape: the escape is said as it came"
fi

# A long refusal is said to its last word: what the asker is to do
# is what a sentence of the node's ends on.
fresh
listing "$one"
long=$(printf 'kestrel holds no word that osprey was given Q-ONE, %.0s' {1..8})
echo "${long}so the quest is to be given to it first" >"$WORK/carry-refused.Q-ONE"
run --all
closes "nothing moved: ${long}so the quest is to be given to it first" "a long refusal"

# The machine left may hear that its quest was given a quarter of a
# second after the carry is asked, and a node that waits for that
# word refuses the carry until it has. That one refusal is asked
# again each two seconds, the session told nothing by it, and the
# carry made once the machine left has heard; it is one asking of the
# session in what the program keeps.
fresh
listing "$one"
echo 3 >"$WORK/carry-unheard.Q-ONE"
run --all
ends 0 "a gift the machine left hears late"
ordered "share Q-ONE carry Q-ONE carry Q-ONE carry Q-ONE carry Q-ONE" \
	"a gift the machine left hears late"
says "moved skiff to osprey" "a gift the machine left hears late"
twos=$(grep -cx 2 "$WORK/sleeps") || twos=0
((twos == 3)) || fail "a gift the machine left hears late: $twos waits of two seconds, not 3"
again=$(grep -c "asks the carry of skiff again: kestrel hadn't heard that osprey was given" \
	"$WORK/out") || again=0
((again == 3)) || fail "a gift the machine left hears late: said asked again $again times"
kept=$(wc -l <"$WORK/state/asked.tsv")
((kept == 1)) || fail "a gift the machine left hears late: kept as $kept askings, not one"

# Sixteen seconds at the most: a machine left that hasn't heard by
# then is asked no more, its refusal is said whole and the next
# session is asked.
fresh
listing "$one" "$other"
echo 9 >"$WORK/carry-unheard.Q-ONE"
run --all
ends 0 "a gift the machine left never hears"
nine=$(printf 'carry Q-ONE %.0s' {1..9})
ordered "share Q-ONE ${nine}share Q-TWO carry Q-TWO" "a gift the machine left never hears"
twos=$(grep -cx 2 "$WORK/sleeps") || twos=0
((twos == 8)) || fail "a gift the machine left never hears: $twos waits of two seconds, not 8"
unheard="skiff isn't carried: the machine that made kestrel never said \"osprey\" was given"
closes "nothing moved: $unheard Q-ONE, so the quest is to be given to \"osprey\" first" \
	"a gift the machine left never hears"
says "moved tern to osprey" "a gift the machine left never hears"

# Only that refusal, of the machine and the quest asked: the same
# words of another machine, or of another quest, are asked once.
# MARK and what it holds, then the case.
asked_once() {
	fresh
	listing "$one"
	echo 3 >"$WORK/carry-unheard.Q-ONE"
	echo "$2" >"$WORK/$1"
	run --all
	ends 0 "$3"
	ordered "share Q-ONE carry Q-ONE" "$3"
	twos=$(grep -cx 2 "$WORK/sleeps") || twos=0
	((twos == 0)) || fail "$3: it waited to ask again"
}
asked_once carry-unheard-of heron "a gift unheard of another machine"
asked_once carry-unheard-in Q-ONE-MORE "a gift unheard of another quest"

# A session this program asked thirty times inside thirty minutes
# isn't asked again; one asked once fewer is, and so is one asked as
# often before that.
asked_before() {
	local at n
	fresh
	listing "$one"
	mkdir -p "$WORK/state"
	at=$(($(date -u +%s) - $2))
	for ((n = 0; n < $1; n++)); do
		printf '%s\tid-skiff\tskiff\tosprey\n' "$at"
	done >"$WORK/state/asked.tsv"
	run --all
	ends 0 "asked $1 times $2 s ago"
}
asked_before 30 600
closes "passes over skiff: this program asked it 30 times inside thirty minutes" \
	"asked 30 times 600 s ago"
asked_nothing "asked 30 times 600 s ago"
asked_before 29 600
says "moved skiff to osprey" "asked 29 times 600 s ago"
asked_before 30 1860
says "moved skiff to osprey" "asked 30 times 1860 s ago"

# A list the node doesn't give, or answers with no list in it, ends the
# run at 69 with nothing asked and its count said, whichever read of
# the machines it is: the first, of the machine left, or the second.
none_moved="moved 0, 0 read back whole by an arrival's file and 0 by the list alone"
for list in no-machines no-sessions bare-machines bare-sessions no-machines-once \
	no-machines-at; do
	fresh
	listing "$one"
	echo 2 >"$WORK/$list"
	of=${list#*-}
	run --all
	ends 69 "a list marked $list"
	grep -qF "the node's list of ${of%%-*} can't be read" "$WORK/err" ||
		fail "a list marked $list: it isn't said"
	closes "$none_moved; passed over 0" "a list marked $list"
	asked_nothing "a list marked $list"
done

# One answered so before the second's asking leaves the first moved
# and counted, as does a list of machines that can't be read then.
# MARK and how it is laid, then which list the second wasn't asked for.
later_unlisted() {
	fresh
	listing "$one" "$other"
	echo "$2" >"$WORK/$1"
	run --all
	ends 69 "a list marked $1 before the second's asking"
	ordered "share Q-ONE carry Q-ONE" "a list marked $1 before the second's asking"
	closes "moved 1, 1 read back whole by an arrival's file and 0 by the list alone; passed over 0" \
		"a list marked $1 before the second's asking"
	says "left: tern (Q-TWO): not asked, the list of $3 wasn't read" \
		"a list marked $1 before the second's asking"
}
later_unlisted bare-sessions-at 5 sessions
later_unlisted on-sleep "touch $WORK/no-machines" machines

# A list that can't be read at the run's end still leaves its count
# and its last line said, and a carry not read back whole before it
# still ends the run at 1. The fifth read is that one.
unread="what still stands on kestrel isn't read: the node's list of sessions can't be"
fresh
listing "$one"
echo 5 >"$WORK/no-sessions-at"
run --all
ends 69 "a list unread at the run's end"
says "moved 1, 1 read back whole" "a list unread at the run's end"
closes "$unread" "a list unread at the run's end"
says "no machine was stopped" "a list unread at the run's end"
fresh
listing "$one"
echo unwhole >"$WORK/arrival.Q-ONE"
echo 5 >"$WORK/no-sessions-at"
run --all
ends 1 "an arrival unwhole and the last list unread"
closes "$unread" "an arrival unwhole and the last list unread"

# No session on the machine is said, and ends well.
fresh
away=$(session tern heron Q-TWO)
listing "$away"
run --all
ends 0 "an empty machine"
says "no session stands on kestrel by the list" "an empty machine"
asked_nothing "an empty machine"

echo "empties-a-machine: every case held"
