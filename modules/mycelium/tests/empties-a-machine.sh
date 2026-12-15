#!/usr/bin/env bash
# Holds empties/a-machine.sh to what emptying a machine needs of it: a
# session is carried only once its quest is given to the landing
# machine, the next is asked only once the one before is read on the
# landing machine alone and its arrival's file says it came whole, a
# carry not read back so stops the run at 1 with nothing more asked, a
# session at work or one the person is at is passed over with its
# reason and never asked, each is judged again from a list read just
# before its asking, a machine that isn't fit is refused at 77 before
# anything is asked, and no run asks a session a third time inside an
# hour.
#
# Usage: tests/empties-a-machine.sh EMPTIES [NODE]
#
# The mycelium here is a stand-in, first on the path: NODE, or else
# a-node-an-emptying-asks.sh beside this, which says what marks a case
# lays for it. So is sleep, so a wait takes no time and is counted,
# and a case may say what happens during one (`on-sleep`, a script run
# once).
set -euo pipefail

empties=$1
node=${2:-$(dirname "$0")/a-node-an-emptying-asks.sh}
WORK=$(mktemp -d)
export WORK
trap 'rm -rf "$WORK"' EXIT
mkdir -p "$WORK/bin"
export PATH="$WORK/bin:$PATH"

fail() {
	echo "empties-a-machine: $*" >&2
	if [[ -f "$WORK/out" ]]; then
		sed 's/^/  said: /' "$WORK/out" >&2
	fi
	if [[ -f "$WORK/calls" ]]; then
		sed 's/^/  asked: /' "$WORK/calls" >&2
	fi
	exit 1
}

printf '#!%s\n' "$BASH" >"$WORK/bin/sleep"
cat >>"$WORK/bin/sleep" <<'EOF'
echo "$*" >>"$WORK/sleeps"
if [[ -e "$WORK/on-sleep" ]]; then
	mv "$WORK/on-sleep" "$WORK/on-sleep.ran"
	bash "$WORK/on-sleep.ran"
fi
EOF
printf '#!%s\n' "$BASH" >"$WORK/bin/mycelium"
cat "$node" >>"$WORK/bin/mycelium"
chmod +x "$WORK/bin/sleep" "$WORK/bin/mycelium"

# A session as the node lists one: its id and address from NAME, on
# MACHINE under QUEST (`-` for none), idle, no terminal joined, driven
# by nobody, and whatever MORE lays over that.
session() {
	local quest=null
	if [[ "$3" != - ]]; then
		quest="\"$3\""
	fi
	jq -nc --arg name "$1" --arg machine "$2" --argjson quest "$quest" \
		--argjson more "${4:-{\}}" '
		{id: "id-\($name)", address: $name, machine: $machine, quest: $quest,
			state: "idle", window: null, presence: {busy: false, driven: false}} * $more'
}

# The list of sessions holds these, each as `session` made it.
listing() {
	printf '%s\n' "$@" | jq -sc '{Ok: {Sessions: .}}' >"$WORK/sessions"
}

# A machine as the node lists one, ready, saying `arrives_fenced`,
# lacking nothing, and whatever MORE lays over that.
machine() {
	jq -nc --arg name "$1" --argjson more "${2:-{\}}" '
		{name: $name, state: "ready", room: {lacks: [], over: [], saturated: false},
			declared: {arrives_fenced: true}} * $more'
}

# The list of machines holds these.
made() {
	printf '%s\n' "$@" | jq -sc '{Ok: {Machines: .}}' >"$WORK/machines"
}

# A case starts from two fit machines, no marks and nothing asked.
fresh() {
	find "$WORK" -mindepth 1 -maxdepth 1 ! -name bin -exec rm -rf {} +
	: >"$WORK/sleeps"
	kestrel=$(machine kestrel)
	osprey=$(machine osprey)
	made "$kestrel" "$osprey"
}

# Runs the program from kestrel onto osprey with WORDS, keeping what
# it said and how it ended.
run() {
	ended=0
	bash "$empties" --from kestrel --to osprey --state "$WORK/state" \
		--arrivals "$WORK/arrivals" "$@" >"$WORK/out" 2>"$WORK/err" || ended=$?
}

