#!/usr/bin/env bash
# Holds empties/a-machine.sh to whom it asks and where it lands them: a
# session a terminal is joined to is passed over with its reason and
# never asked, one in a turn or with a command out is asked as any
# other, one the person spoke to is asked after the others, one with
# something standing to them is asked only onto a machine that says it
# lays that again, one that holds a to-do only they can say is done
# is asked onto none, a machine that isn't fit is refused at 77 before
# anything is asked, a node whose own machine another made, asked to
# empty a machine whose node is from before it answers of its own
# sessions, judges nothing, the run ending 78, and a landing machine
# at work on over half its cores is landed on no more for now. How a
# session asked is moved is held in empties-a-machine.sh.
#
# Usage: tests/empties-a-machine-asks.sh EMPTIES [NODE [KIT]]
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
long_ago=$(date -u -d '2 days ago' +%Y-%m-%dT%H:%M:%S.123Z)

# Each session the person is at, or that can't be read, is passed over
# with its reason, and nothing is asked of it.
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
passed_over "a terminal joined" "a terminal is joined to it" '{"window":"w1"}'
passed_over "no presence listed" \
	"its presence isn't in the list, so what it is at can't be read" '{"presence":null}'
# One in a turn and one with a command out are asked as any other,
# at once: its harness lets the turn it is on end before it carries
# and refuses a carry that would lose a command of its own, so this
# program looks for neither and says nothing of either.
# CASE, then what is laid over skiff.
asked_as_any() {
	local it
	fresh
	it=$(session skiff kestrel Q-ONE "$2")
	listing "$it"
	run --only skiff
	ends 0 "$1"
	ordered "share Q-ONE carry Q-ONE" "$1"
	says "moved skiff to osprey" "$1"
	never_says "passes over skiff" "$1"
	never_says "a long build" "$1"
}
asked_as_any "in a turn" '{"state":"busy"}'
asked_as_any "busy by its presence" '{"presence":{"busy":true}}'
asked_as_any "a command out" '{"presence":{"waits":[{"label":"a long build"}]}}'
asked_as_any "a command out beside one laid again" \
	'{"presence":{"waits":[{"label":"a watch","laidAgain":true},{"label":"a long build"}]}}'
asked_as_any "commands out that are no list" '{"presence":{"waits":"a long build"}}'
asked_as_any "in a turn with a command out" \
	'{"state":"busy","presence":{"busy":true,"waits":[{"label":"a long build"}]}}'
