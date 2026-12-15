#!/usr/bin/env bash
# Moves the sessions of one machine made for agents onto another, one
# at a time, by the node's own carry, so the machine left holds none
# and may be stopped by whatever stops machines. It stops, ends and
# unmarks no machine itself, and looks at no tree.
#
# Usage: a-machine.sh --from MACHINE --to MACHINE (--only ADDRESS... | --all)
#          [--dry] [--realm REALM] [--why WORDS] [--within SECONDS]
#          [--again SECONDS] [--arrivals FOLDER] [--with-waits]
#          [--state FOLDER] [--typed-to FILE]
#
# It asks `mycelium`, the first of that name on its path, and runs on
# the machine that made both machines, in the person's login or a unit
# of theirs, since only there may a quest be given to a machine.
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
# said so. Only then is the next session asked. A carry not read back
# so, or one whose scratch its file says wasn't laid where the session
# landed, or says in a way that doesn't read, stops the run, which
# says which session and ends 1, so one carry at most is ever in
# doubt.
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
# more and ends 69.
#
# A session that says in its presence (`carry`) that it refused the
# carry asked of it is waited for no longer: it is passed over with
# its own why, and the next is asked, since the node lets the two
# machines go as it hears that word. A refusal stops no run at any
# count, and the end says how many were asked, how many of them
# refused and how many were not asked.
#
# The run goes round its sessions again, a minute after it last began
# to, while one is left that a minute may free: one in a turn, one
# with a command out, one that refused its carry, and one whose
# carry the node refused for a turn it keeps or for a gift the
# machine left hadn't heard of. Each time round it judges every
# session from a list read then and asks those fit, so a session is
# asked once a minute at the most, for thirty minutes unless said
# (`--again`), thirty times round at the most; under a minute
# each is asked once. A why is said again only where it changed. A
# carry the node still refuses for a turn it keeps the last time
# round ends the run 75: it keeps that turn an hour at the most for
# a carry it never sees end.
# At its bound the run says what the session says of its carry.
#
# A session is passed over, with a line saying why, and never forced:
# one in a turn, one that has a command out its harness doesn't say it
# lays again where the session arrives (`laidAgain`), one a terminal is
# joined to, one the person spoke to inside a day, one with a
# question, an approval or a block standing to the person
# (`wanting`), which no word here asks past, one
# whose presence the list doesn't hold, one with no quest, one whose
# quest has another session on the machine or on a second machine, and
# one this program asked thirty times inside thirty minutes, which it
# keeps in `asked.tsv` under its state folder. Asked for every session, it
# passes over one the person wrote in that can't say when, since that
# may be inside the day; such a one moves only where it is named.
# Each is judged so three times: from the list the run first reads,
# from a list read just before its own asking, since a carry takes
# minutes and a session may take up work, or the person sit down at
# it, while the ones before it move, and from a list read once its
# quest was given, which may take two minutes. Sessions the person doesn't
# drive are asked first. A later run asks a session passed over.
#
# Named a file (`--typed-to`), it reads whom the person spoke to
# inside the day from that alone: its first line the second it was
# read from their keys, then an address a line. A file read over six
# hours ago, or that doesn't read so, is asked wrongly.
#
# Neither machine is taken on trust. The one left and the landing one
# must both be ready and say `arrives_fenced`, and the landing one must
# carry no taint whose effect is `never`, say that a carry onto it
# lays a session's trees, lack nothing a session needs and be neither
# over nor saturated, read again before each session; where it stops
# taking arrivals the run stops asking.
#
# Asked with a word it doesn't take, or without two machines and which
# sessions, it ends 64 and asks nothing. Where a machine is not fit it
# ends 77, where a list of the node's can't be read, or is answered
# with no list in it, 69, and stopped short for a turn the node
# keeps, 75. It reads three parts of itself from its own folder
# (judges.sh, reads-back.sh, ends.sh), and one it can't read ends it 69 with
# nothing asked. Its last lines count the sessions
# moved, those read back whole by an arrival's file apart from those
# read back by the list alone, and are said however a run that began
# to read the node's lists ends.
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
  another, one at a time, by the node's own carry. Each
  is read back on the landing machine before the next is
  asked, and a session at work, or one the person is at,
  is passed over with a line saying why. It stops no
  machine.

