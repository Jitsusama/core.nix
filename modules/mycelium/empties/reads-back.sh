# shellcheck shell=bash # a-machine.sh, which reads it, runs under bash.
# How the program that empties a machine reads one carry back: where
# the session stands by the node's list, what it says of its own
# carry, and what its arrival's file says. A part of a-machine.sh,
# which reads it from its own folder once it knows what it was asked.

# As a-machine.sh sets them, said here too so that this file read
# alone says how a failure inside it ends.
set -euo pipefail
shopt -s inherit_errexit

# What it was asked, which a-machine.sh sets before it reads this.
: "${to:?a-machine.sh reads this once it knows the landing machine}"
: "${asks[0]:?a-machine.sh reads this once it knows whom it asks}"
: "${arrivals?}"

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

# What a session's arrival says of its quest's scratch, by its file
# here, one `came_whole` read as whole. Its first line is `laid`,
# `unlaid` where the carry brought it and it wasn't laid where the
# session landed, `unsaid` where the file says nothing of it, as an
# older harness's does, or `unread` where what it says doesn't read:
# only a `scratch` that is an object whose `laid` is true or false,
# whose `files` and `bytes` are whole numbers, and whose `stayed`,
# where it says one, lists objects that each say a `path` in words.
# A whole number is one under 2 to the 53rd, which jq says digit for
# digit and this shell can sum; a larger one doesn't read.
# Under `laid` and `unlaid` comes a line of the files and bytes that
# came, then `stayed`, a tab and a path with its why for each path
# that stayed on the machine left, sixteen at the most, and `more`, a
# tab and how many more stayed. A path and a why are a session's
# words, said with no control character in them and 200 characters
# each at the most.
scratch_came() {
	local file="$arrivals/$1/outbox.from-$to/$2.arrival.json"
	jq -r '
		def plain: tostring | gsub("\\p{Cc}"; " ") | .[0:200];
		def whole: type == "number" and . >= 0 and . == floor and . < 9007199254740992;
		def of($one; $many): if . == 1 then "1 " + $one else "\(.) " + $many end;
		if (type != "object") or (has("scratch") | not) then "unsaid"
		else .scratch as $s
		| ($s | if type == "object" then .stayed // [] else null end) as $stayed
		| if ($stayed | type) != "array" or ($s.laid | type) != "boolean"
			or ($s.files | whole | not) or ($s.bytes | whole | not)
			or (($s.more // 0) | whole | not)
			or ($stayed | all(type == "object" and (.path | type) == "string") | not)
		then "unread"
		else (if $s.laid then "laid" else "unlaid" end),
			($s.files | of("file"; "files")) + ", " + ($s.bytes | of("byte"; "bytes")),
			($stayed[0:16][]
				| "stayed\t" + (.path | plain) + " (" + (.why // "it says no why" | plain) + ")"),
			(([($stayed | length) - 16, 0] | max) + ($s.more // 0)
				| select(. > 0) | "more\t\(.)")
		end end' "$file" 2>/dev/null || echo unread
}

# The last line a command said, whole, since a refusal ends on what
# its asker is to do, and with no control character in it.
last_of() {
	printf '%s\n' "$1" | tail -n 1 | jq -Rr 'gsub("\\p{Cc}"; " ")'
}