# One with a question, an approval or a block standing to the person
# is passed over, named or not, where the landing machine doesn't say
# a carry onto it lays that again: such a carry doesn't bring it
# across as the one it was, and the person would be rung for it a
# second time. No word of this program asks past it. What is standing
# to nobody, or to another than the person, keeps no session.
lays_not="which osprey doesn't say it lays again"
for kind in question:"a question" approval:"an approval" blocked:"a block"; do
	passed_over "${kind#*:} standing" "it has ${kind#*:} standing to the person, $lays_not" \
		"{\"presence\":{\"wanting\":[{\"kind\":\"note\",\"forPerson\":true},
			{\"kind\":\"${kind%%:*}\",\"forPerson\":true,\"said\":\"which?\"}]}}"
done
passed_over "what stands that is no list" \
	"what it has standing to the person can't be read" \
	'{"presence":{"wanting":{"kind":"question","forPerson":true}}}'
passed_over "what stands that holds no object" \
	"what it has standing to the person can't be read" '{"presence":{"wanting":["question"]}}'
# A session may say what it asks the person as the one thing it wants
# (`wants`), in its presence or in its record, and list nothing under
# `wanting`, or only what is the person's to answer no way: it is
# kept all the same, by its kind, as something where the kind is
# another, and as unread where it is no object.
sensed='"wanting":[{"kind":"sense","forPerson":null}]'
passed_over "an approval said as the one it wants" \
	"it has an approval standing to the person, $lays_not" \
	'{"presence":{"wants":{"kind":"approval","id":"approval@2026-01-02T03:04:05.000Z"}}}'
passed_over "a question it wants, beside what it senses" \
	"it has a question standing to the person, $lays_not" \
	"{\"presence\":{$sensed,\"wants\":{\"kind\":\"question\"}}}"
passed_over "a block its record says it wants" \
	"it has a block standing to the person, $lays_not" '{"wants":{"kind":"blocked"}}'
passed_over "one it wants of another kind" \
	"it has something standing to the person, $lays_not" '{"presence":{"wants":{"kind":"look"}}}'
passed_over "one it wants that is no object" \
	"what it has standing to the person can't be read" '{"presence":{"wants":"approval"}}'
# One that holds a to-do only the person can say is done (an entry of its
# presence's `toDos` known done by them) is passed over, named or
# not, and so is one whose list is no list or holds what is no
# object, since one of those may be theirs to say.
to_say='{"quest":"Q-ONE","id":"b","done":"person"}'
by_check='{"quest":"Q-ONE","id":"a","done":"check"}'
holds="it holds a to-do only the person can say is done"
passed_over "a to-do only the person can say is done" "$holds" \
	"{\"presence\":{\"toDos\":[$by_check,$to_say]}}"
passed_over "to-dos that are no list" \
	"the to-dos it holds for the person can't be read" "{\"presence\":{\"toDos\":$to_say}}"
passed_over "to-dos that hold no object" \
	"the to-dos it holds for the person can't be read" '{"presence":{"toDos":["person"]}}'
# One whose to-dos are all known done by a check or a signal, or that
# lists none, holds nothing for the person to say and is asked.
by_signal='{"quest":"Q-ONE","id":"c","done":"signal:boot"}'
asked_as_any "to-dos known done by a check or a signal" \
	"{\"presence\":{\"toDos\":[$by_check,$by_signal]}}"
asked_as_any "an empty list of to-dos" '{"presence":{"toDos":[]}}'
fresh
asking=$(session skiff kestrel Q-ONE \
	'{"presence":{"wanting":[{"kind":"question","forPerson":true}]}}')
listing "$asking"
run --all --with-waits
ends 0 "a question standing, with waits asked for"
closes "passes over skiff: it has a question standing to the person, $lays_not" \
	"a question standing, with waits asked for"
asked_nothing "a question standing, with waits asked for"
# Where the landing machine's line says a carry onto it lays again
# what stands to the person (`wants` is `true`), such a session is
# asked, whether or not what stands can be read. A line that says so
# in a word, by a number or not at all is one that lays none again.
# What is laid over a machine whose line says WANTS of it.
keeps() {
	jq -nc --argjson wants "$1" \
		'{declared: {carry_takes: ({takes: 1, roomTrees: true, wants: $wants} | tojson)}}'
}
# CASE, what osprey's line says of it and what stands on skiff; the
# list holds any session named after.
standing_onto() {
	local line landing it
	fresh
	line=$(keeps "$2")
	landing=$(machine osprey "$line")
	made "$kestrel" "$landing"
	it=$(session skiff kestrel Q-ONE "{\"presence\":{\"wanting\":$3}}")
	listing "$it" "${@:4}"
	run --all
	ends 0 "$1"
}
for stands in '[{"kind":"question","forPerson":true}]' '{"kind":"question"}' '["question"]'; do
	standing_onto "onto a machine that lays again what stands: $stands" true "$stands"
	says "moved skiff to osprey" "onto a machine that lays again what stands: $stands"
done
for wants in '"true"' 1 false null; do
	standing_onto "onto a machine whose line says $wants of what stands" "$wants" \
		'[{"kind":"approval","forPerson":true}]'
	closes "passes over skiff: it has an approval standing to the person, $lays_not" \
		"onto a machine whose line says $wants of what stands"
	asked_nothing "onto a machine whose line says $wants of what stands"
done
# What the landing machine says of it is read again before each
# session: one that says so no more by a session's own asking is
# landed on by none with something standing.
other=$(session tern kestrel Q-TWO)
fresh
line=$(keeps true)
landing=$(machine osprey "$line")
made "$kestrel" "$landing"
asking=$(session skiff kestrel Q-ONE \
	'{"presence":{"driven":true,"wanting":[{"kind":"blocked","forPerson":true}]}}')
listing "$asking" "$other"
echo '.Ok.Machines |= map(.declared.carry_takes = ({takes: 1, roomTrees: true} | tojson))' \
	>"$WORK/machines-after-carry"
run --all
ends 0 "a machine that says so no more"
ordered "share Q-TWO carry Q-TWO" "a machine that says so no more"
no_more="passes over skiff: it has a block standing to the person, $lays_not"
closes "$no_more, read again before its asking" \
	"a machine that says so no more"
# One that holds a to-do only the person can say is done stays where the
# to-do was raised whatever the landing machine says it lays again,
# and keeps the others of its quest with it.
fresh
line=$(keeps true)
landing=$(machine osprey "$line")
made "$kestrel" "$landing"
holding=$(session skiff kestrel Q-ONE "{\"presence\":{\"toDos\":[$to_say]}}")
mate=$(session wren kestrel Q-ONE)
listing "$holding" "$mate" "$other"
run --all
ends 0 "a to-do, onto a machine that lays again what stands"
ordered "share Q-TWO carry Q-TWO" "a to-do, onto a machine that lays again what stands"
closes "passes over skiff: $holds" "a to-do, onto a machine that lays again what stands"
closes "passes over wren: its quest goes whole, and skiff of it is passed over: $holds" \
	"a to-do, onto a machine that lays again what stands"

# One the person spoke to is passed over for that never: it is asked
# after the others, said with why, as one they spoke to inside a day
# and as one whose word of when can't be read, and after one they
# drive and didn't speak to. Named alone, it is asked all the same.
# CASE and why it is asked after the others, then what its presence
# says of when.
asked_last() {
	local it
	fresh
	it=$(session skiff kestrel Q-ONE "{\"presence\":{\"spoken_at\":\"$3\"}}")
	listing "$it" "$4"
	run --all
	ends 0 "$1"
	ordered "share Q-TWO carry Q-TWO share Q-ONE carry Q-ONE" "$1"
	closes "asks skiff after the others: $2" "$1"
	never_says "asks tern after the others" "$1"
	says "moved skiff to osprey" "$1"
}
driven=$(session tern kestrel Q-TWO "{\"presence\":{\"driven\":true,\"spoken_at\":\"$long_ago\"}}")
asked_last "spoken to lately" "the person spoke to it inside a day" "$lately" "$driven"
asked_last "spoken to at no time that reads" "when the person spoke to it can't be read" \
	lately "$driven"
fresh
spoken=$(session skiff kestrel Q-ONE "{\"presence\":{\"spoken_at\":\"$lately\"}}")
listing "$spoken"
run --only skiff
ends 0 "spoken to lately and named"
says "moved skiff to osprey" "spoken to lately and named"
fresh
listing "$spoken"
run --all --dry
ends 0 "dry, one spoken to lately"
after="after the others: the person spoke to it inside a day"
closes "then carry skiff there (driven: false), $after" \
	"dry, one spoken to lately"
asked_nothing "dry, one spoken to lately"
fresh
wants='[{"kind":"question","forPerson":false},{"kind":"question"},
	{"kind":"note","forPerson":true}]'