USAGE
  mycelium-empties-a-machine --from MACHINE --to MACHINE \
    (--only ADDRESS... | --all) [--dry] [--realm REALM] \
    [--why WORDS] [--within SECONDS] [--again SECONDS] \
    [--arrivals FOLDER] [--with-waits] [--state FOLDER] \
    [--typed-to FILE]

OPTIONS
  --from MACHINE     the machine whose sessions are moved
  --to MACHINE       the machine they are moved to
  --only ADDRESS     a session to move; said once for each
  --all              every session on the machine but one
                     the person wrote in that can't say
                     when
  --dry              say what would be asked; ask nothing
  --realm REALM      the realm whose node is asked
  --why WORDS        the reason each carry is asked with
  --within SECONDS   how long a session may take to stand
                     where it went; 600 unless said, and
                     an hour where its arrival's file
                     says it is under way
  --again SECONDS    how long the sessions a minute may
                     free are judged again, each minute;
                     1800 unless said, and under 60 each
                     is asked once
  --arrivals FOLDER  where each quest's scratch folder is
                     kept here, whose arrival files say a
                     session came whole; with none, the
                     list of sessions alone is read
  --with-waits       ask a session though a command it has
                     out isn't laid again where it arrives
  --state FOLDER     where the sessions asked are kept,
                     and what stayed that may be needed
  --typed-to FILE    whom the person typed to in a day: the
                     time it was read, then an address a
                     line; no session's own word is read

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
        asked; or the file of what stayed is full
  75    stopped short: the node still keeps the turn of
        the two machines for a carry the last time
        round; the end says when to ask again
  77    a machine isn't fit: not ready, older than this
        carry, or with no place for an arrival
EOF
}

from="" to="" realm="" why="emptying a machine" within=600 again_for=1800 arrivals=""
dry=0 all=0 with_waits=0 typed_to=""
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
	--all)
		all=1
		shift
		;;
	--dry)
		dry=1
		shift
		;;
	--with-waits)
		with_waits=1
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
if [[ -z "$from" || -z "$to" ]]; then
	wrong "say two machines, --from and --to"
fi
if [[ "$from" == "$to" ]]; then
	wrong "$from is named as both machines; say another for --to"
