# shellcheck shell=bash # a-machine.sh, which reads it, runs under bash.
# How the program that empties a machine reads one carry back: where
# the session stands by the node's list, what it says of its own
# carry, and what its arrival's file says, with what it keeps of the
# paths that file says stayed. A part of a-machine.sh, which reads
# it from its own folder once it knows what it was asked.

# As a-machine.sh sets them, said here too so that this file read
# alone says how a failure inside it ends.
set -euo pipefail
shopt -s inherit_errexit

# What it was asked, which a-machine.sh sets before it reads this.
: "${to:?a-machine.sh reads this once it knows the landing machine}"
: "${asks[0]:?a-machine.sh reads this once it knows whom it asks}"
: "${arrivals?}"
: "${from:?a-machine.sh reads this once it knows the machine left}"
: "${state:?a-machine.sh reads this once it knows where it keeps what it asked}"

# What the session of an id says of its own carry in a list, as its
# harness lays it in its presence (`carry`): that word whole on one
# line, `null` where it says none.
carry_said() {
	jq -c --arg id "$1" \
		'[.Ok.Sessions[]? | select(.id == $id) | (try .presence.carry catch null)][0]'
}

# What the node asked says of the carry of the session of an id, in
# a list whose word of that session is its own machine's node's
# (`listed`): `{"carry": …}` on one line, the carry `null` where it
# says none, and `null` alone where the list is the node's own.
carry_told() {
	jq -c --arg id "$1" '[.Ok.Sessions[]? | select(.id == $id) | .told][0]'
}

# Where a session stands by a list of the node's, read once for every
# carry out (`looks`): its machines, joined by a comma, and none where
# that list is empty, as one that couldn't be read is; then a tab and
# what it says of its own carry (`carry_said`).
stands_on() {
	local on its
	on=$(jq -r --arg id "$1" \
		'[.Ok.Sessions[]? | select(.id == $id) | .machine] | unique | join(",")' \
		<<<"${2:-null}")
	its=$(carry_said "$1" <<<"${2:-null}")
	printf '%s\t%s\n' "$on" "$its"
}