free=$(session skiff kestrel Q-ONE "{\"presence\":{\"wanting\":$wants}}")
listing "$free"
run --all
ends 0 "nothing standing to the person"
says "moved skiff to osprey" "nothing standing to the person"
fresh
free=$(session skiff kestrel Q-ONE '{"presence":{"wanting":[]}}')
listing "$free"
run --all
ends 0 "an empty list of what stands"
says "moved skiff to osprey" "an empty list of what stands"
passed_over "no quest" "it has no quest" '{}' -
whole="its quest goes whole, and tern of it on this machine isn't named: name it too"
passed_over "a second of its quest beside it" "$whole" '{}' Q-ONE "$beside"
passed_over "a second of its quest elsewhere" \
	"its quest has a session on a second machine" '{}' Q-ONE "$elsewhere"

# One of its quest that ended is no session a carry would find, on
# this machine or a second: a helper that ended on another machine
# would else keep its quest's one session from every carry. So the
# one that runs is asked, and the ended one is
# passed over as itself and asked nothing. One that ended and waits
# parked for its holder to start it again is still there to carry,
# and keeps the other from a carry as one that runs does.
# CASE, then the ended session listed beside skiff.
asked_beside() {
	fresh
	listing "$one" "$2"
	run --all
	ends 0 "$1"
	ordered "share Q-ONE carry Q-ONE" "$1"
	says "moved skiff to osprey" "$1"
	never_says "passes over skiff" "$1"
}
gone='{"state":"ended","presence":{"state":"listening"}}'
gone_beside=$(session tern kestrel Q-ONE "$gone")
gone_elsewhere=$(session tern heron Q-ONE "$gone")
unsaid_elsewhere=$(session tern heron Q-ONE '{"state":"ended","presence":null}')
case="an ended one of its quest beside it"
asked_beside "$case" "$gone_beside"
says "passes over tern: it ended and waits for no start, so a carry would find none of it" \
	"$case"
