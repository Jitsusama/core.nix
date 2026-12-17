#!/usr/bin/env bash
# Moves the sessions of one machine made for agents onto another, four
# at a time at the most, by the node's own carry, so the machine left holds none
# and may be stopped by whatever stops machines. It stops and ends no
# machine itself, marks one only as cordoned (cordons.sh), and looks
# at no tree.
#
# Usage: a-machine.sh --from MACHINE --to MACHINE (--only ADDRESS... | --all)
#          [--dry] [--realm REALM] [--why WORDS] [--within SECONDS]
#          [--again SECONDS] [--at-once CARRIES] [--arrivals FOLDER]
#          [--with-waits] [--state FOLDER] [--typed-to FILE]
#          [--cordons FILE [--calls-off]]
#
# It asks `mycelium`, the first of that name on its path, and runs on
# the machine that made both machines, in the person's login or a unit
# of theirs, since only there may a quest be given to a machine.
# Asked of a worker's node, which is told some sessions without what
# they hold for the person, it judges nothing: it says which machine
# made the node's own and to run there, and ends 78 (judges.sh).
#
# For each session it asks, in turn: the quest is given to the landing
# machine (`share QUEST --to MACHINE --for-a-session --wait`), the
# carry is asked with a reason (`carry QUEST --to MACHINE --why WORDS`),
# which costs the session no turn, and asked again each two seconds,
# sixteen at the most, only where the machine left refuses it as one
# that hasn't heard of that gift, and the list of sessions is read
# each second for two minutes, then each five seconds, until it holds
# the session on the landing machine and on no other. Where a folder
# of arrivals is named, the arrival's file,
# QUEST/outbox.from-MACHINE/SESSION.arrival.json, must then say it
# came whole, in a file written since the carry was asked. The
# landing machine writes that file as the arrival starts too, saying
# it is under way: a session whose file says so is waited for an hour
# from its asking where the bound is shorter, since it stands there
# only once its arrival ended, and one whose file says it didn't come
# whole is waited for no longer. What
# that file says of the quest's scratch (`scratch`) is said under the
# move: the files and bytes that came, and each path that stayed on
# the machine left with its why, as one that may be needed or one
# that stays by design; a file that says nothing of it is
# said so. Four carries are out at once unless said (`--at-once`),
# each looked at beside the others (carries.sh), and one more is
# asked only once one came in. A carry not read back
# so, or one whose scratch its file says wasn't laid where the session
# landed, or says in a way that doesn't read, stops the asking: those
# still out are read back, and the run says which session and ends 1,
# so no more carries than are out at once are ever in doubt.
#
# A quest that ended is shared no longer by the machine that asks,
# so its giving ends saying so (`reason`, `ended`) and its carry is
# asked with no gift, made on the machine left's own word, and read
# back by the list alone, no row of its scratch kept (carries.sh).
#
# The node keeps a turn of the two machines for each carry until it
# sees that carry's session, as many as it says and an older node
# one. Refused one more while carries of its own are out, the run
# waits until one came in, asks again with no second row kept, and
# has no more out at once from there than were as it was refused.
# Refused so with none of its own out, it asks no other that time
# round. A turn the node keeps for the session's own quest is that
# session's carry still under way by the node, and stops no other's
# asking.
#
# Whether the machine left may be let go is said by what stayed on
# it, never by its disk. Each path that stayed and may be needed is
# kept as a row of `stayed-needed.tsv` under the state folder, and a
# scratch no file says came is kept whole: one of a session not read
# back, one its file says nothing of, or one moved with no folder of
# arrivals named. A why it writes opens «stayed: » or «not told: »,
# never as a row that ends one does. The run's last lines say the
# machine is not to be released while this run kept a row, and a file
# with no place for a session's rows, 4,096 in all, asks no session
# more and ends 69. As a run starts, a row that stands of a scratch
# whole or of its archive, of any machine, is ended where its
# session's arrival says its own pi laid it since (laid-late.sh).
#
# A session that says in its presence (`carry`) that it refused the
# carry asked of it is waited for no longer: it is passed over with
# its own why, and the next is asked, since the node lets the two
# machines go as it hears that word. A refusal stops no run at any
# count, and the end says how many were asked, how many of them
# refused and how many were not asked.
# Each carry is asked with how long its order stands (`--stands`,
# twenty minutes). Where the node's answer says until when it does,
# a session that refuses keeps the order and goes once nothing holds
# it: it is asked no other meanwhile, another is asked in its place,
# and it is looked at until it went, the time passed or the run ends,
# which takes the order back (carries.sh). A node that says no time
# is asked each time round.
#
# The run goes round its sessions again, a minute after it last began
# to, while one is left that a minute may free: one that refused its
# carry, one a landing machine at work kept back, and one whose
# carry the node refused for a turn it keeps or for a gift the
# machine left hadn't heard of. Each time round it judges every
# session from a list read then and asks those fit, so a session is
# asked once a minute at the most, for thirty minutes unless said
# (`--again`), which is the most it takes, so thirty times round at
# the most; under a minute each is asked once. A why is said again
# only where it changed. A carry the node still refuses for a turn it
# keeps the last time round ends the run 75: it keeps that turn an
# hour at the most for a carry it never sees end.
# At its bound the run says what the session says of its carry.
#
# A session is passed over, with a line saying why, and never forced:
# one a terminal is joined to, one with a question, an approval or a
# block standing to
# the person (`wanting`, `wants`) where the landing machine doesn't say a
# carry onto it lays that again (`wants`), which no word here asks
# past, one whose presence the list doesn't hold, one with no quest,
# one that ended and waits for no start, one whose quest has a
# session on a second machine (one that ended is none, unless it
# waits parked for its holder to start it again, and nor is one on
# the landing machine that this program asked a carry of), and
# one this program asked thirty times inside thirty
# minutes, which it keeps in `asked.tsv` under its state folder. One
# the person spoke to inside a day is passed over for that never: it
# is asked after the others each time round, as is one whose word of
# when can't be read and, asked for every session, one they wrote in
# that says no time, since that may be inside the day.
# Each is judged so three times: from the list the run first reads,
# from a list read just before its own asking, since a carry takes
# minutes and the person may sit down at a session
# while the ones before it move, and from a list read once its
# quest was given, which may take two minutes. Sessions the person
# doesn't drive are asked first. A later run asks a session passed
# over. The sessions of one quest on the machine go in one carry, as
# the node carries them, so they are judged as one (a-quest.sh): all
# are passed over where one is, and
# none goes where one of them wasn't named.
# One in a turn and one with a command out are asked as any other, at
# once: a session's harness lets the turn it is on end before it
# carries and refuses a carry that would lose a command of its own,
# and one that refuses is asked again as the run next goes round.
#
# Named a file (`--typed-to`), it reads whom the person spoke to
# inside the day from that alone: its first line the second it was
# read from their keys, then an address a line. A file read over six
# hours ago, or that doesn't read so, is asked wrongly.
#
# Neither machine is taken on trust. Both must be ready. The landing
# one must say `arrives_fenced`, and the one left that or the unit its
# sessions leave by (`leaves_by`), as the machine a person works at
# does. The landing one must carry no taint whose effect is `never`,
# say that a carry onto it lays a session's trees, lack nothing a
# session needs and be neither over nor saturated, read again before
# each session; where it stops taking arrivals the run stops asking.
# At work on over half its cores (`cpu.busy`) it is landed on no more
# for now: the run waits for a carry of its own to come in and reads
# it again, or, with none out, passes the session over as one a minute
# may free, and ends 75 where the last time round leaves one so.
#
# Asked with a word it doesn't take, or without two machines and which
# sessions, it ends 64 and asks nothing. Where a machine is not fit it
# ends 77, where a list of the node's can't be read, or is answered
# with no list in it, 69, stopped short for a turn the node
# keeps, 75, and asked of a worker's node, 78. It reads seven
# parts of itself from its own folder (judges.sh, reads-back.sh,
# ends.sh, carries.sh, a-quest.sh, laid-late.sh and cordons.sh),
# and one it can't read ends it 69 with nothing asked. Its last
# lines count the sessions moved, those read back whole by an
# arrival's file apart from those read back by the list alone, and
# are said however a run that began to read the node's lists ends.
#
# Its help takes the shape every command of ours does (docs/commands.md),
# by hand.
set -euo pipefail
# A read that fails inside a command substitution ends it there, as it
# would outside one.
shopt -s inherit_errexit

