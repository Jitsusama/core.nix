# shellcheck shell=bash # a-machine.sh, which reads it, runs under bash.
# How the program that empties a machine gives a quest to the landing
# machine before it asks its carry. The giving is asked with a
# second's wait: a quest the landing machine holds by then has its
# carry asked at once, and one it doesn't hold yet is waited for
# beside the others, so that no quest's gift waits behind another's
# and each carry is asked as its own gift is held. A part of
# a-machine.sh, read once that knows what it was asked.

# A failure inside it ends as one in a-machine.sh does, said here
# too for this file read alone.
set -euo pipefail
shopt -s inherit_errexit

# What the run was asked, set before this is read.
: "${from:?a-machine.sh reads this once it knows the machine left}"
: "${to:?a-machine.sh reads this once it knows the landing machine}"
: "${state:?a-machine.sh reads this once it knows where it keeps what it asked}"
: "${asks[0]:?a-machine.sh reads this once it knows whom it asks}"
: "${at_once:?a-machine.sh reads this once it knows how many it asks at once}"
: "${tab?}"
# What a run counts as it goes (ends.sh), the carries out, the orders
# that stand and what the carry last asked answered (carries.sh), and
# those asked together (a-quest.sh), each set before this is read or
# as a run first asks.
: "${stopped?}" "${unlisted?}" "${halt-}" "${out[*]-}" "${standing[*]-}" "${ungiven[*]-}"
: "${carried-}" "${answer-}" "${unheard-}" "${fits?}" "${those?}" "${group[*]-}"
: "${group_at[*]-}" "${#full_of[@]}"

# The gifts waited for, by their quest, in the order they were begun.
# Of each: what `gathers` takes of its sessions (the first one's id
# and address and the others of its quest, a tab between), the
# process that waits, how many of its files the landing machine last
# said it holds and how many waits it has had. `waiting` counts their
# sessions, which have a place among the carries out: no more
# sessions are given or out at once than may be out (`at_once`).
gifts=() waiting=0
declare -A gift_of=() gift_pid=() gift_held=() gift_waits=()
# Where their answers are kept; nothing until the first is waited
# for. And the gift `ended_gift` last found ended.
gifts_at="" gift_next=""
# How many waits of two minutes a gift is given at the most, each
# only where the landing machine holds more of it than at the last
# (RETRIES.md).
gift_most=15
# How the giving last asked ended (`gave`), what it printed (`given`)
# and what it said beside (`noted`); whether it is waited for
# (`gift_waits_on`); and, of a gift just ended, what `gathers` takes.
gave=0 given="" noted="" gift_waits_on=0 gift_with=""

# The words the node of the machine left refuses a carry by where
# that machine sent the landing machine as many hyphae on its own
# word as a machine takes on one machine's: what it says of the
# count, and the way on it ends with. Another landing machine may
# take such a session, which no other refusal says.
sent_most=" hyphae on its own word, its most to one machine, "
asks_another=": ask for another machine"

# Notes each of those asked together, of a quest, as one the landing
# machine took no more of, where the refusal of their carry says so
# in those words: what the run keeps of each as it closes (ends.sh).
took_no_more() {
	local n id
	[[ "$2" == *"$sent_most"*"$asks_another"* ]] || return 0
	for n in "${!group[@]}"; do
		id=${group[n]}
		full_of["$id"]="${group_at[n]}$tab$1$tab$2"
	done
}

# How many of a quest's files the landing machine holds, by the
# answer a giving printed: nought where it says none.
holding_of() {
	local said
	said=$(jq -Rr 'fromjson? | objects | .holding | numbers' <<<"$1" | tail -n 1)
	printf '%s\n' "${said:-0}"
}

# The file a waited gift's answer is kept in, less its ending.
gift_file() {
	printf '%s/%s\n' "$gifts_at" "${1//[^A-Za-z0-9._-]/_}"
}

# Asks the giving of a quest with a second's wait, and keeps how it
# ended, what it printed and what it said beside. The giving's answer
# is what it prints, read apart from what it says beside it: after
# its answer it says what of the quest's scratch stays here, and that
# is no word of whether the quest is held.
gives() {
	local beside
	mkdir -p "$state"
	beside=$(mktemp "$state/given.XXXXXX")
	gave=0
	given=$("${asks[@]}" share "$1" --to "$to" --for-a-session --wait --within 1 \
		2>"$beside" </dev/null) || gave=$?
	noted=$(<"$beside")
	rm -f "$beside"
}