fi
if ((all == 0 && ${#only[@]} == 0)); then
	wrong "say which sessions, --only ADDRESS or --all"
fi
if ((all == 1 && ${#only[@]} > 0)); then
	wrong "say --only or --all, not both"
fi
[[ "$within" =~ ^[0-9]+$ ]] || wrong "--within wants whole seconds, and $within is none"
[[ "$again_for" =~ ^[0-9]{1,6}$ ]] ||
	wrong "--again wants whole seconds, 999999 at the most, and $again_for is none"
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
tab=$'\t' nl=$'\n'

# The addresses named, as a list jq reads.
named=$(printf '%s\n' "${only[@]+"${only[@]}"}" | jq -R . | jq -sc .)

say() {
	local at
	at=$(date -u +%H:%M:%S.%3NZ)
	printf '%s %s\n' "$at" "$*"
}

# Its parts, kept beside it and read from its own folder once it knows
# what it was asked: which machine is fit and which session is asked
# (judges.sh), how one carry is read back (reads-back.sh) and how
# the run ends (ends.sh). One that can't be read ends the run at 69
# with nothing asked.
here=$(dirname -- "${BASH_SOURCE[0]}")
for part in judges reads-back ends; do
	if [[ ! -r "$here/$part.sh" ]]; then
		echo "empties-a-machine: its part $here/$part.sh can't be read;" \
			"take its folder whole" >&2
		exit 69
	fi
done
# shellcheck source=SCRIPTDIR/judges.sh
. "$here/judges.sh"
# shellcheck source=SCRIPTDIR/reads-back.sh
. "$here/reads-back.sh"
# shellcheck source=SCRIPTDIR/ends.sh
. "$here/ends.sh"

if ((dry == 1)); then
	say "empties $from onto $to, dry: nothing is asked"
else
	say "empties $from onto $to"
fi
[[ -z "$typed_to" ]] || say "by $typed_to of $typed_at the person typed in a day to: $typed_names"
# How long a session whose arrival's file says it is under way is
# waited for, from its asking (RETRIES.md).
arriving_within=3600
# How many rows the file that keeps what stayed and may be needed
# may hold, a session adding 65 at the most (RETRIES.md).
kept_most=4096
taken=$(unready)
if [[ "$taken" == unlisted ]]; then
	unlisted=1
	closes
fi
if [[ -n "$taken" ]]; then
	say "nothing is moved, and $from is left as it is: $taken"
	exit 77
fi
taken=$(unfit)
if [[ "$taken" == unlisted ]]; then
	unlisted=1
	closes
fi
if [[ -n "$taken" ]]; then
	say "nothing is moved: $to takes no arrival now: $taken"
	exit 77
fi

list=$(listed sessions)
if [[ -z "$list" ]]; then
	unlisted=1
	closes
fi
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
# One passed over as its judging says (judges.sh): to be judged again
# where that is `wait`, and for the whole run else.
judged_out() {
	if [[ "$3" == wait ]]; then
		later "$1" "$2" "$4"
	else
		pass "$1" "$2" "$4"
	fi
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
		judged_out "$1" "$2" "${3%%"$tab"*}" "${3#*"$tab"}, $4"
	fi
}
# How many times it goes round at the most, a minute apart, and the
# second after which it begins no more (RETRIES.md); how many sessions
# a time round left that a minute may free, whether the landing
# machine took no more, and the why last said of each address.
due=0 halt=0
declare -A told=()
most=$((again_for / 60)) now=$(date -u +%s)
ends_at=$((now + again_for))
while :; do
	rounds=$((rounds + 1)) began_round=$(date -u +%s)
	due=0 passed=0 absent=0 short="" left=()
	# Those the run is to move: each session on the machine left but one
	# not named, and each address named that no session there has.
	while IFS=$tab read -r _ id _ _ _ reason; do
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
	while IFS=$tab read -r verdict id address quest driven reason <&3; do
		if [[ "$reason" == "not named" ]]; then
			continue
		fi
		if [[ "$verdict" != ask ]]; then
			judged_out "$address" "$quest" "$verdict" "$reason"
			continue
		fi
		# The node keeps the turn of two machines for one carry at a time,
		# an hour at the most where it never sees that carry end, so once
		# it keeps it nothing more is given or asked between them until
		# the run next goes round.
		if [[ -n "$short" ]]; then
			due=$((due + 1))
			left+=("$address ($quest): not asked, the node keeps the turn of $from and $to")
			continue
		fi
		lately=$(asked_lately "$id")
		if ((lately >= 30)); then
			pass "$address" "$quest" "this program asked it $lately times inside thirty minutes"
			continue
		fi
		if ((dry == 1)); then
			say "would give $quest to $to, then carry $address there (driven: $driven)"
			continue
		fi
		# Judged again, from a list read now: the first read may be many
		# carries old.
		again=$(judged_now "$id")
		again=${again%%"$nl"*}
		case "$again" in
		ask) ;;
		"")
			unread "$address" "$quest" sessions
			break
			;;
		*)
			fit_no_more "$address" "$quest" "$again" "read again before its asking"
			continue
			;;
		esac
		taken=$(unfit 2>/dev/null)
		if [[ "$taken" == unlisted ]]; then
			unread "$address" "$quest" machines
			break
		fi
		if [[ -n "$taken" ]]; then
			say "stops asking: $to takes no arrival now: $taken"
			left+=("$address ($quest): not asked, $to took no more")
			halt=1
			break
		fi
		# Whatever stays of its scratch must be kept before the machine
		# left can be let go, so a file with no place for its rows asks no
		# session more.
		kept=0
		if [[ -f "$state/stayed-needed.tsv" ]]; then
			kept=$(wc -l <"$state/stayed-needed.tsv")
		fi
		if ((kept > kept_most - 65)); then
			say "stops asking: $state/stayed-needed.tsv holds $kept rows, $kept_most at" \
				"the most: cut from it the rows that ended"
			left+=("$address ($quest): not asked, what stays of its scratch couldn't be kept")
			full=1
			break
		fi
		say "gives $quest to $to for $address"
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
		if ((gave != 0)); then
			said=$(last_of "${noted:-$given}")
			pass "$address" "$quest" "its quest wasn't given to $to: $said"
			continue
		fi
		if [[ -n "$noted" ]]; then
			jq -Rr 'gsub("\\p{Cc}"; " ")' <<<"$noted" >&2
		fi
		said=$(last_of "$given")
		held=$(jq -r '.held // false' 2>/dev/null <<<"$said") || held=false
		if [[ "$held" != true ]]; then
			pass "$address" "$quest" "$to doesn't say it holds its quest: $said"
			continue
		fi
		# And once more, since the giving may have taken two minutes: the
		# carry is asked of a session read fit a moment before. What it
		# says of its carry in that list is an earlier carry's word.
		again=$(judged_now "$id")
		before=${again#*"$nl"} again=${again%%"$nl"*}
		case "$again" in
		ask) ;;
		"")
			unread "$address" "$quest" sessions
			break
			;;
		*)
			fit_no_more "$address" "$quest" "$again" "read again once its quest was given"
			continue
			;;
		esac
		mkdir -p "$state"
		began=$(date -u +%s)
		printf '%s\t%s\t%s\t%s\n' "$began" "$id" "$address" "$to" >>"$state/asked.tsv"
		# How its last asking ended is what the end counts it by, and what
		# comes of this asking is said though the one before came to the
		# same.
		asked_of[$id]=asked askings=$((askings + 1))
		unset "told[$address]"
		say "asks the carry of $address to $to"
		carried=0
		answer=$("${asks[@]}" carry "$quest" --to "$to" --why "$why" 2>&1 </dev/null) || carried=$?
		# The machine left may hear that the landing one was given the
		# quest a moment after that one holds it, and a node that takes
		# no asking of its maker's for that word refuses the carry until
		# it has, with its session told nothing. That one refusal is asked
		# again each two seconds, sixteen at the most (RETRIES.md).
		unheard="never said \"$to\" was given $quest,"
		for ((again = 0; carried != 0 && again < 16; again += 2)); do
			if [[ "$answer" != *"$unheard"* ]]; then
				break
			fi
			sleep 2
			say "asks the carry of $address again: $from hadn't heard that $to was given $quest"
			carried=0
			answer=$("${asks[@]}" carry "$quest" --to "$to" --why "$why" 2>&1 </dev/null) ||
				carried=$?
		done
		# A refusal a minute may end is asked again as the run next goes
		# round: a turn the node keeps, and a gift the machine left still
		# hadn't heard of. Any other is the node's word for the whole run.
		if ((carried != 0)); then
			said=$(last_of "$answer")
			asked_of[$id]=denied
			if [[ "$said" == *" holds the turn of "* ]]; then
				later "$address" "$quest" "its carry was refused, and nothing moved: $said"
				short="once the node lets it go, an hour at most after it was taken"
				say "stops asking: the node keeps the turn of $from and $to for another carry," \
					"so no other is asked between them"
			elif [[ "$answer" == *"$unheard"* ]]; then
				later "$address" "$quest" "its carry was refused, and nothing moved: $said"
			else
				pass "$address" "$quest" "its carry was refused, and nothing moved: $said"
			fi
			continue
		fi
		# What the session says of this carry is read from the same list
		# as where it stands: one that says it refused it moved nothing
		# and is waited for no longer. Where a folder of arrivals is
		# named its arrival's file is read at each look too. A session
		# stands on the landing machine only once its arrival ended, so
		# one whose file says the arrival is under way is waited for an
		# hour from its asking where the bound is shorter, and one whose
		# file says it didn't come whole is waited for no longer.
		stood="" its="" under="" bound=$within pace=1
		for ((waited = 0; waited < bound; waited += pace)); do
			((waited < 120)) || pace=5
			sleep "$pace"
			look=$(stands_on "$id")
			stood=${look%%"$tab"*}
			its=$(of_this_carry "$before" "${look#*"$tab"}")
			if [[ "$stood" == "$to" || "$its" == refused"$tab"* ]]; then
				break
			fi
			if [[ -z "$arrivals" ]]; then
				continue
			fi
			whole=$(came_whole "$quest" "$id" "$began")
			case "$whole" in
			"still says it is under way"*)
				if [[ -z "$under" ]] && ((bound < arriving_within)); then
					bound=$arriving_within
					say "waits for $address an hour from its asking at the most:" \
						"its arrival's file $whole"
				fi
				under=$whole
				;;
			says*)
				under=$whole
				break
				;;
			*) ;;
			esac
		done
		# The node lets the pair of machines go as it hears a session
		# refuse its carry, so the next is asked, however many refused
		# before it: a session that holds work it won't leave is ordinary,
		# and it is asked again as the run next goes round.
		if [[ "$stood" != "$to" && "$its" == refused"$tab"* ]]; then
			said=${its#*"$tab"}
			asked_of[$id]=refused
			later "$address" "$quest" \
				"it refused its carry to $to, and nothing moved: ${said:-it says no more}"
			continue
		fi
		took=$(($(date -u +%s) - began))
		if [[ "$stood" != "$to" ]]; then
			said=${its#*"$tab"}
			case "$its" in
			waiting"$tab"*) its="; it says it waits to carry${said:+ since $said}" ;;
			carrying"$tab"*) its="; it says its carry is under way${said:+ since $said}" ;;
			*) its="" ;;
			esac
			its="the list has it on ${stood:-no machine}$its"
			asked=$(date -u -d "@$began" +%H:%M:%SZ)
			case "$under" in
			"")
				say "STOPS: $address isn't read on $to alone after $took s: $its"
				said="asked at $asked, not read back on $to"
				;;
			says*)
				say "STOPS: $address didn't come whole to $to after $took s:" \
					"its arrival's file $under; $its"
				said="asked at $asked, its arrival's file $under"
				;;
			*)
				say "STOPS: $address is still arriving on $to after $took s:" \
					"its arrival's file $under; $its"
				said="asked at $asked, still arriving on $to"
				;;
			esac
			left+=("$address ($quest): $said")
			keeps_all "$address" "$quest" stayed "$said"
			stopped=1
			break
		fi
		whole="not read, since no folder of arrivals was named" brought=()
		if [[ -n "$arrivals" ]]; then
			whole=$(came_whole "$quest" "$id" "$began")
			# A file that says whether it came whole is the answer; any
			# other may be one still being written.
			for ((waited = 0; waited < 60; waited += 5)); do
				if [[ "$whole" == whole || "$whole" == says* ]]; then
					break
				fi
				sleep 5
				whole=$(came_whole "$quest" "$id" "$began")
			done
			if [[ "$whole" != whole ]]; then
				say "STOPS: $address stands on $to after $took s, and its arrival's file $whole"
				left+=("$address ($quest): on $to, its arrival's file $whole")
				keeps_all "$address" "$quest" stayed "on $to, its arrival's file $whole"
				stopped=1
				break
			fi
			# A file that came whole says what the carry brought of the
			# quest's scratch too. One brought and not laid where the
			# session landed, or said in a way that doesn't read, is a
			# move not whole: the session stands there without its files.
			scratch=$(scratch_came "$quest" "$id")
			mapfile -t brought <<<"$scratch"
			case "${brought[0]}" in
			laid | unsaid) ;;
			unlaid)
				say "STOPS: $address stands on $to after $took s, and its arrival's file says" \
					"its scratch wasn't laid there (${brought[1]})"
				left+=("$address ($quest): on $to, its scratch not laid there")
				kept=$needed
				stays "$address" "$quest" "${brought[@]:2}"
				if ((needed == kept)); then
					keeps_all "$address" "$quest" stayed "its scratch wasn't laid on $to"
				fi
				stopped=1
				break
				;;
			*)
				say "STOPS: $address stands on $to after $took s, and what its arrival's file" \
					"says of its scratch can't be read"
				left+=("$address ($quest): on $to, what came of its scratch not read")
				keeps_all "$address" "$quest" stayed \
					"what its arrival's file says of its scratch can't be read"
				stopped=1
				break
				;;
			esac
			by_file=$((by_file + 1))
		fi
		moved=$((moved + 1))
		say "moved $address to $to in $took s; its arrival's file: $whole"
		# What came of its scratch, and each path that stayed on the
		# machine left with its why, so that whatever stops that machine
		# reads here what it would take with it. A scratch no file says
		# came is one that may be needed, all of it.
		case "${brought[0]-}" in
		laid)
			came=$((came + 1))
			say "of $address's scratch ${brought[1]} came to $to"
			stays "$address" "$quest" "${brought[@]:2}"
			;;
		unsaid)
			unsaid=$((unsaid + 1))
			say "of $address's scratch its arrival's file says nothing"
			keeps_all "$address" "$quest" "not told" "its arrival's file says nothing of it"
			;;
		*)
			keeps_all "$address" "$quest" "not told" \
				"no folder of arrivals was named, so what came of it isn't read"
			;;
		esac
	done 3<<<"$list"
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
		sleep 5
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
		passed=0 left=()
		break
	fi
done
closes
