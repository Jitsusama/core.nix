#!/usr/bin/env bash
# Moves the sessions of one machine made for agents onto another, one
# at a time, by the node's own carry, so the machine left holds none
# and may be stopped by whatever stops machines. It stops, ends and
# unmarks no machine itself, and looks at no tree.
#
# Usage: a-machine.sh --from MACHINE --to MACHINE (--only ADDRESS... | --all)
#          [--dry] [--realm REALM] [--why WORDS] [--within SECONDS]
#          [--arrivals FOLDER] [--with-waits] [--state FOLDER] [--typed-to FILE]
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
# each five seconds until it holds the session on the landing machine
# and on no other. Where a folder of arrivals is named, the arrival's
# file, QUEST/outbox.from-MACHINE/SESSION.arrival.json, must then say
# it came whole, in a file written since the carry was asked. Only
# then is the next session asked. A carry not read back so stops the
# run, which says which session and ends 1, so one carry at most is
# ever in doubt.
#
# A session that says in its presence (`carry`) that it refused the
# carry asked of it is waited for no longer: it is passed over with
# its own why. The run stops short there and ends 75, since the node
# keeps the turn of the two machines for a carry it never sees end,
# an hour at the most, and refuses the next between them; a carry the
# node refuses for a turn it keeps stops the run short the same way.
# At its bound the run says what the session says of its carry.
#
# A session is passed over, with a line saying why, and never forced:
# one in a turn, one that has a command out its harness doesn't say it
# lays again where the session arrives (`laidAgain`), one a terminal is
# joined to, one the person spoke to inside a day, one
# whose presence the list doesn't hold, one with no quest, one whose
# quest has another session on the machine or on a second machine, and
# one this program asked twice inside the hour, which it keeps in
# `asked.tsv` under its state folder. Asked for every session, it
# passes over one the person wrote in that can't say when, since that
# may be inside the day; such a one moves only where it is named.
# Each is judged so three times: from the list the run first reads,
# from a list read just before its own asking, since a carry takes
# minutes and a session may take up work, or the person sit down at
# it, while the ones before it move, and from a list read once its
# quest was given, which may take two minutes. Sessions the person doesn't
# drive are asked first. A later run asks a session passed over; no
# run asks one twice.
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
# keeps, 75. Its last lines count the sessions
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
    [--why WORDS] [--within SECONDS] [--arrivals FOLDER] \
    [--with-waits] [--state FOLDER] [--typed-to FILE]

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
                     where it went; 600 unless said
  --arrivals FOLDER  where each quest's scratch folder is
                     kept here, whose arrival files say a
                     session came whole; with none, the
                     list of sessions alone is read
  --with-waits       ask a session though a command it has
                     out isn't laid again where it arrives
  --state FOLDER     where the sessions asked are kept
  --typed-to FILE    whom the person typed to in a day: the
                     time it was read, then an address a
                     line; no session's own word is read

EXAMPLES
  mycelium-empties-a-machine --dry --from kestrel \
    --to osprey --all

EXIT
  0     each session named was moved or passed over, and
        each is said
  1     a carry asked wasn't read back whole; the run
        stopped there and says which
  64    asked wrongly: an unknown word, or no machines or
        sessions named
  69    the node's list of sessions or machines can't be
        read; what moved before that is said
  75    stopped short: the node keeps the turn of the
        two machines for a carry; the end says when to
        ask again
  77    a machine isn't fit: not ready, older than this
        carry, or with no place for an arrival
EOF
}

from="" to="" realm="" why="emptying a machine" within=600 arrivals=""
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

say() {
	local at
	at=$(date -u +%H:%M:%S.%3NZ)
	printf '%s %s\n' "$at" "$*"
}

# A list of the node's, or, where it can't be read, nothing, and a
# line saying so. One the node answers well with no list in it is not
# read either: every reader here would take it as a list of none.
listed() {
	local list key=Sessions
	if [[ "$1" == machines ]]; then
		key=Machines
	fi
	if ! list=$("${asks[@]}" "$1" -o json </dev/null) ||
		! jq -e --arg key "$key" '.Ok[$key] | type == "array"' \
			>/dev/null 2>&1 <<<"$list"; then
		say "the node's list of $1 can't be read, so nothing more is asked" >&2
		return
	fi
	printf '%s\n' "$list"
}