# Waits for the landing machine to hold a quest, two minutes, beside
# whatever else the run does: a process of its own, whose answer is
# kept in files, how it ended last, and whose end is its wait's.
# Told to end, it ends the giving it asked too.
waits_gift() {
	local kept under=$state
	# Kept under the login's runtime folder where it has one: the run
	# believes these files for whether a quest is held, a fenced
	# command writes under the state folder, and the harness's fence
	# lays that one empty for it where pi was started with it named.
	if [[ -n "${XDG_RUNTIME_DIR-}" && -d "$XDG_RUNTIME_DIR" && -w "$XDG_RUNTIME_DIR" ]]; then
		under=$XDG_RUNTIME_DIR
	fi
	if [[ -z "$gifts_at" ]]; then
		gifts_at=$(mktemp -d "$under/mycelium-empties-gifts.XXXXXX")
	fi
	kept=$(gift_file "$1")
	(
		ended=0 asked=""
		trap '[[ -z "$asked" ]] || kill "$asked" 2>/dev/null; exit 143' TERM
		"${asks[@]}" share "$1" --to "$to" --for-a-session --wait --within 120 \
			>"$kept.out" 2>"$kept.err" </dev/null &
		asked=$!
		wait "$asked" || ended=$?
		printf '%s\n' "$ended" >"$kept.rc"
	) 3<&- &
	gift_pid[$1]=$!
}

