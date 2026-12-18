#!/usr/bin/env bash
# Holds empties/a-machine.sh to whose word it judges the sessions of
# the machine left by: that machine's own node's, asked through the
# node the run asks, since a node is told another machine's sessions
# cut to what routing reads. A session that machine's node says a
# terminal is joined to, or holds a question for the person, stays
# whatever the node asked was told of it; a machine that refuses the
# ask, is out of reach or runs a node from before the ask has nothing
# judged, cordoned, given or carried, and the run ends 78, on any
# node; so has one asked by a mycelium that is itself from before the
# ask; and one that stops answering as the run goes is asked nothing
# more.
#
# Usage: tests/empties-a-machine-whole.sh EMPTIES [NODE [KIT]]
#
# NODE and KIT are as empties-a-machine-asks.sh takes them.
set -euo pipefail

# The kit may be handed in by its store path; shellcheck reads it from here.
# shellcheck source=SCRIPTDIR/empties-a-machine-kit.sh
. "${3:-$(dirname "$0")/empties-a-machine-kit.sh}" "$1" \
	"${2:-$(dirname "$0")/a-node-an-emptying-asks.sh}"

# The node asked is told each session of kestrel as a worker's node
# is told one of another machine it doesn't work with: who it is and
# where, and nothing of its window, of when the person spoke, of what
# it has standing to them or of a carry asked of it.
cut_short() {
	cat >"$WORK/told-as" <<'EOF'
.Ok.Sessions |= map(if .machine == "kestrel"
	then {id, address, machine, quest, state, presence: {busy: (.presence.busy // false)}}
	else . end)
EOF
}
by_harrier='{"made_by":"harrier"}'
# The node asked is merlin's, a machine harrier made as it made the
# two the run names.
at_a_workers_node() {
	local merlin made_kestrel made_osprey
	merlin=$(machine merlin "$by_harrier")
	made_kestrel=$(machine kestrel "$by_harrier")
	made_osprey=$(machine osprey "$by_harrier")
	made "$merlin" "$made_kestrel" "$made_osprey"
	cut_short
}
# What the node was asked, a call a line, joined by a bar.
calls() {
	tr '\n' '|' <"$WORK/calls"
}

question='{"presence":{"wanting":[{"kind":"question","forPerson":true}]}}'
holding=$(session skiff kestrel Q-ONE "$question")
joined=$(session tern kestrel Q-TWO '{"window":"w1"}')
free=$(session wren kestrel Q-THREE)
to_say='{"presence":{"toDos":[{"quest":"Q-FOUR","id":"b","done":"person"}]}}'
owing=$(session gull kestrel Q-FOUR "$to_say")

# A fresh judgement of one session needs its whole hypha across
# machines, but should not parse every other session a second time.
# Count the records handed to the judge, not the seconds that takes.
fresh
cut_short
swift=$(session swift kestrel Q-ONE)
kite=$(session kite merlin Q-ONE)
stork=$(session stork merlin Q-TWO)
listing "$holding" "$joined" "$swift" "$kite" "$stork"
(
	from=kestrel to=osprey asks=(mycelium) state=$WORK/state
	all=1 named='[]' typed=null tab=$'\t' to_wants=0
	# shellcheck source=SCRIPTDIR/../empties/judges.sh
	. "$(dirname "$empties")/judges.sh"
	answer=$(judged_now id-skiff)
	[[ "$answer" == "pass${tab}its hypha has a session on a second machine" ]] ||
		fail "kite on merlin should keep skiff on kestrel, got $answer"
	judged() {
		jq -c '[.Ok.Sessions[].address] | sort' >"$WORK/judged"
	}
	judged_now id-skiff >/dev/null
	[[ $(<"$WORK/judged") == '["kite","skiff","swift"]' ]] ||
		fail "checking skiff again should judge only its whole hypha, got $(<"$WORK/judged")"
)

# A worker's node is told kestrel's sessions cut short, and judges
# each by what kestrel's own node says of it: one holding a question
# for the person, one a terminal is joined to and one holding a
# to-do only the person can say is done stay, each with its reason,
# and one that holds nothing is moved.
case="a worker's node, the machine left answering"
fresh
at_a_workers_node
listing "$holding" "$joined" "$owing" "$free"
run --all
ends 0 "$case"
says "passes over skiff: it has a question standing to the person, which osprey doesn't say \
it lays again" "$case"
says "passes over tern: a terminal is joined to it" "$case"
says "passes over gull: it holds a to-do only the person can say is done" "$case"
says "moved wren to osprey" "$case"
ordered "share Q-THREE carry Q-THREE" "$case"
never_says "nothing is judged" "$case"

# The node of the machine that made both is told each whole, and
# judges by kestrel's own word all the same: what it was told is not
# what decides.
case="the maker's node told a session cut short"
fresh
cut_short
listing "$holding" "$joined"
run --all
ends 0 "$case"
says "passes over skiff: it has a question standing to the person" "$case"
says "passes over tern: a terminal is joined to it" "$case"
asked_nothing "$case"

# What a session's presence says in a shape no reader takes, its own
# machine's node says as `unread` in that key's place, and one that
# says nothing there has the key left out. The two are judged apart:
# one whose word of what stands to the person, or of the to-dos it
# holds for them, is unread stays, one whose word of when the person
# spoke is unread is asked after the others, and one that says none
# of them is asked first and moved.
case="a key unread and a key left out"
fresh
cut_short
standing=$(session skiff kestrel Q-ONE '{"presence":{"wanting":"everything it has"}}')
spoken=$(session tern kestrel Q-TWO '{"presence":{"spoken_at":"yesterday at noon"}}')
unlisted=$(session gull kestrel Q-FOUR '{"presence":{"toDos":"one or two"}}')
listing "$standing" "$spoken" "$unlisted" "$free"
run --all
ends 0 "$case"
says "passes over skiff: what it has standing to the person can't be read" "$case"
says "passes over gull: the to-dos it holds for the person can't be read" "$case"
closes "asks tern after the others: when the person spoke to it can't be read" "$case"
never_says "asks wren after the others" "$case"
ordered "share Q-THREE carry Q-THREE share Q-TWO carry Q-TWO" "$case"
says "moved wren to osprey" "$case"
says "moved tern to osprey" "$case"

# A session that refused its carry says so in its presence, and its
# own machine's node says that without its why. Where the node asked
# was told nothing of that carry, the run says where the why is.
case="a refusal the node asked was told nothing of"
fresh
at_a_workers_node
listing "$free"
touch "$WORK/carry-refuses.Q-THREE"
run --all
ends 0 "$case"
closes "passes over wren: it refused its carry to osprey, and nothing moved: why it refused \
is in its own record on kestrel" "$case"
never_says "it is in a turn" "$case"

# A machine that refuses the ask, or that no link reaches, has its
# sessions judged by nobody: the run says why in the node's own
# words and ends 78, having read no list of sessions and cordoned,
# given and carried nothing, dry or not, on any node.
refusal="kestrel is reached by no link here now and none is dialled for this, so its sessions"
refusal+=" are unread and an emptying leaves it as it is; ask again once \`mycelium machines\`"
refusal+=" says a link reaches it"
# How the stand-in ends the ask: the mark it reads, which holds
# what it says as it does.
mark=no-sessions-on
# CASE, then the words the run is asked with.
not_judged() {
	local of=$1 taints got
	shift
	echo "mycelium: $refusal" >"$WORK/$mark"
	listing "$free"
	echo "osprey passed-over work disk at 63% or over" >"$WORK/taints"
	run "$@"
	ends 78 "$of"
	closes "nothing is judged, and kestrel is left as it is: mycelium: $refusal" "$of"
	got=$(calls)
	[[ "$got" == "machines -o json|sessions --on kestrel -o json|" ]] ||
		fail "$of: it asked the node «$got»"
	never_says "wren" "$of"
	taints=$(tr '\n' '|' <"$WORK/taints")
	[[ "$taints" == "osprey passed-over work disk at 63% or over|" ]] ||
		fail "$of: the file of taints holds «$taints»"
}
fresh
not_judged "the machine left out of reach" --all
fresh
not_judged "the machine left out of reach, asked dry" --all --dry
never_says "would" "the machine left out of reach, asked dry"
fresh
not_judged "the machine left out of reach, asked to cordon" --all --cordons "$WORK/taints"
fresh
at_a_workers_node
not_judged "the machine left out of reach of a worker's node" --only wren

# A machine whose node is from before the ask was asked nothing of
# its sessions, and is left the same way: no node judges it by its
# own list, the node of the machine that made both no more than a
# worker's.
refusal="kestrel's node, or a link that reaches it, is from before it answers of its own"
refusal+=" sessions, so they can't be asked from here; \`mycelium sessions\` on kestrel says each"
mark=older-there
fresh
not_judged "the machine left from before the ask" --all
fresh
not_judged "the machine left from before the ask, asked dry" --all --dry
never_says "would" "the machine left from before the ask, asked dry"
fresh
not_judged "the machine left from before the ask, asked to cordon" \
	--all --cordons "$WORK/taints"
fresh
at_a_workers_node
not_judged "the machine left from before the ask, at a worker's node" --all

# One that says nothing as it refuses is left as it is all the same.
case="the machine left refusing in no words"
fresh
: >"$WORK/no-sessions-on"
listing "$free"
run --all
ends 78 "$case"
closes "nothing is judged, and kestrel is left as it is: its own node said nothing of why it \
answers none of its sessions" "$case"
asked_nothing "$case"

# A machine that answered as the run began and answers no more is
# asked nothing more: the run ends as it does where a list of the
# node's can't be read, and what the node asked says of that
# machine's sessions moves none.
case="the machine left answering no more"
fresh
echo 2 >"$WORK/no-sessions-on-at"
echo "mycelium: $refusal" >"$WORK/no-sessions-on-then"
listing "$free"
run --all
ends 69 "$case"
grep -qF "kestrel's own node no longer answers of its sessions, so nothing more is asked" \
	"$WORK/err" || fail "$case: it never said that kestrel answers no more"
asked_nothing "$case"

# A mycelium that is itself from before the ask takes no such word
# and ends on its usage, which says nothing of why. The run says
# that the `mycelium` on its path is from before the ask and judges
# nothing, on any node: none judges by its own list.
before="the \`mycelium\` on this run's path is from before it asks a machine of its own"
before+=" sessions, so run this with one that does"
# CASE: the node asked is as the case laid it.
unasked() {
	echo "unexpected argument '--on' found" >"$WORK/takes-no-on"
	listing "$holding" "$free"
	run --all
	ends 78 "$1"
	closes "nothing is judged, and kestrel is left as it is: $before" "$1"
	never_says "skiff" "$1"
	never_says "wren" "$1"
	never_says "unexpected argument" "$1"
	asked_nothing "$1"
}
fresh
unasked "a mycelium from before the ask, at a machine nobody made"
fresh
at_a_workers_node
unasked "a mycelium from before the ask, at a worker's node"

echo "empties-a-machine-whole: every case held"
