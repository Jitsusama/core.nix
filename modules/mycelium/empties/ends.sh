# shellcheck shell=bash # a-machine.sh, which reads it, runs under bash.
# How a run of the program that empties a machine ends: its last
# lines, which count what moved, what was asked and what stayed, and
# its exit. A part of a-machine.sh, which reads it from its own folder
# once it knows what it was asked, and sets what is counted here.

# As a-machine.sh sets them, said here too so that this file read
# alone says how a failure inside it ends.
set -euo pipefail
shopt -s inherit_errexit

# What it was asked, which a-machine.sh sets before it reads this.
: "${from:?a-machine.sh reads this once it knows the machine left}"
: "${to:?a-machine.sh reads this once it knows the landing machine}"
: "${state:?a-machine.sh reads this once it knows where it keeps what it asked}"
: "${dry:?a-machine.sh reads this once it knows whether it asks}" "${tab?}"

# What a run counts as it goes: the sessions moved, those of them read
# back by an arrival's file, those passed over and each left with its
# why, whether a carry stopped the run, whether a list of the node's
# couldn't be read, and when to ask again where the node keeps a turn.
moved=0 by_file=0 passed=0 stopped=0 unlisted=0 short="" left=()
# Each session moved: its id, a tab and its address.
landed=()
# How often it went round its sessions, how many carries it asked in
# all, and how many addresses named no session has.
rounds=0 askings=0 absent=0
# Each session the run was to move, by its id, and of those it asked
# a carry of, how the last asking ended where that was a refusal:
# `refused` by the session itself, `denied` by the node, and `asked`
# else.
declare -A seen=() asked_of=()
# Of those whose carry the node refused, by their id, each whose last
# asking it refused since the machine left sent the landing machine
# as many hyphae on its own word as a machine takes on one machine's
# (gives.sh): its address, its quest and the refusal's words, a tab
# between. Another landing machine may take such a session.
declare -A full_of=()
# Of those read back by a file: how many brought their scratch, of how
# many the file said nothing of one, of how many the archive was
# still to land, and the paths that stayed behind.
came=0 unsaid=0 awaited=0 behind=0
# What may be needed and stayed on the machine left: how many paths,
# how many sessions' scratch whole and of which sessions, and whether
# the file that keeps them had no place for a session's rows.
needed=0 wholes=0 barred=() full=0