# A gift is waited for: of a quest, with what `gathers` takes of its
# sessions, how many of its files the landing machine holds and
# which wait this is. Its sessions are those gathered now.
begins_gift() {
	gifts+=("$1")
	gift_of[$1]=$2 gift_held[$1]=$3 gift_waits[$1]=$4
	waiting=$((waiting + ${#group[@]}))
	waits_gift "$1"
}

# A gift is waited for no longer; its sessions are those gathered.
forgets_gift() {
	local one kept=()
	for one in "${gifts[@]}"; do
		[[ "$one" == "$1" ]] || kept+=("$one")
	done
	gifts=("${kept[@]+"${kept[@]}"}")
	waiting=$((waiting - ${#group[@]}))
	unset "gift_of[$1]" "gift_pid[$1]" "gift_held[$1]" "gift_waits[$1]"
}

# Gives a quest, of the session of an id and an address and the
# others of its quest, already gathered. Where the landing machine
# doesn't hold it after a second and may yet (it is behind, hasn't
# said, or no link or node answered so soon), the gift is waited for
# beside the others (`gift_waits_on`) and said so; any other answer is
# the giving's whole word, which `asks_given` reads.
gives_quest() {
	local why held said
	gift_waits_on=0
	gives "$1"
	if ((gave == 0)); then
		return 0
	fi
	why=$(ungiven_for "$given")
	case "$why" in
	behind | not-shared | no-link | no-node) ;;
	*) return 0 ;;
	esac
	held=$(holding_of "$given")
	said=$(last_of "${noted:-$given}")
	say "waits for $to to hold $1, and asks others meanwhile: $said"
	begins_gift "$1" "$2$tab$3$tab$4" "$held" 1
	gift_waits_on=1
}

# The first gift, in the order they were begun, whose process ended,
# however it did (`gift_next`): nothing where each still waits.
ended_gift() {
	local quest
	gift_next=""
	for quest in "${gifts[@]+"${gifts[@]}"}"; do
		if ! kill -0 "${gift_pid[$quest]}" 2>/dev/null; then
			gift_next=$quest
			return 0
		fi
	done
}

# Takes up the gift of a quest whose wait ended: its sessions are
# gathered again and its answer read as a giving's (`gave`, `given`,
# `noted`), or, where its process was ended before it kept how the
# giving ended, as one that failed and left no answer. Where the
# landing machine still lacks some of it and holds more than at the
# wait before, it is waited for once more, said so (`gift_waits_on`),
# fifteen waits at the most.
gift_ends() {
	local quest=$1 kept id address held before waits why
	kept=$(gift_file "$quest")
	gave=""
	if [[ -e "$kept.rc" ]]; then
		gave=$(<"$kept.rc") given=$(<"$kept.out") noted=$(<"$kept.err")
	fi
	if [[ ! "$gave" =~ ^[0-9]+$ ]]; then
		gave=1 given="" noted="the gift's wait ended and left no answer"
	fi
	rm -f "$kept.rc" "$kept.out" "$kept.err"
	IFS=$tab read -r id address gift_with <<<"${gift_of[$quest]}"
	gathers "$id" "$address" "$gift_with"
	before=${gift_held[$quest]} waits=${gift_waits[$quest]}
	forgets_gift "$quest"
	gift_waits_on=0
	held=$(holding_of "$given")
	why=$(ungiven_for "$given")
	if ((gave != 0 && held > before && waits < gift_most)) && [[ "$why" == behind ]]; then
		say "waits once more for $to to hold $quest: it holds $held of its files, and held" \
			"$before at the wait before"
		begins_gift "$quest" "$id$tab$address$tab$gift_with" "$held" $((waits + 1))
		gift_waits_on=1
	fi
}

# Asks the carry of a quest that was given, its sessions gathered and
# the giving's answer kept, for the others of its quest `judged` said:
# what the giving answered is read, the sessions are judged once more
# and the carry is asked and gone out, as a-machine.sh says of each.
# Whatever ends the run's asking is kept as the run keeps it
# (`stopped`, `unlisted`), which a-machine.sh reads after.
asks_given() {
	local quest=$1 with=$2 said held refused unasked
	# A turn the node kept since this quest was given bars it as it
	# bars one not yet given.
	if ((turn_kept == 1)); then
		due=$((due + ${#group[@]}))
		leaves_each "$quest" "not asked, the node keeps the turn of $from and $to"
		return 0
	fi
	# What it says beside is said on, and a refusal ends on it.
	said=$(ungiven_for "$given")
	if ((gave != 0)) && [[ "$said" == ended ]]; then
		gives_none "$quest"
	elif ((gave != 0)); then
		said=$(last_of "${noted:-$given}")
		each pass "$quest" "its hypha wasn't given to $to: $said"
		return 0
	elif [[ -n "$noted" ]]; then
		jq -Rr 'gsub("\\p{Cc}"; " ")' <<<"$noted" >&2
	fi
	said=$(last_of "$given")
	held=$(jq -r '.held // false' 2>/dev/null <<<"$said") || held=false
	if [[ "$held" != true && -z "${ungiven[$quest]-}" ]]; then
		each pass "$quest" "$to doesn't say it holds its hypha: $said"
		return 0
	fi
	# And once more, since the giving may have taken minutes: the
	# carry is asked of a session read fit a moment before. What it
	# says of its carry in that list is an earlier carry's word.
	fits_again "$quest" "$with" "read again once its hypha was given"
	if [[ "$fits" != yes ]]; then
		return 0
	fi
	began=$(date -u +%s)
	asked_at "$began"
	say "asks the carry of $those to $to"
	asks_carry "$quest" "$those"
	# A turn the node keeps for another quest while carries of this
	# run are out is one of theirs: once one came in the carry is
	# asked again, and no second row is kept for it. The node names
	# the quest whose carry holds the turn first, and the command
	# opens the line with its own name before it.
	while ((carried != 0 && ${#out[@]} > 0 && stopped == 0)); do
		said=$(last_of "$answer")
		if [[ "$said" != *" holds the turn of "* || " $said" == *" $quest holds the turn of "* ]]; then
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
	# hadn't heard of. Any other is the node's word for the whole run,
	# and one that says the landing machine takes no more of what the
	# machine left sends on its own word is kept for another landing
	# machine (`took_no_more`).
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
			if [[ " $said" != *" $quest holds the turn of "* ]]; then
				turn_kept=1
				say "stops asking: the node keeps the turn of $from and $to for another carry," \
					"so no other is asked between them"
			fi
		elif [[ "$answer" == *"$unheard"* ]]; then
			each later "$quest" "its carry was refused, and nothing moved: $said"
		else
			each pass "$quest" "its carry was refused, and nothing moved: $refused"
			took_no_more "$quest" "$refused"
		fi
		denied "$quest"
		return 0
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
}

# One step of a wait while gifts are waited for or carries are out:
# the carries out and the orders that stand are looked at, where any
# is (carries.sh), and a gift whose wait ended by then is taken up
# and its carry asked; with none to look at, the next gift to end is
# waited for, as the end of its process, so one ended from outside
# is waited for no longer than one that answered. Where the shell
# says no process is left to wait for, the first gift is taken as
# ended.
takes_up() {
	local quest waited
	if ((${#out[@]} + ${#standing[@]} > 0 || ${#gifts[@]} == 0)); then
		looks
		ended_gift
		if [[ -z "$gift_next" ]]; then
			return 0
		fi
	fi
	ended_gift
	while [[ -z "$gift_next" ]]; do
		waited=0
		wait -n 2>/dev/null || waited=$?
		ended_gift
		if ((waited == 127)) && [[ -z "$gift_next" ]]; then
			gift_next=${gifts[0]}
		fi
	done
	quest=$gift_next
	gift_ends "$quest"
	if ((gift_waits_on == 0)); then
		asks_given "$quest" "$gift_with"
	fi
}

# Takes up each gift still waited for as the asking of a time round
# ends, its carry asked as any; once the asking stopped, a list
# couldn't be read or the landing machine took no more, each is told
# to end and its sessions are said left, not asked.
gifts_out() {
	local quest id address
	while ((${#gifts[@]} > 0 && stopped == 0 && unlisted == 0 && halt == 0)); do
		takes_up
	done
	for quest in "${gifts[@]+"${gifts[@]}"}"; do
		kill "${gift_pid[$quest]}" 2>/dev/null || true
		IFS=$tab read -r id address gift_with <<<"${gift_of[$quest]}"
		gathers "$id" "$address" "$gift_with"
		forgets_gift "$quest"
		leaves_each "$quest" "not asked, the asking stopped before $to said it holds its hypha"
	done
	if [[ -n "$gifts_at" ]]; then
		rm -rf "$gifts_at"
		gifts_at=""
	fi
}