# What a session says of the carry asked of it just now, read from
# what it says of its carry: `refused`, `waiting` or `carrying`, then a
# tab and its why or since when, with no control character in it and
# 400 characters at the most. Nothing where it says none of those of
# the landing machine, or says only what it said BEFORE the asking,
# which is an earlier carry's word. No time it says is held to this
# machine's clock.
# A session's own machine's node says its carry without its why,
# which stays in the session's record there. So where TOLD, what the
# node asked says of that carry (`carry_told`), is of a list so
# laid, the why is the one that node was told of the same carry (to
# the same machine, in the same state, since the same instant), and
# where it was told of none such, where the why is to be read.
of_this_carry() {
	jq -rn --arg before "$1" --arg now "$2" --arg to "$to" --arg told "${3:-null}" \
		--arg from "$from" '
		def plain: (. // "") | tostring | gsub("\\p{Cc}"; " ") | .[0:400];
		def at: (try (tostring | sub("\\.[0-9]+Z$"; "Z") | fromdateiso8601) catch null) // .;
		(try ($before | fromjson) catch null) as $before
		| (try ($now | fromjson) catch null) as $now
		| (try ($told | fromjson) catch null) as $told
		| if ($now | type) != "object" or $now == $before
			or (($now.to // "" | tostring | ascii_downcase) != ($to | ascii_downcase))
		then empty
		elif $now.state == "refused" and $told != null
		then ($told.carry | if type == "object" and .to == $now.to and .state == $now.state
				and (.since | at) == ($now.since | at)
			then .why | plain
			else "why it refused is in its own record on \($from)" end) as $why
			| "refused\t" + $why
		elif $now.state == "refused" then "refused\t" + ($now.why | plain)
		elif $now.state == "waiting" or $now.state == "carrying"
		then $now.state + "\t" + ($now.since | plain)
		else empty end'
}

# Whether a session's arrival, its carry asked at a second, came whole,
# by its file here: `whole`, or what the file is otherwise, in words
# that end a line of this program's. A file older than the asking is
# an earlier carry's. The landing machine writes the file twice: as
# the arrival starts, saying only that it is `arriving`, and as it
# ends, saying whether it came whole; the first is no word of how it
# ended, and is said as still under way since its own time.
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
		elif .arriving == true then "still says it is under way since " + .at[0:40]
		else "says it didn'"'"'t come whole" end' "$file" 2>/dev/null ||
		echo "holds no record that reads"
}

# When a session's arrival ended, by its file here, one `came_whole`
# read as whole: the time the landing machine wrote in it, by that
# machine's clock, or nothing where it says none in words.
ended_at() {
	local file="$arrivals/$1/outbox.from-$to/$2.arrival.json"
	jq -r '.at | strings | gsub("\\p{Cc}"; " ") | .[0:40]' "$file" 2>/dev/null || true
}

# What a session's arrival says of its quest's scratch, by its file
# here, one `came_whole` read as whole, from the landing machine or
# from one named after the session. Its first line is `laid`,
# `unlaid` where the carry brought it and it wasn't laid where the
# session landed, `unsaid` where the file says nothing of it, as an
# older harness's does, or `unread` where what it says doesn't read:
# only a `scratch` that is an object whose `laid` is true or false,
# whose `files` and `bytes` are whole numbers, and whose `stayed`,
# where it says one, lists objects that each say a `path` in words.
# What stayed is said in two lists: `stayed`, what the laying left of
# the archive, and `packed`, where it says one, what the packing left
# out of it (its own `stayed` and `more`, held to the same shape).
# A whole number is one under 2 to the 53rd, which jq says digit for
# digit and this shell can sum; a larger one doesn't read.
# Under `laid` and `unlaid` comes a line of the files and bytes that
# came; then `count`, a tab and how many paths that may be needed
# stayed on the machine left; then a line for each path that stayed,
# the laying's first, 64 at the most: `needed`, or `design` where the
# arrival says the path isn't needed (`needed: false`: it stays by
# design), a tab, the path, a tab and its why; and `more`, a tab and how many more stayed
# unnamed. The count is the arrival's own (`stayedNeeded`) where that
# is a whole number no smaller than the paths it names as needed.
# Where it says none, every path it doesn't name counts as one that
# may be needed, and where it says one that doesn't read, every path
# does. A path and a why are a session's words, said with no control
# character in them, so no tab, and 200 characters each at the most.
scratch_came() {
	local file="$arrivals/$1/outbox.from-${3:-$to}/$2.arrival.json"
	jq -r '
		def plain: tostring | gsub("\\p{Cc}"; " ") | .[0:200];
		def whole: type == "number" and . >= 0 and . == floor and . < 9007199254740992;
		def of($one; $many): if . == 1 then "1 " + $one else "\(.) " + $many end;
		if (type != "object") or (has("scratch") | not) then "unsaid"
		else .scratch as $s
		| ($s | if type == "object" then .stayed // [] else null end) as $laying
		| ($s | if type == "object" then .packed // {} else null end) as $p
		| ($p | if type == "object" then .stayed // [] else null end) as $packing
		| if ($laying | type) != "array" or ($packing | type) != "array"
			or ($s.laid | type) != "boolean"
			or ($s.files | whole | not) or ($s.bytes | whole | not)
			or (($s.more // 0) | whole | not) or (($p.more // 0) | whole | not)
			or ([$laying[], $packing[]]
				| all(type == "object" and (.path | type) == "string") | not)
		then "unread"
		else ($s | has("stayedNeeded") and (.stayedNeeded | whole | not)) as $doubted
		| [$laying[], $packing[]] as $stayed
		| $stayed[0:64] as $named
		| ([$named[] | select($doubted or .needed != false)] | length) as $listed
		| (([($stayed | length) - 64, 0] | max) + ($s.more // 0) + ($p.more // 0)) as $more
		| (if $s.stayedNeeded | whole then [$s.stayedNeeded, $listed] | max
			else $listed + $more end) as $needed
		| (if $s.laid then "laid" else "unlaid" end),
			($s.files | of("file"; "files")) + ", " + ($s.bytes | of("byte"; "bytes")),
			"count\t\($needed)",
			($named[]
				| (if $doubted or .needed != false then "needed" else "design" end)
				+ "\t" + (.path | plain) + "\t" + (.why // "it says no why" | plain)),
			($more | select(. > 0) | "more\t\(.)")
		end end' "$file" 2>/dev/null || echo unread
}

# Whether the lines of what stayed of a session's scratch
# (`scratch_came`'s, from its third on) name the archive of that
# scratch, by the session's id, as one that may be needed. An
# arrival names it so where the session came on ahead of the
# archive, or where the archive landed and wasn't laid, and either
# way the session's own pi lays it at a later look. The name is the
# whole path, so another session's archive and a file a session
# named alike under a folder of its scratch are none.
archive_follows() {
	local line
	for line in "${@:2}"; do
		if [[ "$line" == "needed$tab$1.scratch.tar$tab"* ]]; then
			return 0
		fi
	done
	return 1
}

# The last line a command said, whole, since a refusal ends on what
# its asker is to do, and with no control character in it.
last_of() {
	printf '%s\n' "$1" | tail -n 1 | jq -Rr 'gsub("\\p{Cc}"; " ")'
}

# The word a giving that failed says why by, in the answer it printed
# (`reason`), or nothing where it printed none: `ended` of a quest
# that ended, which the machine that gives shares no longer, so it is
# given to no machine. Read from the line of JSON alone, since the
# words beside it are for a person.
ungiven_for() {
	jq -Rr 'fromjson? | objects | .reason | strings' <<<"$1" | tail -n 1
}

# What a carry that was refused said: its last line and, where that
# says only that a step failed «as it said», that step's own words
# after it. A carry says each step as a line of JSON before the line
# it ends on, and the step that failed says why in its own.
refusal_of() {
	local last why=""
	last=$(last_of "$1")
	if [[ "$last" == *" failed, as it said" ]]; then
		why=$(printf '%s\n' "$1" | jq -Rr 'fromjson?
			| select(type == "object" and .state == "failed") | .said | strings
			| gsub("\\p{Cc}"; " ")' | tail -n 1)
	fi
	printf '%s\n' "$last${why:+: $why}"
}

# Appends a row to `stayed-needed.tsv` under the state folder: when,
# the machine left, the session's address, its quest, a path and why,
# a tab between. A release of that machine is decided from the file,
# runs later, and never from a disk: a row stands until a later row
# of the same machine, address and path says in its why «laid: » and
# by what road, or «not needed: » and who said so, which whoever lays
# it or holds the session appends. A why this program writes opens
# with a word of its own, «stayed: » or «not told: », so that none a
# session's arrival gave can open as one that ends a row.
row() {
	local at
	at=$(date -u +%Y-%m-%dT%H:%M:%SZ)
	mkdir -p "$state"
	printf '%s\t%s\t%s\t%s\t%s\t%s\n' "$at" "$from" "$1" "$2" "$3" "$4" \
		>>"$state/stayed-needed.tsv"
	if [[ " ${barred[*]-} " != *" $1 "* ]]; then
		barred+=("$1")
	fi
}

# Keeps that a path of a session's scratch stayed on the machine left
# and may be needed (`row`). One path stands behind the row unless it
# says how many, and the row is said unless it is told not to.
keeps() {
	row "$1" "$2" "$3" "stayed: $4"
	needed=$((needed + ${5:-1}))
	if [[ -z "${6:-}" ]]; then
		say "of $1's scratch, stayed on $from and may be needed: $3 ($4)"
	fi
}

# Keeps a session's whole scratch as one that may be needed, a
# scratch no file says came: as `stayed`, with what is known of it,
# or as `not told`, where nothing says what stayed. A whole scratch
# is no path, and is counted apart.
keeps_all() {
	local said=$4
	[[ "$3" == stayed ]] || said="$3: $4"
	row "$1" "$2" "all of it" "$3: $4"
	wholes=$((wholes + 1))
	say "of $1's scratch, stayed on $from and may be needed: all of it ($said)"
}

# Says each path of a session's scratch that stayed on the machine
# left with its why, sixteen at the most, and keeps each that may be
# needed, said or not (`keeps`), from what its arrival's file says
# (the lines `scratch_came` reads of it, from its third on).
stays() {
	local line kind path named=0 said=0 count=0 more=0
	for line in "${@:3}"; do
		kind=${line%%"$tab"*} line=${line#*"$tab"}
		case "$kind" in
		count) count=$line ;;
		more) more=$line ;;
		needed)
			path=${line%%"$tab"*}
			said=$((said + 1)) named=$((named + 1))
			if ((said > 16)); then
				keeps "$1" "$2" "$path" "${line#*"$tab"}" 1 unsaid
			else
				keeps "$1" "$2" "$path" "${line#*"$tab"}"
			fi
			;;
		design)
			said=$((said + 1))
			if ((said <= 16)); then
				say "of $1's scratch, stayed on $from by design:" \
					"${line%%"$tab"*} (${line#*"$tab"})"
			fi
			;;
		*) ;;
		esac
	done
	behind=$((behind + said + more))
	if ((said > 16)); then
		more=$((more + said - 16))
	fi
	if ((more > 0)); then
		say "of $1's scratch, stayed on $from and not named: $more more"
	fi
	if ((count > named)); then
		keeps "$1" "$2" "$((count - named)) not named" \
			"its arrival's file names no more" "$((count - named))" unsaid
	fi
}