# Said of the sessions this run moved that a list of the node's, read
# as the run closes, holds on no machine: four addresses at the most.
# Each was read on the landing machine as it landed, so the run says
# no more of why than that, and where it is said.
gone_since() {
	local all gone
	all=$(printf '%s\n' "${landed[@]+"${landed[@]}"}")
	gone=$(jq -r --arg moved "$all" '
		[.Ok.Sessions[]?.id] as $listed
		| [$moved | split("\n")[] | select(length > 0) | split("\t")
			| select(.[0] as $id | $listed | index($id) | not) | .[1]] | sort
		| length as $many
		| if $many == 0 then empty else
			(if $many > 4 then .[0:4] + ["\($many - 4) more"] else . end)
			| (if length == 1 then .[0] else (.[0:-1] | join(", ")) + " and " + .[-1] end)
				+ " on no machine: " + (if $many == 1 then "it was" else "each was" end)
		end' <<<"$1") || gone=""
	[[ -z "$gone" ]] ||
		say "of those moved, the list now holds $gone read on $to as it landed, so it ended" \
			"since or the list dropped it; $to's own record of the session says which"
}

# Keeps each session the landing machine took no more of as a row of
# `another-landing.tsv` under the state folder: when, the machine
# left, the landing machine, the session's address, its quest and 240
# characters of the refusal, a tab between, in the order of their
# addresses. The file is this run's word alone, for whatever asked
# the run to read which sessions to ask onto another landing machine:
# it is written whole, to a file made beside it and renamed, and a
# run that leaves no such session takes an earlier run's away. A dry
# run asked nothing, and leaves the file as it is.
keeps_for_another() {
	local id at made one address quest why kept="$state/another-landing.tsv"
	((dry == 0)) || return 0
	if ((${#full_of[@]} == 0)); then
		rm -f "$kept"
		return 0
	fi
	at=$(date -u +%Y-%m-%dT%H:%M:%SZ)
	mkdir -p "$state"
	made=$(mktemp "$state/another-landing.XXXXXX")
	for id in "${!full_of[@]}"; do
		IFS=$tab read -r address quest why <<<"${full_of[$id]}"
		printf '%s\t%s\t%s\t%s\t%s\t%s\n' "$at" "$from" "$to" "$address" "$quest" "${why:0:240}"
	done | LC_ALL=C sort >"$made"
	mv "$made" "$kept"
	one="${#full_of[@]} sessions stay"
	((${#full_of[@]} != 1)) || one="1 session stays"
	say "$from carries no more to $to on its own word: $one, each a row of $kept," \
		"until $from is emptied to another landing machine"
}

# The run's last lines, and its end: what moved, what still stands on
# the machine left where that is read, each session left, and those
# another landing machine may take (`keeps_for_another`). An order
# that still stands is taken back first (carries.sh), so no session
# leaves for a run that ended.
closes() {
	local remain one all total still="" tried=0 refused=0 denied=0
	takes_back
	say "moved $moved, $by_file read back whole by an arrival's file and" \
		"$((moved - by_file)) by the list alone; passed over $passed"
	# A refusal stops no run, so a look at the end reads here how far
	# the run got: each session that refused is said left below, with
	# its why. A session asked more than once is counted once, by how
	# its last asking ended.
	if ((rounds > 0)); then
		for one in "${asked_of[@]+"${asked_of[@]}"}"; do
			tried=$((tried + 1))
			case "$one" in
			refused) refused=$((refused + 1)) ;;
			denied) denied=$((denied + 1)) ;;
			*) ;;
			esac
		done
		total=$((${#seen[@]} + absent))
		say "asked a carry of $tried of $total: $refused refused it themselves, the node" \
			"refused it of $denied; not asked $((total - tried))"
	fi
	if ((rounds > 1)); then
		one="$askings carries"
		((askings != 1)) || one="1 carry"
		say "went round $rounds times, a minute apart, and asked $one"
	fi
	# Said apart, so that a reader of the end alone doesn't take every
	# session moved to mean that nothing of theirs is left on $from.
	if ((by_file > 0)); then
		one="$behind paths"
		((behind != 1)) || one="1 path"
		((awaited == 0)) || still=" of $awaited the archive is still to land,"
		say "of their scratch: that of $came came, of $unsaid its arrival's file says nothing,$still" \
			"and $one stayed on $from"
	fi
	# Whether the machine left may be let go, by what stayed on it:
	# each line under 240 letters, with four sessions named at the
	# most. A whole scratch is no path, so each is counted apart and
	# left out at none.
	if ((needed > 0 || wholes > 0)); then
		one=""
		if ((needed > 0)); then
			one="$needed paths that may be needed"
			((needed != 1)) || one="1 path that may be needed"
		fi
		if ((wholes > 0)); then
			all="all of $wholes sessions' scratch"
			((wholes != 1)) || all="all of 1 session's scratch"
			one="${one:+$one and }$all"
		fi
		remain=$(printf '%s, ' "${barred[@]:0:4}")
		remain=${remain%, }
		if ((${#barred[@]} > 4)); then
			remain+=" and $((${#barred[@]} - 4)) more"
		fi
		say "$from is not to be released: $one stayed there, of $remain"
		say "$from goes once a later row of stayed-needed.tsv says each was laid" \
			"elsewhere or isn't needed"
	elif ((moved > 0)); then
		say "nothing that may be needed stayed on $from of the sessions this run moved"
	fi
	remain=$(listed sessions 2>/dev/null)
	if [[ -n "$remain" ]]; then
		gone_since "$remain"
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
	keeps_for_another
	say "no machine was stopped or unmarked, and no tree on $from was looked at:" \
		"a tree of no living session may hold work that was never pushed"
	if ((stopped == 1)); then
		exit 1
	fi
	if [[ -n "$short" ]]; then
		say "stopped short for $short"
		exit 75
	fi
	if ((unlisted == 1 || full == 1)); then
		exit 69
	fi
	exit 0
}
