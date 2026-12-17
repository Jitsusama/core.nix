# shellcheck shell=bash
# The mycelium a case of empties-a-machine.sh puts first on its path,
# under a first line naming the shell that runs the cases: a stand-in
# that writes each call's words to a file the cases read and answers
# what the case set in the folder WORK names: the lists from files, a
# share and a carry by marks a case lays, a carry that lands moving
# its quest's sessions in the list and writing their arrival files,
# each saying of the quest's scratch what `scratch.QUEST` holds. A
# carry marked `carry-slow.QUEST` is taken and lands no session: it
# writes only the file an arrival writes as it starts, saying it is
# under way, as an arrival said `arriving` does of a session it moves.
# One marked `carry-refuses.QUEST` is taken and lands none either: its
# session says in the list that it refused it, since a time of its own
# at each asking, as a session in a turn does.
# A share refused says why on stderr, after a line it printed; one
# marked `share-ended.QUEST` is refused as one of a quest that ended
# is, its answer a line of JSON whose `reason` says so, and one
# marked `share-stopped.QUEST` as one a person stopped sharing, in
# words that hold «ended» too; and one marked `share-noted.QUEST`
# says on stderr, after its answer, what of the scratch stays home.
# One marked `share-rises.QUEST` is behind: asked with a second's
# wait it says the landing machine holds none of the quest's three
# files, and at each asking after that as many as the mark's first
# line counts, which that asking takes off the mark, until no line is
# left and the quest is held. One marked `share-slow.QUEST` is behind
# at a second's wait too, and asked with a longer one answers only
# once a carry of the quest the mark names was asked, held then, or
# behind still after a minute of the true clock. One marked
# `share-dies.QUEST` is behind at a second's wait, and asked with a
# longer one answers nothing: it ends the process that asked it, as
# one killed from outside is ended, and ends so itself. Where
# `share-kept` lies, each share writes on it where what it prints
# goes: a file by its path, or a pipe. A
# case may say what the list of sessions holds once it was first read
# (`after-first-list`) or once a quest was carried
# (`after-carry.QUEST`), each a jq filter over the list. Either list
# fails at every read (`no-sessions`, `no-machines`), at its next
# (`-once` after either) or at the read a mark counts (`-at`), and is
# answered with no list in it as `bare-` marks say, every read or the
# one counted. A read failed by a mark for every read or the next is
# not counted. A carry is refused as many times as `carry-unheard.QUEST`
# counts, in the words of a machine left that hasn't heard its quest
# was given, and is made at the asking after those; the refusal names
# the machine and the quest asked, or those `carry-unheard-of` and
# `carry-unheard-in` hold. A carry marked `carry-lands.QUEST` is taken
# as one under way and lands as many sleeps later as the mark counts
# (`landings`, which the kit's sleep lands). While as many carries are
# still to land as `turns-a-pair` counts, one more is refused in the
# node's words for a pair of machines that holds its most turns, or,
# counted 1, in an older node's, which kept one turn a pair. A carry
# marked `carry-lost.QUEST`, taken and never landed, counts among
# those where turns are counted. A case may say what the list of
# machines holds once a carry was first taken (`machines-after-carry`,
# a jq filter over that list). A carry marked `carry-part.QUEST` is
# made in part, once: the sessions of the quest the mark names, an
# address a line, are told and land, the rest are told nothing, and
# the carry is refused in the node's words for one made in part. One
# marked `carry-handed.QUEST` says after its answer, in the node's
# line of whom it handed, the addresses the mark names, a line each.
# A carry of a quest marked `carry-stands.QUEST` answers, in the
# node's line of whom it handed, until when its order stands: as many
# seconds from now as the carry said with `--stands`. One marked
# `carry-goes.QUEST` beside `carry-refuses.QUEST` refuses and then
# lands all the same, as many sleeps later as the mark counts, as a
# session does that kept its order and went once nothing held it. A
# case may say what the list of sessions holds once a quest's carry
# was refused so (`after-refusal.QUEST`, a jq filter over the list). A
# carry said `--withdrawn` carries nothing: it answers the sessions of
# the quest on kestrel as those told that their order is taken back,
# or, marked `withdrawn-refused.QUEST`, is refused in the mark's words.
# Marked `no-stands`, it is a mycelium from before a carry's order
# stood: a carry said `--stands` or `--withdrawn` is no carry it
# knows, and ends 64 on the command line's own words for that.
# An act ends 0 and says nothing, or, marked `act-ends.NAME`, ends as
# the mark's first line counts, saying its second.
# Asked of a machine's own sessions (`sessions --on MACHINE`), it
# answers as that machine's own node does through the node asked:
# each session the list holds on that machine,
# cut as a node cuts its own: who it is and how it stands, a
# window as `true`, and of its presence the kinds and instants a
# judge reads, `unread` where it says one in no shape a reader takes,
# a carry without its why and none that is not whole. It ends 64,
# saying what `takes-no-on` holds, where a case marks the stand-in
# itself as from before the ask, as a mycelium that takes no such
# word ends on its usage; 69, saying what `older-there` holds, where
# a case marks that machine's node as from before the ask; and 1,
# saying what the mark holds,
# at every such read (`no-sessions-on`) or at the one a mark counts
# (`no-sessions-on-at`, saying what `no-sessions-on-then` holds).
# These reads are counted apart from the node's own list's. A case
# may say how the node asked is told the sessions (`told-as`, a jq
# filter over the list, laid over each answer of the node's own list
# and never kept), as a worker's node is told another machine's cut
# short, while the machine's own answer stays whole.
set -euo pipefail
: "${WORK:?the folder a case keeps its marks in}"
echo "$*" >>"$WORK/calls"
if [[ "${1:-}" == --realm ]]; then
	shift 2
