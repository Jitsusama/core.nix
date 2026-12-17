# shellcheck shell=bash # a-machine.sh, which reads it, runs under bash.
# Which machine the program that empties a machine takes as fit and
# which session it asks, read from the node's own lists: a part of
# a-machine.sh, which reads it from its own folder once it knows what
# it was asked.

# As a-machine.sh sets them, said here too so that this file read
# alone says how a failure inside it ends.
set -euo pipefail
shopt -s inherit_errexit

# What it was asked, which a-machine.sh sets before it reads this.
: "${from:?a-machine.sh reads this once it knows the machine left}"
: "${to:?a-machine.sh reads this once it knows the landing machine}"
: "${asks[0]:?a-machine.sh reads this once it knows whom it asks}"
: "${all?}" "${named?}" "${with_waits?}" "${typed?}" "${state?}" "${tab?}"
# Whether the landing machine says a carry onto it lays again what a
# session has standing to the person, as `unfit` last read it.
: "${to_wants?}"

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
# and read back, or nothing. One whose system declares neither
# `arrives_fenced` nor the unit its sessions leave by (`leaves_by`)
# runs a build older than the carry asked here: a worker machine says
# the first, and a machine a person works at, whose own node carries a
# session off it at that unit's asking, the second.
# `unlisted` where the list of machines can't be read.
unready() {
	local list
	list=$(listed machines)
	if [[ -z "$list" ]]; then
		echo unlisted
		return
	fi
	jq -r --arg from "$from" '
		[.Ok.Machines[] | select(.name == $from)] as $found
		| ($found[0].declared.leaves_by
			| if type == "string" then length > 0 else false end) as $leaves
		| if ($found | length) == 0
			then "no machine of that name is listed; `mycelium machines` names each"
			elif $found[0].state != "ready"
			then "it is \($found[0].state), not ready; "
				+ "ask again once `mycelium machines` says it is"
			elif ($found[0].declared.arrives_fenced // false) != true and ($leaves | not)
			then "its system doesn'"'"'t declare `arrives_fenced`; "
				+ "switch it to a system that does first"
			else "" end' <<<"$list"
}

# Three lines of the landing machine, or `unlisted` alone where the
# list of machines can't be read. First, why it takes no arrival now,
# or nothing. Second, `wants` where its line says a carry onto it lays
# again what a session has standing to the person (`wants` is `true`),
# and `wants-not` else: a line with no such word is a harness that
# lays none again. Third, `calm`, or how busy it is where over half
# its cores were at work as it last said (`cpu.busy`), which bars a
# landing for now and not for the run; one that says no such number
# is read as calm. What a carry onto it takes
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
		([.Ok.Machines[] | select(.name == $to)][0] // null) as $m
		| ($m.declared.carry_takes | (try fromjson catch null)) as $takes
		| ($m.cpu.busy // null) as $busy
		| (if $m == null
				then "no machine of that name is listed; `mycelium machines` names each"
				elif $m.state != "ready"
				then "it is \($m.state), not ready; ask again once it is, or name another"
				elif ($m.declared.arrives_fenced // false) != true
				then "its system doesn'"'"'t declare `arrives_fenced`; "
					+ "switch it to a system that does first, or name another"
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
				else "" end),
			(if ($takes | type) == "object" and $takes.wants == true
				then "wants" else "wants-not" end),
			(if ($busy | type) == "number" and $busy > 0.5
				then "at work on \($busy) of its cores, and nothing lands past a half"
				else "calm" end)' <<<"$list"
}

# Each session on the machine left, a line each: whether it is asked
# (`ask`), passed over for what a minute may end, a turn or a command
# out (`wait`), or passed over for the whole run (`pass`), its id,
# address, quest, whether the person drives it, whether it is asked
# after the others, the others of its quest on the machine (`-` or an
# `ID=ADDRESS` each, a comma between), and why it is passed over;
# those asked first, of them those asked after the others last, and
# those not driven first. The node carries every session of a quest
# on a machine in one carry, so those are judged as one: none is
# asked unless each is named and fit, one barred or not named bars
# them all, one a minute may free has them all wait, and all are
# asked after the others where one of them is.
# One the person spoke to is passed over for that never: it is asked
# after the others, as one they spoke to inside a day (1), one whose
# word of when can't be read (2) and, asked for every session, one
# they wrote in that says no time (3), since when they spoke to one
# is its presence's own word, which only a newer build says. One
# with something standing to the person is asked only where the
# landing machine says a carry onto it lays that again (`to_wants`).
# What a presence says under `leases`
# is what its harness leases, never a lease held, so it is no reason
# here: a lease a session holds is in no list, and its carry is
# refused by the session itself. What a session says of its own
# command is said with no control character in it, since a session's
# words must reach nobody's terminal as they came.
judged() {
	local day brought
	day=$(($(date -u +%s) - 86400))
	brought=$(brought_there)
	jq -r --arg from "$from" --argjson all "$all" --argjson only "$named" \
		--argjson brought "$brought" \
		--argjson waits "$with_waits" --argjson day "$day" --argjson typed "$typed" \
		--arg to "$to" --argjson wants "$to_wants" '
		# The commands a session has out that its harness does not say
		# it lays again where the session arrives: only `true` says so,
		# and what is no list is one command not laid again.
		def kept: (try .presence.waits catch null)
			| if . == null then []
				elif type == "array"
				then map(select((try .laidAgain catch null) != true))
				else [.] end;
		# What a session has standing to the person, as its harness lays
		# it in its presence (`wanting`): a question, an approval or a
		# block of theirs to answer. `unread` where that is no list or
		# holds what is no object, since it may be one of those.
		def stands: (try .presence.wanting catch null)
			| if . == null then null
				elif type != "array" or any(.[]; type != "object") then "unread"
				else [.[] | select(.forPerson == true) | .kind
					| {question: "a question", approval: "an approval",
						blocked: "a block"}[tostring] // empty][0]
				end;
		# Whether a session is still there to carry: any but one that
		# ended, and one that ended only where it waits parked for its
		# holder to start it again. One ended for good is left where it
		# lies by a carry of its quest, so it keeps no other from one.
		def there: .state != "ended" or (try .presence.state catch null) == "parked";
		# Whether a session is asked after the others, and why: one the
		# person spoke to inside a day (1), one whose word of when can'"'"'t
		# be read (2), and, asked for every session, one they wrote in
		# that says no time (3).
		def late:
			(.presence.spoken_at // null) as $said
			| .address as $address
			| (if $typed != null
				then (if $typed | index($address // "" | tostring | ascii_upcase)
					then $day + 1 else 0 end)
				elif $said == null then null
				else (try ($said | sub("\\.[0-9]+Z$"; "Z") | fromdateiso8601) catch "unread")
				end) as $spoke
			| if $spoke == "unread" then 2
				elif $spoke != null and $spoke > $day then 1
				elif $all == 1 and $spoke == null and .presence.driven != false then 3
				else 0 end;
		# Whether the run was asked to move a session.
		def named: $all != 0 or ((.address as $a | $only | index($a)) != null);
		# Whether what bars a session is what a minute may end.
		def passing: . == "it is in a turn" or startswith("it has a command out: ");
		# Whether one of a quest stands apart from those the run moves:
		# on a machine that is neither the one left nor, for one this
		# program asked a carry of, the landing machine. A
		# carry the node made in part leaves a quest on both, and the
		# rest are asked after those it took.
		def apart: .machine != $from
			and ((.machine == $to and ((.id as $id | $brought | index($id)) != null)) | not);
		# What bars a session whatever the others of its quest are at,
		# those still there to carry being `$kin`; nothing where nothing
		# of its own does.
		def alone($kin):
			if .quest == null then "it has no quest, and a carry names a quest"
			elif (there | not) then "it ended and waits for no start, so a carry would find none of it"
			elif any($kin[]; apart)
			then "its quest has a session on a second machine"
			elif .presence == null
			then "its presence isn'"'"'t in the list, so what it is at can'"'"'t be read"
			elif (.state == "busy") or (.presence.busy // false)
			then "it is in a turn"
			elif .window != null then "a terminal is joined to it"
			elif $wants == 0 and stands == "unread"
			then "what it has standing to the person can'"'"'t be read"
			elif $wants == 0 and stands != null
			then "it has \(stands) standing to the person, "
				+ "which \($to) doesn'"'"'t say it lays again"
			elif $waits == 0 and (kept | length) > 0
			then "it has a command out: " + ((try kept[0].label catch null) // "" | tostring
				| gsub("\\p{Cc}"; " ") | .[0:80])
			else "" end;
		.Ok.Sessions as $every
		| $every[] | select(.machine == $from) | . as $one
		| ([$every[] | select(.quest != null and .quest == $one.quest and there)]) as $kin
		| ([$kin[] | select(.machine == $from and .id != $one.id)] | sort_by(.id)) as $with
		| alone($kin) as $own
		| ([$with[] | {address: (.address | tostring), named: named, why: alone($kin)}]) as $theirs
		| ([$theirs[] | select(.named | not)][0]) as $unnamed
		| ([$theirs[] | select(.named and .why != "" and (.why | passing | not))][0]) as $barred
		| ([$theirs[] | select(.named and .why != "")][0]) as $busy
		| (if (named | not) then ["pass", "not named"]
			elif $own != "" and ($own | passing | not) then ["pass", $own]
			elif $unnamed != null
			then ["pass", "its quest goes whole, and \($unnamed.address) of it on this "
				+ "machine isn'"'"'t named: name it too"]
			elif $barred != null
			then ["pass", "its quest goes whole, and \($barred.address) of it is passed "
				+ "over: \($barred.why)"]
			elif $own != "" then ["wait", $own]
			elif $busy != null
			then ["wait", "its quest goes whole, and \($busy.address) of it isn'"'"'t at "
				+ "rest: \($busy.why)"]
			else ["ask", ""] end) as $judged
		| [$judged[0], .id, .address, (.quest // "-"),
			((.presence.driven // false) | tostring),
			([late, ($with[] | late)] | max),
			(if ($with | length) == 0 then "-"
				else [$with[] | "\(.id)=\(.address)"] | join(",") end),
			$judged[1]]
		| @tsv' | sort -t "$tab" -k1,1 -k6,6 -k5,5
}

# The ids of the sessions this program asked a carry of, by the file
# it keeps its askings in, as a list.
brought_there() {
	if [[ ! -f "$state/asked.tsv" ]]; then
		echo '[]'
		return
	fi
	cut -f2 "$state/asked.tsv" | jq -Rsc 'split("\n") | map(select(. != "")) | unique'
}

# How often this program asked a session inside thirty minutes.
asked_lately() {
	local since
	since=$(($(date -u +%s) - 1800))
	if [[ ! -f "$state/asked.tsv" ]]; then
		echo 0
		return
	fi
	awk -F '\t' -v id="$1" -v since="$since" \
		'$2 == id && $1 >= since { n++ } END { print n + 0 }' "$state/asked.tsv"
}

# How the session of an id reads by a list read now: «ask», «gone»
# where it no longer stands on the machine, else how it is passed
# over (`wait` or `pass`, as `judged` says), a tab and its why; nothing
# where the list can't be read. After «ask», a tab and the others of
# its quest on the machine as `judged` says them, and on a line of its
# own what the session says of its carry in that same list.
judged_now() {
	local anew again
	anew=$(listed sessions 2>/dev/null)
	if [[ -z "$anew" ]]; then
		return
	fi
	again=$(judged <<<"$anew" | awk -F '\t' -v id="$1" \
		'$2 == id { print $1 "\t" ($1 == "ask" ? $7 : $8) }')
	if [[ -z "$again" ]]; then
		echo gone
	else
		echo "$again"
		if [[ "${again%%"$tab"*}" == ask ]]; then
			carry_said "$1" <<<"$anew"
		fi
	fi
}
