# shellcheck shell=bash # a-machine.sh, which reads it, runs under bash.
# How the program that empties a machine asks the sessions of one
# quest together: the node carries every session of a quest on a
# machine in one carry, so they are given, asked and counted as one,
# each is judged again before that, and each is read back by its own
# arrival's file. A part of a-machine.sh, which reads it from its own
# folder once it knows what it was asked.

# As a-machine.sh sets them, said here too so that this file read
# alone says how a failure inside it ends.
set -euo pipefail
shopt -s inherit_errexit

# What it was asked, which a-machine.sh sets before it reads this.
: "${from:?a-machine.sh reads this once it knows the machine left}"
: "${to:?a-machine.sh reads this once it knows the landing machine}"
: "${state:?a-machine.sh reads this once it knows where it keeps what it asked}"
: "${tab?}" "${nl?}"
# What a run counts as it goes, which ends.sh sets before this is
# read.
: "${askings?}" "${#asked_of[@]}"

# Those asked together: the ids and addresses of a quest's sessions
# on the machine left, the one the list says first leading; how a
# line names them; and what each said of its carry in the list it
# was last judged from.
group=() group_at=() group_before=() those=""
# Whether they fit, judged again (`fits_again`): `yes`, `no`, or
# `unread` where the list of sessions can't be read.
fits=yes
# Of a carry the node made in part: those it told and carried on and
# those it told nothing, a comma and a space between addresses.
went_on="" stayed_on=""
# Whether one of them was asked as often as this program asks one
# inside thirty minutes (`asked_enough`).
enough=0

# Takes as those asked together the session of an id and an address
# and the others of its quest on the machine, as `judged` says them.
gathers() {
	local one others=() last
	group=("$1") group_at=("$2") group_before=()
	if [[ "$3" != - ]]; then
		IFS=, read -ra others <<<"$3"
		for one in "${others[@]}"; do
			group+=("${one%%=*}")
			group_at+=("${one#*=}")
		done
	fi
	those=$2
	if ((${#group_at[@]} > 1)); then
		last=${group_at[-1]}
		those=$(printf '%s, ' "${group_at[@]:0:${#group_at[@]}-1}")
		those="${those%, } and $last"
	fi
}

# Says of each of those asked together what a-machine.sh says of one
# passed over (`pass` or `later`): its quest and why.
each() {
	local at
	for at in "${group_at[@]}"; do
		"$1" "$at" "$2" "$3"
	done
}

# Keeps each of those asked together, of a quest, as left, with why.
leaves_each() {
	local at
	for at in "${group_at[@]}"; do
		left+=("$at ($1): $2")
	done
}

# Passes over those asked together, of a quest, where this program
# asked one of them thirty times inside thirty minutes: that one for
# it, and the others since their quest goes whole. And where a carry
# of one, asked by this run, is kept for an order that stands
# (carries.sh): each for what a minute may end, that one as it was
# said as it refused, since the node tells no session a second carry
# beside one on its way.
asked_enough() {
	local n at times most=0 worst=""
	enough=0
	for n in "${!group[@]}"; do
		[[ -z "${out_why[${group[n]}]-}" ]] || enough=1
	done
	if ((enough == 1)); then
		for n in "${!group[@]}"; do
			at=${out_why[${group[n]}]-}
			later "${group_at[n]}" "$1" \
				"${at:-its hypha goes whole, and an order of it to $to stands}"
		done
		return 0
	fi
	for n in "${!group[@]}"; do
		times=$(asked_lately "${group[n]}")
		((times <= most)) || most=$times worst=${group_at[n]}
	done
	enough=$((most >= 30))
	((enough == 1)) || return 0
	for at in "${group_at[@]}"; do
		if [[ "$at" == "$worst" ]]; then
			pass "$at" "$1" "this program asked it $most times inside thirty minutes"
		else
			pass "$at" "$1" "its hypha goes whole, and this program asked $worst of it\
 $most times inside thirty minutes"
		fi
	done
}

# Keeps that each of those asked together was asked at a second, in
# the file a run counts its askings from. How a session's last asking
# ended is what the end counts it by and keeps it for another landing
# machine by, and what comes of this asking is said though the one
# before came to the same.
asked_at() {
	local n id
	mkdir -p "$state"
	for n in "${!group[@]}"; do
		id=${group[n]}
		printf '%s\t%s\t%s\t%s\n' "$1" "$id" "${group_at[n]}" "$to" >>"$state/asked.tsv"
		asked_of["$id"]=asked
		unset "told[${group_at[n]}]" "full_of[$id]"
	done
	askings=$((askings + 1))
}

# The carries of those asked together, of a quest, are out since a
# second, each read back by itself (carries.sh); given the addresses
# a carry made in part took, only theirs.
go_out() {
	local n
	for n in "${!group[@]}"; do
		if [[ -n "${3-}" && ", $3, " != *", ${group_at[n]}, "* ]]; then
			continue
		fi
		goes_out "${group[n]}" "${group_at[n]}" "$1" "${group_before[n]}" "$2"
	done
}

# The node refused the carry of those asked together, of a quest:
# each is counted so but one a carry made in part took, and one such
# a carry left is said and asked again as the run next goes round.
denied() {
	local n id
	for n in "${!group[@]}"; do
		if [[ -n "$went_on" && ", $went_on, " == *", ${group_at[n]}, "* ]]; then
			continue
		fi
		id=${group[n]}
		asked_of["$id"]=denied
		if [[ -n "$went_on" ]]; then
			later "${group_at[n]}" "$1" "the node told it nothing of its hypha's carry, \
which took $went_on, and it is still on $from"
		fi
	done
}

# Judges each of those asked together again, of a quest, from a list
# read now, and keeps what each says of its carry there. They fit
# only where each is asked still and the first has the others of its
# quest on the machine that it had as they were gathered; else each
# is said passed over, with when it was read.
fits_again() {
	local n again why still=()
	fits=yes
	for n in "${!group[@]}"; do
		again=$(judged_now "${group[n]}")
		group_before[n]=${again#*"$nl"}
		again=${again%%"$nl"*}
		case "$again" in
		ask"$tab"*)
			if ((n == 0)) && [[ "${again#*"$tab"}" != "$2" ]]; then
				fits=others
			fi
			still+=("${group_at[n]}")
			;;
		"")
			unread "${group_at[n]}" "$1" sessions
			fits=unread
			return
			;;
		*)
			fit_no_more "${group_at[n]}" "$1" "$again" "$3"
			fits=no
			;;
		esac
	done
	case "$fits" in
	yes) return ;;
	no) why="its hypha goes whole, and a session of it fits no more, $3" ;;
	*) why="its hypha has other sessions on $from than it had, $3" ;;
	esac
	fits=no
	for n in "${still[@]+"${still[@]}"}"; do
		later "$n" "$1" "$why"
	done
}