ends() {
	((ended == $1)) || fail "$2: it ended $ended, not $1"
}

says() {
	grep -qF -- "$1" "$WORK/out" || fail "$2: it never said «$1»"
}

# A line it said ends with these words, so nothing follows them.
closes() {
	awk -v words="$1" '
		length($0) >= length(words) &&
			substr($0, length($0) - length(words) + 1) == words { found = 1 }
		END { exit !found }' "$WORK/out" || fail "$2: no line it said ends «$1»"
}

# What LAYS over the session of an address in the list, as a filter.
later() {
	printf '.Ok.Sessions |= map(if .address == "%s" then . * %s else . end)\n' "$1" "$2"
}

asked() {
	grep -qxF -- "$1" "$WORK/calls" || fail "$2: it never asked «$1»"
}

# No share and no carry was asked.
asked_nothing() {
	if grep -qE '(^| )(share|carry) ' "$WORK/calls" 2>/dev/null; then
		fail "$1: a share or a carry was asked"
	fi
}

# The shares and carries asked were these, in this order.
ordered() {
	local got
	got=$(grep -oE '(share|carry) [^ ]+' "$WORK/calls" | tr '\n' ' ') || got=""
	[[ "$got" == "$1 " ]] || fail "$2: it asked ${got:-nothing }and not $1"
}

gives="--to osprey --for-a-session --wait --within 120"
carries="--to osprey --why emptying a machine"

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
says "the person wrote in that can't say" "its help"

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
asked "--realm work carry Q-ONE --to osprey --why the machine is spare" "a realm named"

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
# is passed over, since it may have been inside the day; named, it is
# asked, as the case after this holds.
fresh
listing "$driven"
run --all
ends 0 "one that can't say when the person wrote"
closes "passes over gull: it can't say when the person last wrote in it, so only --only moves it" \
	"one that can't say when the person wrote"
asked_nothing "one that can't say when the person wrote"

# So is one whose presence doesn't say whether the person wrote in it.
fresh
unsaid=$(session gull kestrel Q-DRIVEN '{"presence":{"driven":null}}')
listing "$unsaid"
run --all
ends 0 "one that doesn't say whether the person wrote"
closes "passes over gull: it can't say when the person last wrote in it, so only --only moves it" \
	"one that doesn't say whether the person wrote"
asked_nothing "one that doesn't say whether the person wrote"

# A session named that isn't on the machine is said, and nothing asked.
fresh
listing "$one"
run --only wren
ends 0 "one named that isn't there"
closes "passes over wren: no session of that address stands on kestrel by the list" \
	"one named that isn't there"
asked_nothing "one named that isn't there"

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

# A dry run says what it would ask and asks neither.
fresh
listing "$one"
run --all --dry
ends 0 "a dry run"
says "would give Q-ONE to osprey, then carry skiff there" "a dry run"
asked_nothing "a dry run"
[[ ! -e "$WORK/state/asked.tsv" ]] || fail "a dry run: it kept an asking"

# Each session at work, or that the person is at, is passed over with
# its reason, and nothing is asked of it.
lately=$(date -u -d '1 hour ago' +%Y-%m-%dT%H:%M:%S.123Z)
beside=$(session tern kestrel Q-ONE)
elsewhere=$(session tern heron Q-ONE)
# CASE and REASON, then what is laid over skiff, its quest where not
# Q-ONE, and any session listed with it.
passed_over() {
	local it
	fresh
	it=$(session skiff kestrel "${4:-Q-ONE}" "$3")
	listing "$it" "${@:5}"
	run --only skiff
	ends 0 "$1"
	says "passes over skiff: $2" "$1"
	says "left: skiff" "$1"
	asked_nothing "$1"
}
passed_over "in a turn" "it is in a turn" '{"state":"busy"}'
passed_over "busy by its presence" "it is in a turn" '{"presence":{"busy":true}}'
passed_over "a terminal joined" "a terminal is joined to it" '{"window":"w1"}'
passed_over "spoken to lately" "the person spoke to it inside a day" \
	"{\"presence\":{\"spoken_at\":\"$lately\"}}"
passed_over "a command out" "it has a command out: a long build" \
	'{"presence":{"waits":[{"label":"a long build"}]}}'