fi
verb=$1
shift
if [[ "$verb" == sessions && "${1:-}" == --on ]]; then
	if [[ -e "$WORK/takes-no-on" ]]; then
		cat "$WORK/takes-no-on" >&2
		exit 64
	fi
	if [[ -e "$WORK/older-there" ]]; then
		cat "$WORK/older-there" >&2
		exit 69
	fi
	if [[ -e "$WORK/no-sessions-on" ]]; then
		cat "$WORK/no-sessions-on" >&2
		exit 1
	fi
	echo read >>"$WORK/reads-sessions-on"
	if [[ -e "$WORK/no-sessions-on-at" ]]; then
		read_now=$(wc -l <"$WORK/reads-sessions-on")
		fails_at=$(cat "$WORK/no-sessions-on-at")
		if ((read_now == fails_at)); then
			cat "$WORK/no-sessions-on-then" >&2
			exit 1
		fi
	fi
	jq -c --arg on "$2" '
		def instant: type == "string"
			and (try (sub("\\.[0-9]+Z$"; "Z") | fromdateiso8601) catch null) != null;
		def said($keys): with_entries(select(.value != null
			and (.key as $key | $keys | index($key) != null)));
		def listed($keys): if type == "array" and all(type == "object")
			then map(said($keys)) else "unread" end;
		def wants: if .wants == null or .wants == false then {}
			elif (.wants | type) == "object" then {wants: (.wants | said(["kind", "since"]))}
			else {wants: "unread"} end;
		def whole: type == "object" and (.to | type) == "string"
			and (.state | IN("waiting", "carrying", "refused"))
			and (.at | instant) and (.since | instant);
		{Ok: {SessionsOn: [.Ok.Sessions[] | select(.machine == $on)
			| said(["id", "address", "machine", "quest", "state"])
				+ (if .window != null then {window: true} else {} end) + wants
				+ (if (.presence | type) != "object" then {} else {presence: (.presence
					| said(["addresses", "state", "busy", "driven", "ended"])
						+ (if .spoken_at == null then {} elif (.spoken_at | instant)
							then {spoken_at} else {spoken_at: "unread"} end)
						+ (if .wanting == null then {}
							else {wanting: (.wanting | listed(["kind", "forPerson"]))} end)
						+ wants
						+ (if .toDos == null then {}
							else {toDos: (.toDos | listed(["quest", "id", "done"]))} end)
						+ (if (.carry | whole) then {carry: (.carry | {to, at, state, since})}
							else {} end))} end)]}}' "$WORK/sessions"
	exit 0
