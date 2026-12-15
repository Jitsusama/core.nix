#!/usr/bin/env bash
# Holds empties/a-machine.sh to what emptying a machine needs of it: a
# session is carried only once its quest is given to the landing
# machine, the next is asked only once the one before is read on the
# landing machine alone and its arrival's file says it came whole, a
# carry not read back so stops the run at 1 with nothing more asked, a
# session at work or one the person is at is passed over with its
# reason and never asked, a machine that isn't fit is refused at 77
# before anything is asked, and no run asks a session a third time
# inside an hour.
#
# Usage: tests/empties-a-machine.sh EMPTIES
#
# The mycelium here is a stand-in, first on the path, that writes each
# call's words to a file the cases read and answers what the case set:
# the lists from files, a share and a carry by marks a case lays, a
# carry that lands moving its quest's sessions in the list and writing
# their arrival files. So is sleep, so a wait takes no time and is
# counted.
set -euo pipefail

empties=$1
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
EOF
printf '#!%s\n' "$BASH" >"$WORK/bin/mycelium"
cat >>"$WORK/bin/mycelium" <<'EOF'
set -euo pipefail
echo "$*" >>"$WORK/calls"
if [[ "${1:-}" == --realm ]]; then
	shift 2
fi
verb=$1
shift
case "$verb" in
sessions | machines)
	if [[ -e "$WORK/no-$verb" ]]; then
		exit 1
	fi
	if [[ -e "$WORK/no-$verb-once" ]]; then
		rm "$WORK/no-$verb-once"
		exit 1
	fi
	cat "$WORK/$verb"
	;;
share)
	# Reads what it is given to read, as a program that asked a
	# question would: the sessions still to come must not be there.
	cat >>"$WORK/read"
	if [[ -e "$WORK/share-refused.$1" ]]; then
		echo "this machine made no machine of that name"
		exit 1
	fi
	if [[ -e "$WORK/share-unheld.$1" ]]; then
		echo '{"held":false}'
		exit 0
	fi
	echo "waiting for it to hold the quest"
	echo '{"held":true}'
	;;
carry)
	quest=$1 to=$3
	cat >>"$WORK/read"
	if [[ -e "$WORK/carry-refused.$quest" ]]; then
		echo "its session holds a lease, so it stays" >&2
		exit 1
	fi
	echo "{\"Ok\":{\"Carrying\":{\"quest\":\"$quest\",\"to\":\"$to\"}}}"
	if [[ -e "$WORK/carry-lost.$quest" ]]; then
		exit 0
	fi
	if [[ -e "$WORK/flaky" ]]; then
		touch "$WORK/no-sessions-once"
	fi
	arrival=whole
	if [[ -e "$WORK/arrival.$quest" ]]; then
		arrival=$(cat "$WORK/arrival.$quest")
	fi
	at=$(date -u +%Y-%m-%dT%H:%M:%S.000Z)
	if [[ "$arrival" == stale ]]; then
		at=$(date -u -d '1 hour ago' +%Y-%m-%dT%H:%M:%S.000Z)
	fi
	mkdir -p "$WORK/arrivals/$quest/outbox.from-$to"
	ids=$(jq -r --arg quest "$quest" '.Ok.Sessions[] | select(.quest == $quest) | .id' "$WORK/sessions")
	for id in $ids; do
		case "$arrival" in
		whole | stale)
			echo "{\"at\":\"$at\",\"whole\":true}" >"$WORK/arrivals/$quest/outbox.from-$to/$id.arrival.json"
			;;
		unwhole)
			echo "{\"at\":\"$at\",\"whole\":false}" >"$WORK/arrivals/$quest/outbox.from-$to/$id.arrival.json"
			;;
		*) ;;
		esac
	done
	jq -c --arg quest "$quest" --arg to "$to" \
		'.Ok.Sessions |= map(if .quest == $quest then .machine = $to else . end)' \
		"$WORK/sessions" >"$WORK/sessions.next"
	mv "$WORK/sessions.next" "$WORK/sessions"
	;;
*)
	echo "the stand-in knows no $verb" >&2
	exit 64
	;;
esac
EOF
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
[[ ! -e "$WORK/calls" ]] || fail "with one machine named: the node was asked"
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
bash "$empties" --help >"$WORK/out"
says "USAGE" "its help"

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
says "no machine was stopped" "one session"
kept=$(cut -f2-4 "$WORK/state/asked.tsv")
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
fresh
driven=$(session gull kestrel Q-DRIVEN '{"presence":{"driven":true}}')
listing "$driven" "$one"
run --all
ends 0 "two sessions"
ordered "share Q-ONE carry Q-ONE share Q-DRIVEN carry Q-DRIVEN" "two sessions"
says "moved 2; passed over 0" "two sessions"
[[ ! -s "$WORK/read" ]] || fail "two sessions: a call read the sessions to come as its input"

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
passed_over "a lease held" "it holds a lease" '{"presence":{"leases":{"heavy":"a build"}}}'
passed_over "a command out" "it has a command out: a long build" \
	'{"presence":{"waits":[{"label":"a long build"}]}}'