# Whether what a refused carry said is the node's word for a carry
# made in part, and then whom it carried on (`went_on`) and whom it
# told nothing (`stayed_on`): it told one session of the quest and
# could not tell a later one, so those told left and the rest stand.
# One that names none of those asked together as carried on is taken
# as any other refusal. It says a carry made in part as it finds one.
in_part() {
	local at said='; told by then, and carried on to [^:]+: ([^;]+); '
	said+='told nothing, and still on [^:]+: ([^;]+); ask the carry again'
	went_on="" stayed_on=""
	if [[ ! "$1" =~ $said ]]; then
		return
	fi
	for at in "${group_at[@]}"; do
		if [[ ", ${BASH_REMATCH[1]}, " == *", $at, "* ]]; then
			went_on=${BASH_REMATCH[1]} stayed_on=${BASH_REMATCH[2]}
			say "the carry of $those was made in part: $went_on left for $to, and" \
				"$stayed_on was told nothing"
			return
		fi
	done
}

# The addresses a carry's answer says the node handed that are none
# of those asked together, a comma and a space between, with no
# control character in them; nothing where it says none, or names no
# session handed.
handed_beside() {
	local one at handed beside=""
	handed=$(jq -Rr 'fromjson?
		| select(type == "object" and (.handed | type) == "array")
		| .handed[] | strings | gsub("\\p{Cc}"; " ") | .[0:80]' <<<"$1")
	while IFS= read -r one; do
		[[ -n "$one" ]] || continue
		for at in "${group_at[@]}"; do
			[[ "${one^^}" != "${at^^}" ]] || continue 2
		done
		beside+="${beside:+, }$one"
	done <<<"$handed"
	printf '%s\n' "$beside"
}