fi
case "$verb" in
sessions | machines)
	if [[ -e "$WORK/no-$verb" ]]; then
		exit 1
	fi
	if [[ -e "$WORK/no-$verb-once" ]]; then
		rm "$WORK/no-$verb-once"
		exit 1
	fi
	if [[ -e "$WORK/bare-$verb" ]]; then
		echo '{"Ok":{}}'
		exit 0
	fi
	echo read >>"$WORK/reads-$verb"
	read_now=$(wc -l <"$WORK/reads-$verb")
	if [[ -e "$WORK/bare-$verb-at" ]]; then
		bare_at=$(cat "$WORK/bare-$verb-at")
		if ((read_now == bare_at)); then
			echo '{"Ok":{}}'
			exit 0
		fi
	fi
	if [[ -e "$WORK/no-$verb-at" ]]; then
		fails_at=$(cat "$WORK/no-$verb-at")
		if ((read_now == fails_at)); then
			exit 1
		fi
	fi
	if [[ "$verb" == sessions && -e "$WORK/told-as" ]]; then
		jq -c -f "$WORK/told-as" "$WORK/sessions"
	else
		cat "$WORK/$verb"
	fi
	if [[ "$verb" == sessions && -e "$WORK/after-first-list" ]]; then
		jq -c -f "$WORK/after-first-list" "$WORK/sessions" >"$WORK/sessions.next"
		mv "$WORK/sessions.next" "$WORK/sessions"
		rm "$WORK/after-first-list"
	fi
	;;
