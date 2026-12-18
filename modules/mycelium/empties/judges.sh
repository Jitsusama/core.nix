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
: "${all?}" "${named?}" "${typed?}" "${state?}" "${tab?}"
# Whether the landing machine says a carry onto it lays again what a
# session has standing to the person, as `unfit` last read it.
: "${to_wants?}"

# A list of the node's, or, where it can't be read, nothing, and a
# line saying so. One the node answers well with no list in it is not
# read either: every reader here would take it as a list of none.
#
# The list of sessions is that of the node asked with the sessions
# of the machine left said as that machine's own node says them
# (`mycelium sessions --on`), the word they are judged by: a node
# is told another machine's sessions cut to what routing reads, and
# only its own node says each whole. That machine is asked first,
# and each of its records is laid in place of what the node asked
# says of that machine, keeping beside it (`told`) what the node
# asked says of that session's carry, which alone says why one was
# refused. Where that machine no longer answers, nothing is read.
# With a session id after `sessions`, only its hypha is wanted.
listed() {
	local list there
	if [[ "$1" == machines ]]; then
		if ! list=$("${asks[@]}" machines -o json </dev/null) ||
			! jq -e '.Ok.Machines | type == "array"' >/dev/null 2>&1 <<<"$list"; then
			say "the node's list of $1 can't be read, so nothing more is asked" >&2
			return
		fi
	else
		if ! there=$("${asks[@]}" sessions --on "$from" -o json </dev/null) ||
			! jq -e '.Ok.SessionsOn | type == "array"' >/dev/null 2>&1 <<<"$there"; then
			say "$from's own node no longer answers of its sessions," \
				"so nothing more is asked" >&2
			return
		fi
		# The filter is one jq call. Its failure means no list, not an exit.
		# shellcheck disable=SC2310
		if ! list=$(
			{
				printf '%s\n' "$there"
				"${asks[@]}" sessions -o json </dev/null
			} | sessions_together "${2-}"
		); then
			say "the node's list of $1 can't be read, so nothing more is asked" >&2
			return
		fi
	fi
	printf '%s\n' "$list"
}