case="an ended one of its quest elsewhere"
asked_beside "$case" "$gone_elsewhere"
never_says "tern" "$case"
asked_beside "an ended one of its quest that says no presence" "$unsaid_elsewhere"
parked='{"state":"ended","presence":{"state":"parked"}}'
parked_beside=$(session tern kestrel Q-ONE "$parked")
parked_elsewhere=$(session tern heron Q-ONE "$parked")
passed_over "a parked one of its quest beside it" "$whole" '{}' Q-ONE "$parked_beside"
passed_over "a parked one of its quest elsewhere" \
	"its quest has a session on a second machine" '{}' Q-ONE "$parked_elsewhere"

# One spoken to more than a day ago and one with any command out are
# asked, and --with-waits is taken still and changes nothing. So is
# one whose harness says what it leases:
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
ends 0 "the word for waits, taken still"
says "moved skiff to osprey" "the word for waits, taken still"
bash "$empties" --help >"$WORK/out" || fail "its help: it ended $?"
says "  --with-waits       taken and changes nothing: a session" "its help"

# The machine a person works at says no `arrives_fenced`, and its
# sessions are moved off it all the same where it declares the unit
# they leave by: its own node carries each on at that unit's asking.
fresh
worked_at=$(machine kestrel '{"declared":{"arrives_fenced":null,"leaves_by":"mover.service"}}')
made "$worked_at" "$osprey"
listing "$one"
run --all
ends 0 "a machine left that declares the unit its sessions leave by"
says "moved skiff to osprey" "a machine left that declares the unit its sessions leave by"

# A machine that isn't fit is refused at 77 before anything is asked:
# the one left not ready or older than this carry, the landing one not
# listed, not ready, older, carrying a taint whose effect is `never`,
# not saying that a carry onto it lays a session's trees, lacking
# something, over or saturated.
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
older="its system doesn't declare \`arrives_fenced\`; switch it to a system that does first"
unfit "the machine left stopping" \
	"$left_be it is stopping, not ready; ask again once \`mycelium machines\` says it is" \
	kestrel '{"state":"stopping"}'
unfit "the machine left older" "$left_be $older" \
	kestrel '{"declared":{"arrives_fenced":false}}'
unfit "the machine left naming no unit its sessions leave by" "$left_be $older" \
	kestrel '{"declared":{"arrives_fenced":null,"leaves_by":""}}'
unfit "the machine left saying the unit as no name" "$left_be $older" \
	kestrel '{"declared":{"arrives_fenced":null,"leaves_by":true}}'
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
unfit "the landing machine saying only the unit its sessions leave by" \
	"$takes_none $older, or name another" \
	osprey '{"declared":{"arrives_fenced":null,"leaves_by":"mover.service"}}'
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
# What a carry onto a machine takes is that machine's own line, a word
# the list hands on as it was said. A session's carry reads it as
# laying its trees only where it is an object of 400 characters or
# fewer whose `takes` is the number 1 and whose `roomTrees` is `true`,
# so the program holds a landing machine to the same.
says_none="$takes_none it doesn't say what a carry onto it takes,"
lays_none="$takes_none it doesn't say a carry onto it lays a session's trees,"
would_refuse="so a session holding a tree would refuse to land there; name a machine that says it"
# What is laid over a machine that says SAID of what a carry takes.
takes() {
	jq -nc --arg said "$1" '{declared: {carry_takes: $said}}'
}
# CASE and what it says, where the landing machine's line is SAID.
taking() {
	local line
	line=$(takes "$3")
	unfit "$1" "$2" osprey "$line"
}
unfit "the landing machine saying nothing of what a carry takes" \
	"$says_none $would_refuse" osprey '{"declared":{"carry_takes":null}}'
taking "the landing machine saying it in an empty word" "$says_none $would_refuse" ""
taking "the landing machine saying it is unsaid" "$says_none $would_refuse" unsaid
taking "the landing machine saying a carry lays no tree" \
	"$lays_none $would_refuse" '{"takes":1,"roomTrees":false}'