share)
	# Reads what it is given to read, as a program that asked a
	# question would: the sessions still to come must not be there.
	cat >>"$WORK/read"
	if [[ -e "$WORK/share-kept" ]]; then
		readlink "/proc/$$/fd/1" >>"$WORK/share-kept"
	fi
	if [[ -e "$WORK/share-refused.$1" ]]; then
		echo "waiting for it to hold the quest"
		echo "this machine made no machine of that name" >&2
		exit 1
	fi
	for reason in ended stopped; do
		if [[ -e "$WORK/share-$reason.$1" ]]; then
			why="$1 $reason, and wren shares it no longer: the quest ended"
			echo "waiting for it to hold the quest"
			jq -nc --arg quest "$1" --arg to "$3" --arg reason "$reason" --arg why "$why" \
				'{$quest, machine: $to, held: false, files: 0, holding: 0, $reason, $why}'
			echo "mycelium: $why" >&2
			exit 1
		fi
	done
	if [[ -e "$WORK/share-unheld.$1" ]]; then
		echo '{"held":false}'
		exit 0
	fi
	within=120
	for ((word = 1; word < $#; word++)); do
		if [[ "${!word}" == --within ]]; then
			count=$((word + 1))
			within=${!count}
		fi
	done
	holds=""
	if [[ -e "$WORK/share-rises.$1" ]]; then
		holds=0
		if ((within > 1)); then
			holds=$(head -n 1 "$WORK/share-rises.$1")
			sed -i 1d "$WORK/share-rises.$1"
		fi
	elif [[ -e "$WORK/share-slow.$1" ]]; then
		holds=0
		if ((within > 1)); then
			# Waited for by the true clock, a twentieth of a second a
			# look, on a pipe nothing writes to: the sleep on the path
			# is the kit's, which counts the program's own.
			awaited=$(cat "$WORK/share-slow.$1")
			mkfifo "$WORK/idle.$$"
			exec 8<>"$WORK/idle.$$"
			for ((look = 0; look < 1200; look++)); do
				if grep -qE "(^| )carry $awaited " "$WORK/calls"; then
					holds=""
					break
				fi
				read -r -t 0.05 -u 8 || true
			done
			exec 8>&-
			rm -f "$WORK/idle.$$"
		fi
	elif [[ -e "$WORK/share-dies.$1" ]]; then
		holds=0
		if ((within > 1)); then
			kill -KILL "$PPID"
			exit 137
		fi
	fi
	if [[ -n "$holds" ]]; then
		lacks="record/a.md"
		((holds >= 2)) || lacks+=" and $((2 - holds)) more"
		why="$3 holds $holds of $1's 3 files at kestrel's versions after $within s;"
		why+=" it lacks $lacks"
		echo "waiting for it to hold the quest"
		jq -nc --arg quest "$1" --arg to "$3" --argjson holding "$holds" --arg why "$why" \
			'{$quest, machine: $to, held: false, files: 3, $holding, reason: "behind", $why}'
		echo "$why" >&2
		exit 1
	fi
	echo "waiting for it to hold the quest"
	echo '{"held":true}'
	if [[ -e "$WORK/share-noted.$1" ]]; then
		echo "mycelium: $3, a worker, is given a seat on $1, so it is sent nothing" \
			"of its scratch unasked" >&2
	fi
	if [[ -e "$WORK/after-share.$1" ]]; then
		jq -c -f "$WORK/after-share.$1" "$WORK/sessions" >"$WORK/sessions.next"
		mv "$WORK/sessions.next" "$WORK/sessions"
	fi
	;;
carry)
	quest=$1 to=$3
	cat >>"$WORK/read"
	if [[ -e "$WORK/no-stands" ]]; then
		for word in --stands --withdrawn; do
			if [[ " $* " == *" $word "* ]]; then
				echo "✕ unexpected argument '$word' found" >&2
				echo "  try  mycelium carry --help" >&2
				exit 64
			fi
		done
	fi
	stands=0
	for ((word = 1; word < $#; word++)); do
		if [[ "${!word}" == --stands ]]; then
			count=$((word + 1))
			stands=${!count}
		fi
	done
	if [[ " $* " == *" --withdrawn "* ]]; then
		if [[ -s "$WORK/withdrawn-refused.$quest" ]]; then
			cat "$WORK/withdrawn-refused.$quest" >&2
			exit 1
		fi
		echo '{"step":"find","state":"doing","said":"asking this machine to take it back"}'
		jq -c --arg quest "$quest" --arg to "$to" '{step: "withdrawn", state: "done",
			machine: $to, sessions: [.Ok.Sessions[]
				| select(.quest == $quest and .machine == "kestrel") | .address]}' \
			"$WORK/sessions"
		exit 0
	fi
	unheard=0
	if [[ -s "$WORK/carry-unheard.$quest" ]]; then
		unheard=$(cat "$WORK/carry-unheard.$quest")
	fi
	if ((unheard > 0)); then
		echo $((unheard - 1)) >"$WORK/carry-unheard.$quest"
		given=$to
		if [[ -e "$WORK/carry-unheard-of" ]]; then
			given=$(cat "$WORK/carry-unheard-of")
		fi
		in=$quest
		if [[ -e "$WORK/carry-unheard-in" ]]; then
			in=$(cat "$WORK/carry-unheard-in")
		fi
		echo "skiff isn't carried: the machine that made kestrel never said \"$given\"" \
			"was given $in, so the quest is to be given to \"$given\" first" >&2
		exit 1
	fi
	if [[ -s "$WORK/carry-refused.$quest" ]]; then
		cat "$WORK/carry-refused.$quest" >&2
		exit 1
	fi
	if [[ -s "$WORK/turns-a-pair" && -s "$WORK/landings" ]]; then
		most=$(cat "$WORK/turns-a-pair")
		held=$(wc -l <"$WORK/landings")
		if ((held >= most)); then
			turn="$(head -n 1 "$WORK/landings" | cut -d ' ' -f 1) holds the turn of kestrel"
			turn+=" and osprey since 2026-01-02T03:04:05Z"
			if ((most == 1)); then
				echo "$turn, an hour at most: ask again once its carry ends or the hour has" \
					"gone" >&2
			else
				echo "$turn, the oldest of $most, a pair's most: ask again once one carry" \
					"ends or its hour has gone" >&2
			fi
			exit 1
		fi
	fi
	if [[ -e "$WORK/carry-refused.$quest" ]]; then
		echo "its session holds a lease, so it stays" >&2
		exit 1
	fi
	if [[ -s "$WORK/carry-part.$quest" ]]; then
		told=$(jq -Rsc 'split("\n") | map(select(. != ""))' "$WORK/carry-part.$quest")
		rm "$WORK/carry-part.$quest"
		into="$WORK/arrivals/$quest/outbox.from-$to"
		mkdir -p "$into"
		at=$(date -u +%Y-%m-%dT%H:%M:%S.000Z)
		for id in $(jq -r --arg quest "$quest" --argjson told "$told" '.Ok.Sessions[]
			| select(.quest == $quest and (.address as $at | $told | index($at) != null))
			| .id' "$WORK/sessions"); do
			echo "{\"at\":\"$at\",\"whole\":true}" >"$into/$id.arrival.json"
		done
		rest=$(jq -r --arg quest "$quest" --argjson told "$told" '[.Ok.Sessions[]
			| select(.quest == $quest and .machine == "kestrel"
				and (.address as $at | $told | index($at) == null))
			| .address] | join(", ")' "$WORK/sessions")
		jq -c --arg quest "$quest" --arg to "$to" --argjson told "$told" '
			.Ok.Sessions |= map(if .quest == $quest
					and (.address as $at | $told | index($at) != null)
				then .machine = $to else . end)' "$WORK/sessions" >"$WORK/sessions.next"
		mv "$WORK/sessions.next" "$WORK/sessions"
		went=$(jq -r 'join(", ")' <<<"$told")
		echo "$rest couldn't be told to hand over: it is in a turn; told by then, and carried" \
			"on to $to: $went; told nothing, and still on kestrel:" \
			"$rest; ask the carry again once those told have left, and it takes the rest" >&2
		exit 1
	fi
	echo "{\"Ok\":{\"Carrying\":{\"quest\":\"$quest\",\"to\":\"$to\"}}}"
	if [[ -e "$WORK/carry-stands.$quest" ]]; then
		until=$(date -u -d "$stands seconds" +%Y-%m-%dT%H:%M:%S.000Z)
		jq -nc --arg to "$to" --arg until "$until" '{step: "handed", state: "done",
			machine: $to, sessions: [], handed: [], standsUntil: $until}'
	fi
	if [[ -s "$WORK/carry-handed.$quest" ]]; then
		jq -Rsc --arg to "$to" '{step: "handed", state: "done", machine: $to, sessions: [],
			handed: (split("\n") | map(select(. != "")))}' "$WORK/carry-handed.$quest"
	fi
	if [[ -e "$WORK/machines-after-carry" ]]; then
		jq -c -f "$WORK/machines-after-carry" "$WORK/machines" >"$WORK/machines.next"
		mv "$WORK/machines.next" "$WORK/machines"
		rm "$WORK/machines-after-carry"
	fi
	if [[ -e "$WORK/carry-refuses.$quest" ]]; then
		echo asked >>"$WORK/carry-refuses.$quest"
		nth=$(wc -l <"$WORK/carry-refuses.$quest")
		jq -c --arg quest "$quest" --arg to "$to" --argjson nth "$nth" '
			.Ok.Sessions |= map(if .quest == $quest
				then .presence.carry = {to: $to, at: "2026-01-02T03:04:05.000Z",
					state: "refused", since: "2026-01-02T03:\($nth + 10):06.000Z",
					why: "it is in a turn"}
				else . end)' "$WORK/sessions" >"$WORK/sessions.next"
		mv "$WORK/sessions.next" "$WORK/sessions"
		if [[ -e "$WORK/after-refusal.$quest" ]]; then
			jq -c -f "$WORK/after-refusal.$quest" "$WORK/sessions" >"$WORK/sessions.next"
			mv "$WORK/sessions.next" "$WORK/sessions"
		fi
		if [[ -s "$WORK/carry-goes.$quest" ]]; then
			mkdir -p "$WORK/arrivals/$quest/outbox.from-$to"
			goes=$(($(wc -l <"$WORK/sleeps") + $(cat "$WORK/carry-goes.$quest")))
			echo "$quest $to $goes" >>"$WORK/landings"
			rm "$WORK/carry-goes.$quest"
		fi
		exit 0
	fi
	if [[ -e "$WORK/carry-lost.$quest" ]]; then
		if [[ -s "$WORK/turns-a-pair" ]]; then
			echo "$quest $to 999999999" >>"$WORK/landings"
		fi
		exit 0
	fi
	if [[ -e "$WORK/flaky" ]]; then
		touch "$WORK/no-sessions-once"
	fi
	arrival=whole
	if [[ -e "$WORK/arrival.$quest" ]]; then
		arrival=$(cat "$WORK/arrival.$quest")
	fi
	if [[ -e "$WORK/carry-slow.$quest" || -s "$WORK/carry-lands.$quest" ]]; then
		arrival=arriving
	fi
	at=$(date -u +%Y-%m-%dT%H:%M:%S.000Z)
	if [[ "$arrival" == stale ]]; then
		at=$(date -u -d '1 hour ago' +%Y-%m-%dT%H:%M:%S.000Z)
	fi
	into="$WORK/arrivals/$quest/outbox.from-$to"
	mkdir -p "$into"
	ids=$(jq -r --arg quest "$quest" \
		'.Ok.Sessions[] | select(.quest == $quest) | .id' "$WORK/sessions")
	for id in $ids; do
		case "$arrival" in
		whole | stale)
			record="{\"at\":\"$at\",\"whole\":true}"
			if [[ -e "$WORK/scratch.$quest" ]]; then
				record=$(jq -c --slurpfile said "$WORK/scratch.$quest" \
					'.scratch = $said[0]' <<<"$record")
			fi
			echo "$record" >"$into/$id.arrival.json"
			;;
		unwhole)
			echo "{\"at\":\"$at\",\"whole\":false}" >"$into/$id.arrival.json"
			;;
		scrawl)
			echo "not a record" >"$into/$id.arrival.json"
			;;
		arriving)
			echo "{\"session\":\"$id\",\"at\":\"$at\",\"arriving\":true}" \
				>"$into/$id.arrival.json"
			;;
		*) ;;
		esac
	done
	if [[ -s "$WORK/carry-lands.$quest" ]]; then
		lands=$(($(wc -l <"$WORK/sleeps") + $(cat "$WORK/carry-lands.$quest")))
		echo "$quest $to $lands" >>"$WORK/landings"
		exit 0
	fi
	if [[ -e "$WORK/carry-slow.$quest" ]]; then
		exit 0
	fi
	jq -c --arg quest "$quest" --arg to "$to" \
		'.Ok.Sessions |= map(if .quest == $quest then .machine = $to else . end)' \
		"$WORK/sessions" >"$WORK/sessions.next"
	mv "$WORK/sessions.next" "$WORK/sessions"
	if [[ -e "$WORK/after-carry.$quest" ]]; then
		jq -c -f "$WORK/after-carry.$quest" "$WORK/sessions" >"$WORK/sessions.next"
		mv "$WORK/sessions.next" "$WORK/sessions"
	fi
	;;
act)
	if [[ -e "$WORK/act-ends.$1" ]]; then
		sed -n 2p "$WORK/act-ends.$1"
		ends=$(sed -n 1p "$WORK/act-ends.$1")
		exit "$ends"
	fi
	;;
*)
	echo "the stand-in knows no $verb" >&2
	exit 64
	;;
esac