# Read the two answers together so the realm's list is parsed only
# once. When judging one session again, keep its hypha on every
# machine, by the hypha it has now. Keep the id itself too: a carry
# may have been heard of elsewhere before its hypha was.
sessions_together() {
	jq -ces --arg from "$from" --arg id "$1" '
		select(length == 2 and (.[1].Ok.Sessions | type == "array"))
		| .[0].Ok.SessionsOn as $there | .[1]
		| (.Ok.Sessions | map(select(.machine? == $from))) as $cut
		| .Ok.Sessions = ((.Ok.Sessions - $cut) + [$there[] | objects | . as $one
			| .told = {carry: ([$cut[] | select(.id == $one.id)
				| (try .presence.carry catch null)][0] // null)}])
		| if $id == "" then .
			else [$there[] | objects | select(.id == $id) | .quest] as $kin
				| .Ok.Sessions |= map(select(.id == $id or
					(.quest as $quest | any($kin[]; . == $quest))))
			end'
}

# Asks the machine left of its own sessions once through the node
# asked (`mycelium sessions --on`), and ends the run 78 where it
# doesn't answer, since its sessions can then be judged by nobody's
# word: a node is told another machine's sessions cut short, so none
# judges them by its own list. The ask's end says which, and none of
# its words is read for it. Answered, that machine's own word is the
# one judged by, asked anew at each read (`listed`). Ended 64, the
# `mycelium` on the run's path is itself from before the ask and
# takes no such word: a 64 of this one ask alone, whose words are
# set here, is read so, and the run says that in the place of the
# usage the ask ended on. Ended otherwise, that machine refused, is out of
# reach or runs a node from before the ask, and the run says the
# last line the ask said (`last_of`). Either way its sessions stay
# where they are.
asked_there() {
	local why ended=0
	why=$("${asks[@]}" sessions --on "$from" -o json 2>&1 >/dev/null </dev/null) || ended=$?
	case "$ended" in
	0) return ;;
	64)
		why="the \`mycelium\` on this run's path is from before it asks a machine of its"
		why+=" own sessions, so run this with one that does"
		;;
	*) why=$(last_of "$why") ;;
	esac
	say "nothing is judged, and $from is left as it is:" \
		"${why:-its own node said nothing of why it answers none of its sessions}"
	exit 78
}

# Why the machine left is one whose sessions this program can't carry
# and read back, or nothing, read from the node's list of machines,
# which is handed in. One whose system declares neither
# `arrives_fenced` nor the unit its sessions leave by (`leaves_by`)
# runs a build older than the carry asked here: a worker machine says
# the first, and a machine a person works at, whose own node carries a
# session off it at that unit's asking, the second.
unready() {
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
			else "" end'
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
# (`ask`) or passed over (`pass`), its id,
# address, quest, whether the person drives it, whether it is asked
# after the others, the others of its quest on the machine (`-` or an
# `ID=ADDRESS` each, a comma between), and why it is passed over;
# those asked first, of them those asked after the others last, and
# those not driven first. The node carries every session of a quest
# on a machine in one carry, so those are judged as one: none is
# asked unless each is named and fit, one barred or not named bars
# them all, and all are asked after the others where one of them is.
# One in a turn and one with a command out are asked as any other:
# a session's harness lets the turn it is on end before it carries,
# and refuses a carry that would lose a command of its own, so
# neither is looked for here.
# One the person spoke to is passed over for that never: it is asked
# after the others, as one they spoke to inside a day (1), one whose
# word of when can't be read (2) and, asked for every session, one
# they wrote in that says no time (3), since when they spoke to one
# is its presence's own word, which only a newer build says. One
# with something standing to the person is asked only where the
# landing machine says a carry onto it lays that again (`to_wants`).
# One that holds a to-do only the person can say is done is asked
# onto no machine: it stays where the to-do was raised, so that
# machine goes on telling the person of it.
# What a presence says under `leases`
# is what its harness leases, never a lease held, so it is no reason
# here: a lease a session holds is in no list, and its carry is
# refused by the session itself.
judged() {
	local day brought
	day=$(($(date -u +%s) - 86400))
	brought=$(brought_there)
	jq -r --arg from "$from" --argjson all "$all" --argjson only "$named" \
		--argjson brought "$brought" \
		--argjson day "$day" --argjson typed "$typed" \
		--arg to "$to" --argjson wants "$to_wants" '
		# What a session has standing to the person, as its harness lays
		# it in its presence: in a list (`wanting`), or as the one thing
		# it wants (`wants`), which its record says too: a question, an
		# approval or a block of theirs to answer, and something where
		# the one it wants is of another kind. `unread` where the list
		# is none or holds what is no object, or the one it wants is no
		# object, since it may be one of those.
		def kinds: {question: "a question", approval: "an approval", blocked: "a block"};
		def stands: ((try .presence.wanting catch null)
			| if . == null then null
				elif type != "array" or any(.[]; type != "object") then "unread"
				else [.[] | select(.forPerson == true) | .kind | kinds[tostring] // empty][0]
				end) as $listed
			| ((try .presence.wants catch null) // .wants) as $one
			| if $listed != null or $one == null then $listed
				elif ($one | type) != "object" then "unread"
				else kinds[$one.kind | tostring] // "something" end;
		# Whether a session holds a to-do only the person can say is done, as
		# its presence lists them (`toDos`, each with how it will be
		# known done): `unread` where that is no list or holds what is
		# no object, since one of those may be theirs to say.
		def holds: (try .presence.toDos catch null)
			| if . == null then false
				elif type != "array" or any(.[]; type != "object") then "unread"
				else any(.[]; .done == "person") end;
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
			if .quest == null then "it has no hypha, and a carry names a hypha"
			elif (there | not) then "it ended and waits for no start, so a carry would find none of it"
			elif any($kin[]; apart)
			then "its hypha has a session on a second machine"
			elif .presence == null
			then "its presence isn'"'"'t in the list, so what it is at can'"'"'t be read"
			elif .window != null then "a terminal is joined to it"
			elif holds == "unread"
			then "the to-dos it holds for the person can'"'"'t be read"
			elif holds then "it holds a to-do only the person can say is done"
			elif $wants == 0 and stands == "unread"
			then "what it has standing to the person can'"'"'t be read"
			elif $wants == 0 and stands != null
			then "it has \(stands) standing to the person, "
				+ "which \($to) doesn'"'"'t say it lays again"
			else "" end;
		.Ok.Sessions as $every
		| $every[] | select(.machine == $from) | . as $one
		| ([$every[] | select(.quest != null and .quest == $one.quest and there)]) as $kin
		| ([$kin[] | select(.machine == $from and .id != $one.id)] | sort_by(.id)) as $with
		| alone($kin) as $own
		| ([$with[] | {address: (.address | tostring), named: named, why: alone($kin)}]) as $theirs
		| ([$theirs[] | select(.named | not)][0]) as $unnamed
		| ([$theirs[] | select(.named and .why != "")][0]) as $barred
		| (if (named | not) then ["pass", "not named"]
			elif $own != "" then ["pass", $own]
			elif $unnamed != null
			then ["pass", "its hypha goes whole, and \($unnamed.address) of it on this "
				+ "machine isn'"'"'t named: name it too"]
			elif $barred != null
			then ["pass", "its hypha goes whole, and \($barred.address) of it is passed "
				+ "over: \($barred.why)"]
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
# where it no longer stands on the machine, else that it is passed
# over (`pass`, as `judged` says), a tab and its why; nothing
# where the list can't be read. After «ask», a tab and the others of
# its quest on the machine as `judged` says them, and on a line of its
# own what the session says of its carry in that same list.
judged_now() {
	local anew again
	anew=$(listed sessions "$1" 2>/dev/null)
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