taking "the landing machine saying it lays trees in a word" \
	"$lays_none $would_refuse" '{"takes":1,"roomTrees":"true"}'
taking "the landing machine saying it by another count" \
	"$lays_none $would_refuse" '{"takes":2,"roomTrees":true}'
taking "the landing machine saying its count in a word" \
	"$lays_none $would_refuse" '{"takes":"1","roomTrees":true}'
taking "the landing machine saying what is no object" "$lays_none $would_refuse" '[1,true]'
taking "the landing machine saying what doesn't read" \
	"$lays_none $would_refuse" 'takes 1, roomTrees true'
unfit "the landing machine saying only that it does" \
	"$lays_none $would_refuse" osprey '{"declared":{"carry_takes":true}}'
unfit "the landing machine saying only that it doesn't" \
	"$says_none $would_refuse" osprey '{"declared":{"carry_takes":false}}'
long=$(jq -nc '{takes: 1, roomTrees: true, more: ("a" * 363)}')
taking "the landing machine saying it past 400 characters" "$lays_none $would_refuse" "$long"
unfit "the landing machine lacking" \
	"$takes_none a session there would lack a fence; name a machine that lacks nothing" \
	osprey '{"room":{"lacks":["a fence"]}}'
unfit "the landing machine over" \
	"$takes_none it is over or saturated; name another, or ask again once it isn't" \
	osprey '{"room":{"over":["memory"]}}'
unfit "the landing machine saturated" \
	"$takes_none it is over or saturated; name another, or ask again once it isn't" \
	osprey '{"room":{"saturated":true}}'

# A worker's node is told some sessions of other machines without
# what they hold for the person, so where the machine left runs a
# node from before it answers of its own sessions (one that answers
# is held in empties-a-machine-whole.sh), a run that asks a worker's
# node judges
# nothing: it reads the list of machines, whose first is the node's
# own, asks the machine left once, says which machine made the
# node's own and where to run, and ends 78 with no list of sessions
# read, nothing given, carried or cordoned. The machines named are
# read for none of it: the node's own may be the machine left, and
# at the node of the machine that made both the run goes as it did.
by_harrier='{"made_by":"harrier"}'
made_kestrel=$(machine kestrel "$by_harrier")
made_osprey=$(machine osprey "$by_harrier")
not_here="a worker, is told them cut short, so nothing is judged here; run this on"
older="kestrel's node is from before it answers of its own sessions and"
# The node was asked for its list of machines once and the machine
# left of its own sessions once, and nothing else.
asked_machines_alone() {
	local got
	got=$(tr '\n' '|' <"$WORK/calls")
	[[ "$got" == "machines -o json|sessions --on kestrel -o json|" ]] ||
		fail "$1: it asked the node «$got»"
}
# CASE and what its last line says, then the list of machines, the
# node's own first. The run is asked with the words `with` holds, and
# a file of taints stands for it to name, which is left as it was.
with=(--all)
not_judged() {
	local of=$1 line=$2 taints
	shift 2
	fresh
	made "$@"
	listing "$one"
	echo "mycelium: kestrel's node is from before the ask" >"$WORK/older-there"
	echo "osprey passed-over work disk at 63% or over" >"$WORK/taints"
	run "${with[@]}"
	ends 78 "$of"
	closes "$line" "$of"
	asked_machines_alone "$of"
	never_says "skiff" "$of"
	taints=$(tr '\n' '|' <"$WORK/taints")
	[[ "$taints" == "osprey passed-over work disk at 63% or over|" ]] ||
		fail "$of: the file of taints holds «$taints»"
}
merlin=$(machine merlin "$by_harrier")
by_merlin="$older merlin, $not_here harrier"
not_judged "a worker's node asked" "$by_merlin" "$merlin" "$made_kestrel" "$made_osprey"
not_judged "a worker's node asked of its own machine" \
	"$older kestrel, $not_here harrier" "$made_kestrel" "$made_osprey"
not_judged "a worker's node asked of machines that name no maker" \
	"$by_merlin" "$merlin" "$kestrel" "$osprey"