help() {
	cat <<'EOF'
mycelium-empties-a-machine  move a machine's sessions away

  Moves the sessions on one machine made for agents onto
  another, four at a time unless said, by the node's own
  carry. Each is read back on the landing machine. One
  at work is asked as any other, and one the person is
  at is passed over with a line saying why. It stops no
  machine.

USAGE
  mycelium-empties-a-machine --from MACHINE --to MACHINE \
    (--only ADDRESS... | --all) [--dry] [--realm REALM] \
    [--why WORDS] [--within SECONDS] [--again SECONDS] \
    [--at-once CARRIES] [--arrivals FOLDER] [--with-waits] \
    [--state FOLDER] [--typed-to FILE] [--cordons FILE]
  mycelium-empties-a-machine --from MACHINE --cordons FILE \
    --calls-off

OPTIONS
  --from MACHINE     the machine whose sessions are moved
  --to MACHINE       the machine they are moved to
  --only ADDRESS     a session to move; said once for each
  --all              every session on the machine, those
                     the person spoke to inside a day, or
                     may have, after the others
  --dry              say what would be asked; ask nothing
  --realm REALM      the realm whose node is asked
  --why WORDS        the reason each carry is asked with
  --within SECONDS   how long a session may take to stand
                     where it went; 600 unless said, and
                     an hour where its arrival's file
                     says it is under way
  --again SECONDS    how long the sessions a minute may
                     free are judged again, each minute;
                     1800 unless said and at the most,
                     and under 60 each is asked once
  --at-once CARRIES  how many carries are out at once, 1
                     to 16; 4 unless said
  --arrivals FOLDER  where each quest's scratch folder is
                     kept here, whose arrival files say a
                     session came whole; with none, the
                     list of sessions alone is read
  --with-waits       taken and changes nothing: a session
                     is asked whatever command it has out
  --state FOLDER     where the sessions asked are kept,
                     and what stayed that may be needed
  --typed-to FILE    whom the person typed to in a day: the
                     time it was read, then an address a
                     line; no session's own word is read
  --cordons FILE     the placing node's file of taints; the
                     machine left is cordoned first, by its
                     own act and a line here
  --calls-off        lift that cordon and take back each
                     order that stands, asking no carry;
                     with --from and --cordons alone

EXAMPLES
  mycelium-empties-a-machine --dry --from kestrel \
    --to osprey --all

EXIT
  0     each session named was moved or passed over, and
        each is said
  1     a carry asked wasn't read back whole, or its
        scratch wasn't laid where it landed; the run
        stopped there and says which
  64    asked wrongly: an unknown word, or no machines or
        sessions named
  69    the node's list of sessions or machines can't be
        read, and what moved before that is said; or a
        part of this program can't be, and nothing is
        asked; or the file of what stayed is full; or
        the machine left can't be cordoned
  75    stopped short: the last time round the node
        still kept the turn of the two machines for a
        carry, or the landing machine was at work on
        over half its cores; the end says which, and
        when to ask again
  77    a machine isn't fit: not ready, older than this
        carry, or with no place for an arrival
  78    the node asked is a worker's, which is told some
        sessions without what they hold for the person:
        nothing is judged, and the line says where to run
EOF
}