# Why the machine left is one whose sessions this program can't carry
# and read back, or nothing. One that doesn't say `arrives_fenced` runs
# a build older than the carry asked here. `unlisted` where the list
# of machines can't be read.
unready() {
	local list
	list=$(listed machines)
	if [[ -z "$list" ]]; then
		echo unlisted
		return
	fi
	jq -r --arg from "$from" '
		[.Ok.Machines[] | select(.name == $from)] as $found
		| if ($found | length) == 0
			then "no machine of that name is listed; `mycelium machines` names each"
			elif $found[0].state != "ready"
			then "it is \($found[0].state), not ready; "
				+ "ask again once `mycelium machines` says it is"
			elif ($found[0].declared.arrives_fenced // false) != true
			then "it doesn'"'"'t say `arrives_fenced`; lay a build that says it there first"
			else "" end' <<<"$list"
}

# Why the landing machine takes no arrival now, or nothing; `unlisted`
# where the list of machines can't be read. What a carry onto it takes
# is the machine's own line, handed on as it said it, and read as a
# session's carry reads it: it lays a session's trees only where it is
# an object of 400 characters or fewer whose `takes` is the number 1
# and whose `roomTrees` is `true`. The program can't tell which session
# holds a tree, so a machine that doesn't say so is refused for each.
unfit() {
	local list
	list=$(listed machines)
	if [[ -z "$list" ]]; then
		echo unlisted
		return
	fi
	jq -r --arg to "$to" '
		[.Ok.Machines[] | select(.name == $to)] as $found
		| if ($found | length) == 0
			then "no machine of that name is listed; `mycelium machines` names each"
			else $found[0] as $m
			| if $m.state != "ready"
				then "it is \($m.state), not ready; ask again once it is, or name another"
				elif ($m.declared.arrives_fenced // false) != true
				then "it doesn'"'"'t say `arrives_fenced`; "
					+ "lay a build that says it there first, or name another"
				elif ($m.declared.taints // [] | map(select(.effect == "never")) | length) > 0
				then ($m.declared.taints | map(select(.effect == "never") | .key)) as $keys
					| "it carries a taint whose effect is never (\($keys | join(", "))); "
					+ "name a machine that carries none"
				elif ($m.declared.carry_takes // "") | (. == "" or . == "unsaid")
				then "it doesn'"'"'t say what a carry onto it takes, so a session holding "
					+ "a tree would refuse to land there; name a machine that says it"
				elif $m.declared.carry_takes
					| (type == "string" and length <= 400 and ((try fromjson catch null)
						| (type == "object" and .takes == 1 and .roomTrees == true)))
					| not
				then "it doesn'"'"'t say a carry onto it lays a session'"'"'s trees, so a session "
					+ "holding a tree would refuse to land there; name a machine that says it"
				elif (($m.room.lacks // []) | length) > 0
				then "a session there would lack \($m.room.lacks | join(", ")); "
					+ "name a machine that lacks nothing"
				elif (($m.room.over // []) | length) > 0 or ($m.room.saturated // false)
				then "it is over or saturated; name another, or ask again once it isn'"'"'t"
				else "" end
			end' <<<"$list"
}

# Each session on the machine left, a line each: whether it is asked,
# its id, address, quest, whether the person drives it, and why it is
# passed over; those asked first, and of them those not driven first.
# When the person spoke to one is its presence's own word, which only
# a newer build says, so one they wrote in that says no time may have
# been spoken to inside the day. What a presence says under `leases`
# is what its harness leases, never a lease held, so it is no reason
# here: a lease a session holds is in no list, and its carry is
# refused by the session itself. What a session says of its own
# command is said with no control character in it, since a session's
# words must reach nobody's terminal as they came.
judged() {
	local chosen day
	chosen=$(printf '%s\n' "${only[@]+"${only[@]}"}" | jq -R . | jq -sc .)
	day=$(($(date -u +%s) - 86400))
	jq -r --arg from "$from" --argjson all "$all" --argjson only "$chosen" \
		--argjson waits "$with_waits" --argjson day "$day" --argjson typed "$typed" '
		# The commands a session has out that its harness does not say
		# it lays again where the session arrives: only `true` says so,
		# and what is no list is one command not laid again.
		def kept: (try .presence.waits catch null)
			| if . == null then []
				elif type == "array"
				then map(select((try .laidAgain catch null) != true))
				else [.] end;
		.Ok.Sessions as $every
		| $every[] | select(.machine == $from) | . as $one
		| ([$every[] | select(.quest != null and .quest == $one.quest)]) as $kin
		| (.presence.spoken_at // null) as $said
		| (if $typed != null
			then (if $typed | index($one.address // "" | tostring | ascii_upcase) then $day + 1 else 0 end)
			elif $said == null then null
			else (try ($said | sub("\\.[0-9]+Z$"; "Z") | fromdateiso8601) catch "unread")
			end) as $spoke
		| (if $all == 0 and ((.address as $a | $only | index($a)) == null)
			then "not named"
			elif .quest == null then "it has no quest, and a carry names a quest"
			elif ([$kin[] | select(.machine == $from)] | length) > 1
			then "its quest has another session on this machine"
			elif ([$kin[] | .machine] | unique | length) > 1
			then "its quest has a session on a second machine"
			elif .presence == null
			then "its presence isn'"'"'t in the list, so what it is at can'"'"'t be read"
			elif (.state == "busy") or (.presence.busy // false)
			then "it is in a turn"
			elif .window != null then "a terminal is joined to it"
			elif $spoke == "unread" then "when the person spoke to it can'"'"'t be read"
			elif $spoke != null and $spoke > $day then "the person spoke to it inside a day"
			elif $all == 1 and $spoke == null and .presence.driven != false
			then "it can'"'"'t say when the person last wrote in it, so only --only moves it"
			elif $waits == 0 and (kept | length) > 0
			then "it has a command out: " + ((try kept[0].label catch null) // "" | tostring
				| gsub("\\p{Cc}"; " ") | .[0:80])
			else "" end) as $why
		| [(if $why == "" then "ask" else "pass" end), .id, .address, (.quest // "-"),
			((.presence.driven // false) | tostring), $why]
		| @tsv' | sort -t "$tab" -k1,1 -k5,5
}

# How often this program asked a session inside the hour.
asked_lately() {
	local since
	since=$(($(date -u +%s) - 3600))
	if [[ ! -f "$state/asked.tsv" ]]; then
		echo 0
		return
	fi
	awk -F '\t' -v id="$1" -v since="$since" \
		'$2 == id && $1 >= since { n++ } END { print n + 0 }' "$state/asked.tsv"
}

# What the session of an id says of its own carry in a list, as its
# harness lays it in its presence (`carry`): that word whole on one
# line, `null` where it says none.
carry_said() {
	jq -c --arg id "$1" \
		'[.Ok.Sessions[]? | select(.id == $id) | (try .presence.carry catch null)][0]'
}

# Where a session stands by the list: its machines, joined by a comma,
# and none where the list can't be read this once, which the next read
# may mend; then a tab and what it says of its own carry (`carry_said`).
stands_on() {
	local list on its
	list=$("${asks[@]}" sessions -o json </dev/null) || list=""
	on=$(jq -r --arg id "$1" \
		'[.Ok.Sessions[]? | select(.id == $id) | .machine] | unique | join(",")' \
		<<<"${list:-null}")
	its=$(carry_said "$1" <<<"${list:-null}")
	printf '%s\t%s\n' "$on" "$its"
}

# What a session says of the carry asked of it just now, read from
# what it says of its carry: `refused`, `waiting` or `carrying`, then a
# tab and its why or since when, with no control character in it and
# 400 characters at the most. Nothing where it says none of those of
# the landing machine, or says only what it said BEFORE the asking,
# which is an earlier carry's word. No time it says is held to this
# machine's clock.
of_this_carry() {
	jq -rn --arg before "$1" --arg now "$2" --arg to "$to" '
		def plain: (. // "") | tostring | gsub("\\p{Cc}"; " ") | .[0:400];
		(try ($before | fromjson) catch null) as $before
		| (try ($now | fromjson) catch null) as $now
		| if ($now | type) != "object" or $now == $before
			or (($now.to // "" | tostring | ascii_downcase) != ($to | ascii_downcase))
		then empty
		elif $now.state == "refused" then "refused\t" + ($now.why | plain)
		elif $now.state == "waiting" or $now.state == "carrying"
		then $now.state + "\t" + ($now.since | plain)
		else empty end'
}

# Whether a session's arrival, its carry asked at a second, came whole,
# by its file here: `whole`, or what the file is otherwise, in words
# that end a line of this program's. A file older than the asking is
# an earlier carry's.
came_whole() {
	local file="$arrivals/$1/outbox.from-$to/$2.arrival.json"
	if [[ ! -f "$file" ]]; then
		echo "isn't there"
		return
	fi
	jq -r --argjson began "$3" '
		if ((.at | sub("\\.[0-9]+Z$"; "Z") | fromdateiso8601) + 5) < $began
		then "is older than the asking"
		elif .whole == true then "whole"
		else "says it didn'"'"'t come whole" end' "$file" 2>/dev/null ||
		echo "holds no record that reads"
}

# The last line a command said, whole, since a refusal ends on what
# its asker is to do, and with no control character in it.
last_of() {
	printf '%s\n' "$1" | tail -n 1 | jq -Rr 'gsub("\\p{Cc}"; " ")'
}

# How the session of an id reads by a list read now: «ask», «gone»
# where it no longer stands on the machine, else what passes it over;
# nothing where the list can't be read. Under «ask», on a line of its
# own, what the session says of its carry in that same list.
judged_now() {
	local anew again
	anew=$(listed sessions 2>/dev/null)
	if [[ -z "$anew" ]]; then
		return
	fi
	again=$(judged <<<"$anew" | awk -F '\t' -v id="$1" '$2 == id { print $1 "\t" $6 }')
	if [[ -z "$again" ]]; then
		echo gone
	elif [[ "${again%%"$tab"*}" == ask ]]; then
		echo ask
		carry_said "$1" <<<"$anew"
	else
		echo "${again#*"$tab"}"
	fi
}

if ((dry == 1)); then
	say "empties $from onto $to, dry: nothing is asked"
else
	say "empties $from onto $to"
fi
[[ -z "$typed_to" ]] || say "by $typed_to of $typed_at the person typed in a day to: $typed_names"
moved=0 by_file=0 passed=0 stopped=0 unlisted=0 short="" left=()
# How long the node keeps the turn of two machines for a carry it
# never sees end: its own `TURN_HELD` (src/node/asks_carry.rs), which
# it says in no list, so it is held here a second time (RETRIES.md)
# and what is summed from it is said as «about».
turn_held=3600
# The run's last lines, and its end: what moved, what still stands on
# the machine left where that is read, and each session left.
closes() {
	local remain one
	say "moved $moved, $by_file read back whole by an arrival's file and" \
		"$((moved - by_file)) by the list alone; passed over $passed"
	remain=$(listed sessions 2>/dev/null)
	if [[ -n "$remain" ]]; then
		remain=$(jq -r --arg from "$from" \
			'[.Ok.Sessions[] | select(.machine == $from) | .address] | join(" ")' \
			<<<"$remain")
		say "still on $from by the list: ${remain:-none}"
	else
		say "what still stands on $from isn't read: the node's list of sessions can't be"
		unlisted=1
	fi
	for one in "${left[@]+"${left[@]}"}"; do
		say "left: $one"
	done
	say "no machine was stopped or unmarked, and no tree on $from was looked at:" \
		"a tree of no living session may hold work that was never pushed"
	if ((stopped == 1)); then
		exit 1
	fi
	if [[ -n "$short" ]]; then
		say "stopped short for a turn the node keeps: ask again $short"
		exit 75
	fi
	if ((unlisted == 1)); then
		exit 69
	fi
	exit 0
}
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
pass() {
	passed=$((passed + 1))
	left+=("$1 ($2): $3")
	say "passes over $1: $3"
}
unread() {
	say "stops asking: the node's list of $3 can't be read"
	left+=("$1 ($2): not asked, the list of $3 wasn't read")
	unlisted=1
}
for one in "${only[@]+"${only[@]}"}"; do
	if ! cut -f3 <<<"$list" | grep -qxF -- "$one"; then
		pass "$one" "-" "no session of that address stands on $from by the list"
	fi
done
# Read on a descriptor of its own, so nothing asked in the loop can
# read the sessions still to come as its own input.
while IFS=$tab read -r verdict id address quest driven reason <&3; do
	if [[ "$verdict" == pass ]]; then
		if [[ "$reason" != "not named" ]]; then
			pass "$address" "$quest" "$reason"
		fi
		continue
	fi
	# The node keeps the turn of two machines for one carry at a time,
	# an hour at the most where it never sees that carry end, so once
	# it keeps it nothing more is given or asked between them.
	if [[ -n "$short" ]]; then
		left+=("$address ($quest): not asked, the node keeps the turn of $from and $to")
		continue
	fi
	lately=$(asked_lately "$id")
	if ((lately >= 2)); then
		pass "$address" "$quest" "this program asked it $lately times inside the hour"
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
	gone)
		pass "$address" "$quest" "it no longer stands on $from by the list"
		continue
		;;
	*)
		pass "$address" "$quest" "$again, read again before its asking"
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
	gone)
		pass "$address" "$quest" "it no longer stands on $from by the list"
		continue
		;;
	*)
		pass "$address" "$quest" "$again, read again once its quest was given"
		continue
		;;
	esac
	mkdir -p "$state"
	began=$(date -u +%s)
	printf '%s\t%s\t%s\t%s\n' "$began" "$id" "$address" "$to" >>"$state/asked.tsv"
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
	if ((carried != 0)); then
		said=$(last_of "$answer")
		pass "$address" "$quest" "its carry was refused, and nothing moved: $said"
		if [[ "$said" == *" holds the turn of "* ]]; then
			short="once the node lets it go, an hour at most after it was taken"
			say "stops asking: the node keeps the turn of $from and $to for another carry," \
				"so no other is asked between them"
		fi
		continue
	fi
	# What the session says of this carry is read from the same list
	# as where it stands: one that says it refused it moved nothing
	# and is waited for no longer.
	stood="" its=""
	for ((waited = 0; waited < within; waited += 5)); do
		sleep 5
		look=$(stands_on "$id")
		stood=${look%%"$tab"*}
		its=$(of_this_carry "$before" "${look#*"$tab"}")
		if [[ "$stood" == "$to" || "$its" == refused"$tab"* ]]; then
			break
		fi
	done
	if [[ "$stood" != "$to" && "$its" == refused"$tab"* ]]; then
		said=${its#*"$tab"}
		pass "$address" "$quest" \
			"it refused its carry to $to, and nothing moved: ${said:-it says no more}"
		short=$(date -u -d "@$((began + turn_held))" +%H:%M:%SZ)
		say "stops asking: the node keeps the turn of $from and $to for that carry until" \
			"about $short, so no other is asked between them"
		short="after about $short"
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
		say "STOPS: $address isn't read on $to alone after $took s:" \
			"the list has it on ${stood:-no machine}$its"
		asked=$(date -u -d "@$began" +%H:%M:%SZ)
		left+=("$address ($quest): asked at $asked, not read back on $to")
		stopped=1
		break
	fi
	whole="not read, since no folder of arrivals was named"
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
			stopped=1
			break
		fi
		by_file=$((by_file + 1))
	fi
	moved=$((moved + 1))
	say "moved $address to $to in $took s; its arrival's file: $whole"
done 3<<<"$list"
closes