# A maker said in a word that is no machine's name is a maker all the
# same, and the word is not said on.
for maker in 7 '""' false '{"name":"harrier"}' '"harrier, or so"'; do
	unnamed=$(machine merlin "{\"made_by\":$maker}")
	not_judged "a worker's node whose maker is said as $maker" \
		"$older merlin, $not_here the machine that made it" \
		"$unnamed" "$made_kestrel" "$made_osprey"
done
with=(--only skiff)
not_judged "a worker's node asked for one session" \
	"$by_merlin" "$merlin" "$made_kestrel" "$made_osprey"
with=(--all --dry)
not_judged "a worker's node asked dry" "$by_merlin" "$merlin" "$made_kestrel" "$made_osprey"
never_says "would" "a worker's node asked dry"
# It cordons nothing: no act is asked, and no line is laid.
with=(--all --cordons "$WORK/taints")
not_judged "a worker's node asked to cordon" \
	"$by_merlin" "$merlin" "$made_kestrel" "$made_osprey"
# The node of the machine that made both says no maker of its own, in
# no word or as none, and empties one of them onto the other.
for own in '{}' '{"made_by":null}'; do
	fresh
	harrier=$(machine harrier "$own")
	made "$harrier" "$made_kestrel" "$made_osprey"
	listing "$one"
	echo "mycelium: kestrel's node is from before the ask" >"$WORK/older-there"
	run --all
	ends 0 "the node of the machine that made both, its maker said as $own"
	says "moved skiff to osprey" "the node of the machine that made both, its maker said as $own"
	never_says "nothing is judged here" \
		"the node of the machine that made both, its maker said as $own"
done

# A taint of any other effect on the landing machine refuses nothing.
fresh
dear=$(machine osprey "{\"declared\":{\"taints\":[$rather]}}")
made "$kestrel" "$dear"
listing "$one"
run --all
ends 0 "the landing machine tainted prefer_not"
says "moved skiff to osprey" "the landing machine tainted prefer_not"

# What a carry takes is asked of the landing machine alone, at 400
# characters as under them, and whatever else its line says.
fresh
silent=$(machine kestrel '{"declared":{"carry_takes":null}}')
made "$silent" "$osprey"
listing "$one"
run --all
ends 0 "the machine left saying nothing of what a carry takes"
says "moved skiff to osprey" "the machine left saying nothing of what a carry takes"