# A command its harness lays again where the session arrives keeps no
# session: the one beside it that isn't laid again does, and is the one
# said. Only `true` says so, and an entry that is no object says nothing.
passed_over "a command out beside one laid again" "it has a command out: a long build" \
	'{"presence":{"waits":[{"label":"a watch","laidAgain":true},{"label":"a long build"}]}}'
passed_over "a command out said laid again in a word" "it has a command out: a watch" \
	'{"presence":{"waits":[{"label":"a watch","laidAgain":"true"}]}}'
passed_over "a command out said not laid again" "it has a command out: a watch" \
	'{"presence":{"waits":[{"label":"a watch","laidAgain":false}]}}'
passed_over "a command out that is no object" "it has a command out: " \
	'{"presence":{"waits":["a watch"]}}'
passed_over "no presence listed" \
	"its presence isn't in the list, so what it is at can't be read" '{"presence":null}'
passed_over "spoken to at no time that reads" \
	"when the person spoke to it can't be read" '{"presence":{"spoken_at":"lately"}}'
# What a session says of its own command reaches no terminal as it is.
passed_over "a command out whose words hold an escape" "it has a command out: a [31mbuild" \
	'{"presence":{"waits":[{"label":"a\u001b[31mbuild\u0007"}]}}'
if grep -q $'[\x1b\x07]' "$WORK/out"; then
	fail "a command out whose words hold an escape: the escape is said as it came"
fi
passed_over "no quest" "it has no quest" '{}' -
passed_over "a second of its quest beside it" \
	"its quest has another session on this machine" '{}' Q-ONE "$beside"
passed_over "a second of its quest elsewhere" \
	"its quest has a session on a second machine" '{}' Q-ONE "$elsewhere"

# One spoken to more than a day ago, one whose every command out is
# laid again where it arrives and, with --with-waits, one with any
# command out are asked. So is one whose harness says what it leases:
# that is its word that each command it has out holds a lease, so the
# commands it lists are all it is at, and no lease held.
fresh
free=$(session skiff kestrel Q-ONE "{\"presence\":{\"spoken_at\":\"$long_ago\"}}")
listing "$free"
run --all
ends 0 "spoken to long ago"
says "moved skiff to osprey" "spoken to long ago"
fresh
leasing=$(session skiff kestrel Q-ONE '{"presence":{"leases":{"background":true}}}')
listing "$leasing"
run --all
ends 0 "a harness that says what it leases"
says "moved skiff to osprey" "a harness that says what it leases"
fresh
watches='[{"label":"a watch","laidAgain":true},{"label":"a poll","laidAgain":true}]'
watching=$(session skiff kestrel Q-ONE "{\"presence\":{\"waits\":$watches}}")
listing "$watching"
run --all
ends 0 "each command out laid again"
says "moved skiff to osprey" "each command out laid again"
fresh
waiting=$(session skiff kestrel Q-ONE '{"presence":{"waits":[{"label":"a long build"}]}}')
listing "$waiting"
run --all --with-waits
ends 0 "with waits asked for"
says "moved skiff to osprey" "with waits asked for"

# A carry never read back on the landing machine stops the run at 1:
# the list is read once each five seconds for as long as was said, and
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
((waits == 4)) || fail "a carry not read back: it waited $waits times five seconds, not four"
says "left: skiff (Q-ONE): asked at" "a carry not read back"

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
# asking: one that put a command out, took a terminal or began a turn
# while the one before it was carried, or that left the machine, is passed over and
# never asked, and so is the first where it changed since the run's
# first read.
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
judged_again "a command put out since the run began" \
	"it has a command out: a long build, read again before its asking" \
	'{"presence":{"waits":[{"label":"a long build"}]}}'
judged_again "a terminal joined since the run began" \
	"a terminal is joined to it, read again before its asking" '{"window":"w1"}'
judged_again "a turn begun since the run began" \
	"it is in a turn, read again before its asking" '{"state":"busy"}'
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

# And once more when its quest was given, which may take two minutes:
# one that changed during the giving is passed over, its carry never
# asked.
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
judged_once_given "a turn begun during the giving" \
	"it is in a turn, read again once its quest was given" '{"state":"busy"}'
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