from="" to="" realm="" why="emptying a machine" within=600 again_for=1800 arrivals=""
at_once=4
dry=0 all=0 typed_to="" cordons="" calls_off=0
state="${XDG_STATE_HOME:-$HOME/.local/state}/mycelium-empties"
only=()
wrong() {
	echo "empties-a-machine: $*" >&2
	exit 64
}
valued() {
	(($2 >= 2)) || wrong "$1 wants a value after it"
}
while (($# > 0)); do
	case "$1" in
	--from)
		valued "$1" $#
		from=$2
		shift 2
		;;
	--to)
		valued "$1" $#
		to=$2
		shift 2
		;;
	--only)
		valued "$1" $#
		only+=("$2")
		shift 2
		;;
	--realm)
		valued "$1" $#
		realm=$2
		shift 2
		;;
	--why)
		valued "$1" $#
		why=$2
		shift 2
		;;
	--within)
		valued "$1" $#
		within=$2
		shift 2
		;;
	--again)
		valued "$1" $#
		again_for=$2
		shift 2
		;;
	--at-once)
		valued "$1" $#
		at_once=$2
		shift 2
		;;
	--arrivals)
		valued "$1" $#
		arrivals=$2
		shift 2
		;;
	--state)
		valued "$1" $#
		state=$2
		shift 2
		;;
	--typed-to)
		valued "$1" $#
		typed_to=$2
		shift 2
		;;
	--cordons)
		valued "$1" $#
		cordons=$2
		shift 2
		;;
	--calls-off)
		calls_off=1
		shift
		;;
	--all)
		all=1
		shift
		;;
	--dry)
		dry=1
		shift
		;;
	--with-waits)
		shift
		;;
	-h | --help)
		help
		exit 0
		;;
	*)
		wrong "$1 is no word of this program; --help says its words"
		;;
	esac