fresh
full=$(jq -nc '{takes: 1, roomTrees: true, more: ("a" * 362)}')
((${#full} == 400)) || fail "the line meant to be 400 characters is ${#full}"
line=$(takes "$full")
landing=$(machine osprey "$line")
made "$kestrel" "$landing"
listing "$one"
run --all
ends 0 "the landing machine saying it in 400 characters"
says "moved skiff to osprey" "the landing machine saying it in 400 characters"

# Asked dry, a landing machine is held to the same, so no dry run says
# it would carry a session onto a machine its carry would refuse.
fresh
line=$(takes '{"takes":1,"roomTrees":false}')
landing=$(machine osprey "$line")
made "$kestrel" "$landing"
listing "$one"
run --all --dry
ends 77 "dry onto a machine saying a carry lays no tree"
closes "$lays_none $would_refuse" "dry onto a machine saying a carry lays no tree"
asked_nothing "dry onto a machine saying a carry lays no tree"

# A landing machine at work on over half its cores takes no landing
# for now: nothing is asked, each session is passed over with how
# busy it is, and the run ends 75 saying when to ask again. At a half, or
# saying how busy it is in a word or not at all, it is landed on.
# What is laid over a machine that is BUSY.
at_work() {
	jq -nc --argjson busy "$1" '{cpu: {cores: 16, busy: $busy}}'
}
fresh
line=$(at_work 0.63)
landing=$(machine osprey "$line")
made "$kestrel" "$landing"
listing "$one" "$other"
run --all
ends 75 "a landing machine at work"
at_it="osprey is at work on 0.63 of its cores, and nothing lands past a half"
closes "passes over skiff: $at_it" "a landing machine at work"
closes "passes over tern: $at_it" "a landing machine at work"
closes "left: skiff (Q-ONE): $at_it" "a landing machine at work"
closes "left: tern (Q-TWO): $at_it" "a landing machine at work"
short="ask again once osprey is at work on half its cores or fewer"
closes "stopped short for a landing machine at work: $short" \
	"a landing machine at work"
asked_nothing "a landing machine at work"
for busy in 0.5 '"0.9"' null; do
	fresh
	line=$(at_work "$busy")
	landing=$(machine osprey "$line")
	made "$kestrel" "$landing"
	listing "$one"
	run --all
	ends 0 "a landing machine that says $busy of its work"
	says "moved skiff to osprey" "a landing machine that says $busy of its work"
done

# Named a file of whom the person typed to inside the day, the program
# reads that from the file alone: a session it names is asked after
# the others whatever its presence says, in any case of its letters,
# and one it doesn't name is asked in its turn though its presence
# says it was spoken to lately, at no time that reads, or never.
# The file holds these lines: the time it was read, then an address each.
typed() {
	printf '%s\n' "$@" >"$WORK/typed"
}
read_now=$(date -u +%Y-%m-%dT%H:%M:%S.250Z)
fresh
typed "$read_now" tern Skiff
listing "$free"
run --only skiff --typed-to "$WORK/typed"
ends 0 "named in the list of whom the person typed to"
closes "asks skiff after the others: the person spoke to it inside a day" \
	"named in the list of whom the person typed to"
says "by $WORK/typed of $read_now the person typed in a day to: TERN SKIFF" \
	"named in the list of whom the person typed to"
says "moved skiff to osprey" "named in the list of whom the person typed to"
# CASE, then what skiff's presence says, and the words asked with.
unnamed() {
	local it
	fresh
	typed "$read_now" "${@:4}"
	it=$(session skiff kestrel Q-ONE "{\"presence\":$2}")
	listing "$it"
	run "$3" --typed-to "$WORK/typed"
	ends 0 "$1"
	says "moved skiff to osprey" "$1"
	never_says "after the others" "$1"
}
unnamed "spoken to lately by its presence, and not in the list" \
	"{\"spoken_at\":\"$lately\"}" --all tern
unnamed "spoken to at no time that reads, and not in the list" '{"spoken_at":"lately"}' --all tern
unnamed "driven and saying no time, with a list of nobody" '{"driven":true}' --all
says "the person typed in a day to: nobody" "driven and saying no time, with a list of nobody"

# A file that can't be read, opens with no time in UTC, was read in a
# time to come or over six hours ago, or holds a line that is no
# address, is asked wrongly: the run ends 64 and asks the node
# nothing, dry or not, so a broken file never reads as nobody.
opens="empties-a-machine: --typed-to wants the time it was read, then an address a line;"
# CASE and what it says of the file, then the file's lines; none for no file.
mistyped() {
	fresh
	if (($# > 2)); then
		typed "${@:3}"
	fi
	listing "$free"
	run --all --dry --typed-to "$WORK/typed"
	ends 64 "$1"
	grep -qxF "$opens $WORK/typed $2" "$WORK/err" || fail "$1: it isn't told «$2»"
	[[ ! -e "$WORK/calls" ]] || fail "$1: the node was asked"
}
ahead=$(date -u -d '1 hour' +%Y-%m-%dT%H:%M:%SZ)
old=$(date -u -d '6 hours ago 1 minute ago' +%Y-%m-%dT%H:%M:%SZ)
no_time="opens with no time in UTC, as 2026-01-02T03:04:05Z"
mistyped "a list that is no file" "is no file that can be read"
mistyped "a list opening with an empty line" "$no_time" ""
mistyped "a list opening with an address" "$no_time" skiff
mistyped "a list read at a time not in UTC" "$no_time" "${read_now%Z}+00:00"
mistyped "a list read at no day there is" "$no_time" "2026-02-31T03:04:05Z"
mistyped "a list read in a time to come" "says it was read at $ahead, which is yet to come" \
	"$ahead"
mistyped "a list read over six hours ago" \
	"was read at $old, over six hours ago; read it again" "$old" skiff
mistyped "a list holding two addresses on a line" "holds a line that is no address" \
	"$read_now" "skiff tern"
mistyped "a list holding an empty line" "holds a line that is no address" "$read_now" "" skiff
# One read inside six hours is taken.
inside=$(date -u -d '5 hours ago 59 minutes ago' +%Y-%m-%dT%H:%M:%SZ)
fresh
typed "$inside" tern
listing "$free"
run --all --typed-to "$WORK/typed"
ends 0 "a list read inside six hours"
says "moved skiff to osprey" "a list read inside six hours"

echo "empties-a-machine-asks: every case held"