# A session this program asked twice inside the hour isn't asked a
# third time; one asked twice before that is.
fresh
listing "$one"
mkdir -p "$WORK/state"
recent=$(($(date -u +%s) - 600))
printf '%s\tid-skiff\tskiff\tosprey\n' "$recent" "$recent" >"$WORK/state/asked.tsv"
run --all
ends 0 "asked twice inside the hour"
says "passes over skiff: this program asked it 2 times inside the hour" \
	"asked twice inside the hour"
asked_nothing "asked twice inside the hour"
fresh
listing "$one"
mkdir -p "$WORK/state"
old=$(($(date -u +%s) - 7200))
printf '%s\tid-skiff\tskiff\tosprey\n' "$old" "$old" >"$WORK/state/asked.tsv"
run --all
ends 0 "asked twice two hours ago"
says "moved skiff to osprey" "asked twice two hours ago"

# A machine that isn't fit is refused at 77 before anything is asked:
# the one left not ready or older than this carry, the landing one not
# listed, not ready, older, carrying a taint whose effect is `never`,
# lacking something, over or saturated.
# CASE and what it says, then which machine is other than fit and what
# is laid over it, or `gone` where it isn't listed.
unfit() {
	local other
	fresh
	if [[ "$3" == kestrel && "$4" == gone ]]; then
		made "$osprey"
	elif [[ "$4" == gone ]]; then
		made "$kestrel"
	elif [[ "$3" == kestrel ]]; then
		other=$(machine kestrel "$4")
		made "$other" "$osprey"
	else
		other=$(machine osprey "$4")
		made "$kestrel" "$other"
	fi
	listing "$one"
	run --all
	ends 77 "$1"
	closes "$2" "$1"
	asked_nothing "$1"
}
left_be="nothing is moved, and kestrel is left as it is:"
takes_none="nothing is moved: osprey takes no arrival now:"
older="it doesn't say \`arrives_fenced\`; lay a build that says it there first"
unfit "the machine left stopping" \
	"$left_be it is stopping, not ready; ask again once \`mycelium machines\` says it is" \
	kestrel '{"state":"stopping"}'
unfit "the machine left older" "$left_be $older" \
	kestrel '{"declared":{"arrives_fenced":false}}'
unfit "the machine left not listed" \
	"$left_be no machine of that name is listed; \`mycelium machines\` names each" \
	kestrel gone
unfit "the landing machine not listed" \
	"$takes_none no machine of that name is listed; \`mycelium machines\` names each" \
	osprey gone
unfit "the landing machine starting" \
	"$takes_none it is starting, not ready; ask again once it is, or name another" \
	osprey '{"state":"starting"}'
unfit "the landing machine older" "$takes_none $older, or name another" \
	osprey '{"declared":{"arrives_fenced":null}}'
never='{"key":"stepping","effect":"never","why":"kept for trials"}'
trial='{"key":"a trial","effect":"never","why":"lent to one"}'
rather='{"key":"dear","effect":"prefer_not","why":"costs more"}'
tainted="$takes_none it carries a taint whose effect is never"
unfit "the landing machine tainted never" \
	"$tainted (stepping); name a machine that carries none" \
	osprey "{\"declared\":{\"taints\":[$rather,$never]}}"
unfit "the landing machine tainted never twice" \
	"$tainted (stepping, a trial); name a machine that carries none" \
	osprey "{\"declared\":{\"taints\":[$never,$trial]}}"
unfit "the landing machine lacking" \
	"$takes_none a session there would lack a fence; name a machine that lacks nothing" \
	osprey '{"room":{"lacks":["a fence"]}}'
unfit "the landing machine over" \
	"$takes_none it is over or saturated; name another, or ask again once it isn't" \
	osprey '{"room":{"over":["memory"]}}'
unfit "the landing machine saturated" \
	"$takes_none it is over or saturated; name another, or ask again once it isn't" \
	osprey '{"room":{"saturated":true}}'

# A taint of any other effect on the landing machine refuses nothing.
fresh
dear=$(machine osprey "{\"declared\":{\"taints\":[$rather]}}")
made "$kestrel" "$dear"
listing "$one"
run --all
ends 0 "the landing machine tainted prefer_not"
says "moved skiff to osprey" "the landing machine tainted prefer_not"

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