passed_over "no quest" "it has no quest" '{}' -
passed_over "a second of its quest beside it" \
	"its quest has another session on this machine" '{}' Q-ONE "$beside"
passed_over "a second of its quest elsewhere" \
	"its quest has a session on a second machine" '{}' Q-ONE "$elsewhere"

# One spoken to more than a day ago, one whose leases are all let go
# and, with --with-waits, one with a command out are asked.
long_ago=$(date -u -d '2 days ago' +%Y-%m-%dT%H:%M:%S.123Z)
fresh
free=$(session skiff kestrel Q-ONE \
	"{\"presence\":{\"spoken_at\":\"$long_ago\",\"leases\":{\"heavy\":null}}}")
listing "$free"
run --all
ends 0 "spoken to long ago"
says "moved skiff to osprey" "spoken to long ago"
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

# One read back whose arrival's file says it didn't come whole, or
# whose file is older than the asking, stops the run at 1 too.
for arrival in unwhole stale none; do
	fresh
	listing "$one" "$other"
	echo "$arrival" >"$WORK/arrival.Q-ONE"
	run --all
	ends 1 "an arrival $arrival"
	says "STOPS: skiff stands on osprey" "an arrival $arrival"
	ordered "share Q-ONE carry Q-ONE" "an arrival $arrival"
done
says "its arrival's file reads unread" "an arrival with no file"

# With no folder of arrivals named the list alone is read, and said so.
fresh
listing "$one"
echo none >"$WORK/arrival.Q-ONE"
ended=0
bash "$empties" --from kestrel --to osprey --state "$WORK/state" --all >"$WORK/out" 2>"$WORK/err" ||
	ended=$?
ends 0 "no folder of arrivals"
says "its arrival's file: not read, since no folder of arrivals was named" "no folder of arrivals"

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

# A carry the node refuses moves nothing, is said with the node's
# words, is waited on by no read, and the next is asked.
fresh
listing "$one" "$other"
touch "$WORK/carry-refused.Q-ONE"
run --all
ends 0 "a carry refused"
says "passes over skiff: its carry was refused, and nothing moved: its session holds a lease" "a carry refused"
ordered "share Q-ONE carry Q-ONE share Q-TWO carry Q-TWO" "a carry refused"
says "moved 1; passed over 1" "a carry refused"

# A session this program asked twice inside the hour isn't asked a
# third time; one asked twice before that is.
fresh
listing "$one"
mkdir -p "$WORK/state"
recent=$(($(date -u +%s) - 600))
printf '%s\tid-skiff\tskiff\tosprey\n' "$recent" "$recent" >"$WORK/state/asked.tsv"
run --all
ends 0 "asked twice inside the hour"
says "passes over skiff: this program asked it 2 times inside the hour" "asked twice inside the hour"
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
# listed, not ready, older, lacking something, over or saturated.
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
	says "$2" "$1"
	asked_nothing "$1"
}
unfit "the machine left stopping" "kestrel is left as it is: it is stopping, not ready" \
	kestrel '{"state":"stopping"}'
unfit "the machine left older" "kestrel is left as it is: it doesn't say \`arrives_fenced\`" \
	kestrel '{"declared":{"arrives_fenced":false}}'
unfit "the machine left not listed" "kestrel is left as it is: no machine of that name is listed" \
	kestrel gone
unfit "the landing machine not listed" "osprey takes no arrival now: no machine of that name is listed" \
	osprey gone
unfit "the landing machine starting" "osprey takes no arrival now: it is starting, not ready" \
	osprey '{"state":"starting"}'
unfit "the landing machine older" "osprey takes no arrival now: it doesn't say \`arrives_fenced\`" \
	osprey '{"declared":{"arrives_fenced":null}}'
unfit "the landing machine lacking" "osprey takes no arrival now: a session there would lack a fence" \
	osprey '{"room":{"lacks":["a fence"]}}'
unfit "the landing machine over" "osprey takes no arrival now: it is over or saturated" \
	osprey '{"room":{"over":["memory"]}}'
unfit "the landing machine saturated" "osprey takes no arrival now: it is over or saturated" \
	osprey '{"room":{"saturated":true}}'

# A list the node doesn't give ends the run at 69 with nothing asked.
for list in machines sessions; do
	fresh
	listing "$one"
	touch "$WORK/no-$list"
	run --all
	ends 69 "no list of $list"
	grep -qF "the node's list of $list can't be read" "$WORK/err" ||
		fail "no list of $list: it isn't said"
	asked_nothing "no list of $list"
done

# No session on the machine is said, and ends well.
fresh
away=$(session tern heron Q-TWO)
listing "$away"
run --all
ends 0 "an empty machine"
says "no session stands on kestrel by the list" "an empty machine"
asked_nothing "an empty machine"

echo "empties-a-machine: every case held"