done
if [[ -z "$from" || (-z "$to" && $calls_off == 0) ]]; then
	wrong "say two machines, --from and --to"
fi
if [[ "$from" == "$to" ]]; then
	wrong "$from is named as both machines; say another for --to"
fi
if ((all == 0 && ${#only[@]} == 0 && calls_off == 0)); then
	wrong "say which sessions, --only ADDRESS or --all"
fi
if ((all == 1 && ${#only[@]} > 0)); then
	wrong "say --only or --all, not both"
fi
[[ "$within" =~ ^[0-9]+$ ]] || wrong "--within wants whole seconds, and $within is none"
if [[ ! "$again_for" =~ ^[0-9]{1,4}$ ]] || ((10#$again_for > 1800)); then
	wrong "--again wants whole seconds, 1800 at the most, and $again_for is none"
fi
again_for=$((10#$again_for))
[[ "$at_once" =~ ^([1-9]|1[0-6])$ ]] ||
	wrong "--at-once wants how many carries are out at once, 1 to 16, and $at_once is none"
# Whom the person typed to inside the day, where a file says it: one
# that may be broken or old is refused whole, so none reads as nobody.
typed=null typed_at="" typed_names=""
if [[ -n "$typed_to" ]]; then
	typed_wrong() {
		wrong "--typed-to wants the time it was read, then an address a line; $typed_to $*"
	}
	[[ -f "$typed_to" && -r "$typed_to" ]] || typed_wrong "is no file that can be read"
	mapfile -t typed_lines <"$typed_to"
	typed_at=${typed_lines[0]-} typed_age=""
	time='^[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{2}:[0-9]{2}:[0-9]{2}(\.[0-9]+)?Z$'
	if [[ "$typed_at" =~ $time ]]; then
		typed_age=$(date -u -d "$typed_at" +%s 2>/dev/null) || typed_age=""
	fi
	[[ -n "$typed_age" ]] || typed_wrong "opens with no time in UTC, as 2026-01-02T03:04:05Z"
	typed_age=$(($(date -u +%s) - typed_age))
	((typed_age >= 0)) || typed_wrong "says it was read at $typed_at, which is yet to come"
	((typed_age <= 21600)) || typed_wrong "was read at $typed_at, over six hours ago; read it again"
	for one in "${typed_lines[@]:1}"; do
		[[ "$one" =~ ^[A-Za-z0-9]{1,32}$ ]] || typed_wrong "holds a line that is no address"
	done
	typed=$(printf '%s\n' "${typed_lines[@]:1}" | jq -R 'select(. != "") | ascii_upcase' | jq -sc .)
	typed_names=$(jq -r 'if length == 0 then "nobody" else join(" ") end' <<<"$typed")
fi

asks=(mycelium)
if [[ -n "$realm" ]]; then
	asks+=(--realm "$realm")
fi
tab=$'\t' nl=$'\n' to_wants=0 stands=""

# The addresses named, as a list jq reads.
named=$(printf '%s\n' "${only[@]+"${only[@]}"}" | jq -R . | jq -sc .)

say() {
	local at
	at=$(date -u +%H:%M:%S.%3NZ)
	printf '%s %s\n' "$at" "$*"
}

# Its parts, kept beside it and read from its own folder once it knows
# what it was asked: which machine is fit and which session is asked
# (judges.sh), how one carry is read back (reads-back.sh), how the
# run ends (ends.sh), how the carries out at once are looked at
# (carries.sh), how a quest's sessions are asked together
# (a-quest.sh), what is made of a scratch laid late
# (laid-late.sh) and how the machine left is cordoned (cordons.sh).
# One that can't be read ends the run at 69 with nothing asked.
here=$(dirname -- "${BASH_SOURCE[0]}")
for part in judges reads-back ends carries a-quest laid-late cordons; do
	if [[ ! -r "$here/$part.sh" ]]; then
		echo "empties-a-machine: its part $here/$part.sh can't be read;" \
			"take its folder whole" >&2
		exit 69
	fi
done
# A run called off lifts the cordon and ends there, naming no landing
# machine, which the other parts want.
# shellcheck source=SCRIPTDIR/cordons.sh
. "$here/cordons.sh"
((calls_off == 0)) || lifted
# shellcheck source=SCRIPTDIR/judges.sh
. "$here/judges.sh"
# shellcheck source=SCRIPTDIR/reads-back.sh
. "$here/reads-back.sh"
# shellcheck source=SCRIPTDIR/ends.sh
. "$here/ends.sh"
# shellcheck source=SCRIPTDIR/carries.sh
. "$here/carries.sh"
# shellcheck source=SCRIPTDIR/a-quest.sh
. "$here/a-quest.sh"
# shellcheck source=SCRIPTDIR/laid-late.sh
. "$here/laid-late.sh"

if ((dry == 1)); then
	say "empties $from onto $to, dry: nothing is asked"
else
	say "empties $from onto $to"
fi
[[ -z "$typed_to" ]] || say "by $typed_to of $typed_at the person typed in a day to: $typed_names"
# How many rows the file that keeps what stayed and may be needed
# may hold, a session adding 65 at the most (RETRIES.md).
kept_most=4096
# The list of machines is read once for the node asked and the
# machine left.
machines=$(listed machines)
if [[ -z "$machines" ]]; then
	unlisted=1
	closes
fi
taken=$(judged_elsewhere <<<"$machines")
if [[ -n "$taken" ]]; then
	say "$taken"
	exit 78
fi
taken=$(unready <<<"$machines")
if [[ -n "$taken" ]]; then
	say "nothing is moved, and $from is left as it is: $taken"
	exit 77
fi
lands_now
if [[ "$taken" == unlisted ]]; then
	unlisted=1
	closes
fi
if [[ -n "$taken" ]]; then
	say "nothing is moved: $to takes no arrival now: $taken"
	exit 77
fi
# Nothing is started or landed on a machine being emptied (cordons.sh).
cordoned

list=$(listed sessions)
if [[ -z "$list" ]]; then
	unlisted=1
	closes
fi
# A scratch a session's pi laid since a run kept it bars no machine
# more, whichever was left (laid-late.sh).
ends_late "$kept_most" <<<"$list"
list=$(judged <<<"$list")
if [[ -z "$list" ]]; then
	say "no session stands on $from by the list"
	exit 0
fi
# A session not moved, with its why: said as it is first passed over
# and again only where its why changed, however often the run goes
# round.
pass() {
	passed=$((passed + 1))
	left+=("$1 ($2): $3")
	if [[ "${told[$1]-}" != "$3" ]]; then
		say "passes over $1: $3"
	fi
	told[$1]=$3
}
# One passed over for what a minute may end, which the run goes round
# again for.
later() {
	due=$((due + 1))
	pass "$@"
}
unread() {
	say "stops asking: the node's list of $3 can't be read"
	left+=("$1 ($2): not asked, the list of $3 wasn't read")
	unlisted=1
}
# One judged again a moment before its giving or its asking and fit
# no longer: gone from the machine left, or as its judging says.
fit_no_more() {
	if [[ "$3" == gone ]]; then
		pass "$1" "$2" "it no longer stands on $from by the list"
	else
		pass "$1" "$2" "${3#*"$tab"}, $4"
	fi
}
# How many times it goes round at the most, a minute apart, and the
# second after which it begins no more (RETRIES.md); how many sessions
# a time round left that a minute may free, whether the landing
# machine took no more, the why last said of each address, and why
# each session the person spoke to is asked after the others, said
# once of each.
due=0 halt=0 stands=""
declare -A told=() told_late=() went=()
late_why=("" "the person spoke to it inside a day"
	"when the person spoke to it can't be read"
	"it can't say when the person last wrote in it")
most=$((again_for / 60)) now=$(date -u +%s)
ends_at=$((now + again_for))
while :; do
	rounds=$((rounds + 1)) began_round=$(date -u +%s)
	due=0 passed=0 absent=0 short="" turn_kept=0 left=() went=()
	# Those the run is to move: each session on the machine left but one
	# not named, and each address named that no session there has.
	while IFS=$tab read -r _ id _ _ _ _ _ reason; do
		[[ "$reason" == "not named" ]] || seen[$id]=1
	done <<<"$list"
	for one in "${only[@]+"${only[@]}"}"; do
		if ! cut -f3 <<<"$list" | grep -qxF -- "$one"; then
			absent=$((absent + 1))
			pass "$one" "-" "no session of that address stands on $from by the list"
		fi
	done
	# Read on a descriptor of its own, so nothing asked in the loop can
	# read the sessions still to come as its own input.
	while IFS=$tab read -r verdict id address quest driven late with reason <&3; do
		if [[ "$reason" == "not named" ]]; then
			continue
		fi
		if [[ "$verdict" != ask ]]; then
			pass "$address" "$quest" "$reason"
			continue
		fi
		# The others of its quest on the machine go in its carry, so a
		# quest is asked once a time round, for them all (a-quest.sh).
		if [[ -n "${went[$quest]-}" ]]; then
			continue
		fi
		went[$quest]=1
		gathers "$id" "$address" "$with"
		many=${#group[@]} after="after the others"
		((many == 1)) || after+=", as one of them is"
		# The node keeps a turn of two machines for each carry, an hour at
		# the most where it never sees that carry end, so once it keeps one
		# from this run with no carry of the run out, nothing more is given
		# or asked between them until the run next goes round.
		if ((turn_kept == 1)); then
			due=$((due + many))
			leaves_each "$quest" "not asked, the node keeps the turn of $from and $to"
			continue
		fi
		asked_enough "$quest"
		((enough == 0)) || continue
		if ((dry == 1)); then
			said=" (driven: $driven)"
			((many == 1)) || said=" together"
			((late == 0)) || said+=", $after: ${late_why[$late]}"
			say "would give $quest to $to, then carry $those there$said"
			continue
		fi
		if ((late != 0)) && [[ -z "${told_late[$address]-}" ]]; then
			say "asks $those $after: ${late_why[$late]}"
			told_late[$address]=1
		fi
		# No more sessions are out at once than may be: a quest of more
		# than that goes with none other out. Those asked after the
		# others wait for no carry of the others to come in.
		while ((stopped == 0 && ${#out[@]} > 0 && ${#out[@]} + many > at_once)); do
			looks
		done
		# The landing machine is read first, since that may wait for a
		# carry of this run to come in.
		landing "$those"
		if ((stopped == 1)); then
			break
		fi
		case "$stands" in
		unlisted)
			unread "$address" "$quest" machines
			break
			;;
		unfit)
			say "stops asking: $to takes no arrival now: $taken"
			leaves_each "$quest" "not asked, $to took no more"
			halt=1
			break
			;;
		busy)
			short="a landing machine at work: ask again once $to is at work"
			short+=" on half its cores or fewer"
			each later "$quest" "$to is $busy"
			continue
			;;
		*) ;;
		esac
		# Judged again, from a list read now: the first read may be many
		# carries old.
		fits_again "$quest" "$with" "read again before its asking"
		case "$fits" in
		yes) ;;
		unread) break ;;
		*) continue ;;
		esac
		# Whatever stays of its scratch must be kept before the machine
		# left can be let go, so a file with no place for its rows asks no
		# session more.
		kept=0
		if [[ -f "$state/stayed-needed.tsv" ]]; then
			kept=$(wc -l <"$state/stayed-needed.tsv")
		fi
		if ((kept > kept_most - 65 * (${#out[@]} + many))); then
			say "stops asking: $state/stayed-needed.tsv holds $kept rows, $kept_most at" \
				"the most: cut from it the rows that ended"
			leaves_each "$quest" "not asked, what stays of its scratch couldn't be kept"
			full=1
			break
		fi
		say "gives $quest to $to for $those"
		# The giving's answer is what it prints, read apart from what it
		# says beside it: after its answer it says what of the quest's
		# scratch stays here, and that is no word of whether the quest is
		# held. What it says beside is said on, and a refusal ends on it.
		mkdir -p "$state"
		beside=$(mktemp "$state/given.XXXXXX")
		gave=0
		given=$("${asks[@]}" share "$quest" --to "$to" --for-a-session --wait --within 120 \
			2>"$beside" </dev/null) || gave=$?
		noted=$(<"$beside")
		rm -f "$beside"
		said=$(ungiven_for "$given")
		if ((gave != 0)) && [[ "$said" == ended ]]; then
			ungiven[$quest]=1
			say "gives nothing of $quest to $to: it ended, and this machine shares it no" \
				"longer, so its carry is asked with no gift"
		elif ((gave != 0)); then
			said=$(last_of "${noted:-$given}")
			each pass "$quest" "its quest wasn't given to $to: $said"
			continue
		elif [[ -n "$noted" ]]; then
			jq -Rr 'gsub("\\p{Cc}"; " ")' <<<"$noted" >&2
		fi
		said=$(last_of "$given")
		held=$(jq -r '.held // false' 2>/dev/null <<<"$said") || held=false
		if [[ "$held" != true && -z "${ungiven[$quest]-}" ]]; then
			each pass "$quest" "$to doesn't say it holds its quest: $said"
			continue
		fi
		# And once more, since the giving may have taken two minutes: the
		# carry is asked of a session read fit a moment before. What it
		# says of its carry in that list is an earlier carry's word.
		fits_again "$quest" "$with" "read again once its quest was given"
		case "$fits" in
		yes) ;;
		unread) break ;;
		*) continue ;;
		esac
		began=$(date -u +%s)
		asked_at "$began"
		say "asks the carry of $those to $to"
		asks_carry "$quest" "$those"
		# A turn the node keeps for another quest while carries of this
		# run are out is one of theirs: once one came in the carry is
		# asked again, and no second row is kept for it.
		while ((carried != 0 && ${#out[@]} > 0 && stopped == 0)); do
			said=$(last_of "$answer")
			if [[ "$said" != *" holds the turn of "* || "$said" == "$quest holds the turn of "* ]]; then
				break
			fi
			comes_one
			if ((stopped == 1)); then
				break
			fi
			began=$(date -u +%s)
			say "asks the carry of $those again: a carry of this run came in"
			asks_carry "$quest" "$those"
		done
		# A refusal a minute may end is asked again as the run next goes
		# round: a turn the node keeps, and a gift the machine left still
		# hadn't heard of. Any other is the node's word for the whole run.
		# A turn it keeps for another quest with no carry of this run out
		# is one nothing here ends, so no other is asked that time round.
		# A carry of several the node made in part moved those it told,
		# who are read back, and the rest are asked again as the run next
		# goes round (a-quest.sh).
		if ((carried != 0)); then
			said=$(last_of "$answer")
			refused=$(refusal_of "$answer")
			in_part "$refused"
			if [[ -n "$went_on" ]]; then
				go_out "$quest" "$began" "$went_on"
			elif [[ "$said" == *" holds the turn of "* ]]; then
				each later "$quest" "its carry was refused, and nothing moved: $said"
				short="a turn the node keeps: ask again once the node lets it go,"
				short+=" an hour at most after it was taken"
				if [[ "$said" != "$quest holds the turn of "* ]]; then
					turn_kept=1
					say "stops asking: the node keeps the turn of $from and $to for another carry," \
						"so no other is asked between them"
				fi
			elif [[ "$answer" == *"$unheard"* ]]; then
				each later "$quest" "its carry was refused, and nothing moved: $said"
			else
				each pass "$quest" "its carry was refused, and nothing moved: $refused"
			fi
			denied "$quest"
			continue
		fi
		# The node says whom it carried: one this run asked no carry of
		# is read back by nothing here, so the asking stops on it.
		unasked=$(handed_beside "$answer")
		go_out "$quest" "$began"
		if [[ -n "$unasked" ]]; then
			say "STOPS: the node carried $unasked with $those, and this run asked" \
				"no carry of that address, so it reads none of it back"
			left+=("$unasked ($quest): carried by the node unasked, not read back")
			stopped=1
		fi
		# Each carry out is looked at beside the others until no more are
		# out than may be at once (carries.sh). One that stopped the run's
		# asking is the last asked.
		while ((stopped == 0 && ${#out[@]} >= at_once)); do
			looks
		done
		if ((stopped == 1)); then
			break
		fi
	done 3<<<"$list"
	# Each carry still out is looked at until it came in, whatever ended
	# the asking.
	while ((${#out[@]} > 0)); do
		looks
	done
	# It goes round again only while a session is left that a minute may
	# free, and never once it stopped, asked nothing or couldn't read.
	if ((stopped == 1 || unlisted == 1 || full == 1 || halt == 1 || dry == 1 || due == 0)); then
		break
	fi
	one="$due sessions"
	((due != 1)) || one="1 session"
	now=$(date -u +%s)
	if ((rounds >= most || now >= ends_at)); then
		all="$rounds times"
		((rounds != 1)) || all=once
		((most == 0)) || say "went round $all and goes round no more: $one may yet move"
		break
	fi
	say "goes round again a minute after it last began to: $one may yet move"
	for ((waited = 0; waited < 60 && now - began_round < 60; waited += 5)); do
		rests
		now=$(date -u +%s)
	done
	list=$(listed sessions)
	if [[ -z "$list" ]]; then
		unlisted=1
		break
	fi
	list=$(judged <<<"$list")
	if [[ -z "$list" ]]; then
		say "no session stands on $from by the list"
		passed=0 left=() short=""
		break
	fi
done
closes
