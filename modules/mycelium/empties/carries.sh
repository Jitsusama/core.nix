# shellcheck shell=bash # a-machine.sh, which reads it, runs under bash.
# The carries the program that empties a machine has out at once: how
# each is looked at beside the others, what comes of one once it
# is read back, its session refused it or its bound ran out, and how
# the landing machine stands for one more. A part
# of a-machine.sh, which reads it from its own folder once it knows
# what it was asked.

# As a-machine.sh sets them, said here too so that this file read
# alone says how a failure inside it ends.
set -euo pipefail
shopt -s inherit_errexit

# What it was asked, which a-machine.sh sets before it reads this.
: "${from:?a-machine.sh reads this once it knows the machine left}"
: "${to:?a-machine.sh reads this once it knows the landing machine}"
: "${within:?a-machine.sh reads this once it knows how long a carry may take}"
: "${asks[0]:?a-machine.sh reads this once it knows whom it asks}"
: "${at_once:?a-machine.sh reads this once it knows how many it asks at once}"
: "${arrivals?}" "${tab?}" "${why?}" "${nl?}" "${to_wants?}" "${stands?}"
# What a run counts as it goes, which ends.sh sets before this is read.
: "${needed?}" "${stopped?}" "${#asked_of[@]}"

# How long a session whose arrival's file says it is under way is
# waited for, from its asking (RETRIES.md).
arriving_within=3600

# The carries out, by the id of their session, in the order they were
# asked. Of each: its session's address and quest, the second it was
# asked, what its session said of its carry before that, how many
# seconds of looks it has had and may have, and what its arrival's
# file last said, where that is no word that it came whole.
out=()
declare -A out_address=() out_quest=() out_began=() out_before=()
declare -A out_waited=() out_bound=() out_under=()
# The quests whose carry was asked with no gift: one that ended,
# which this machine shares no longer (a-machine.sh). No arrival's
# file comes here of such a quest, so its sessions are read back by
# the list alone.
declare -A ungiven=()

# Asks the node the carry of a quest, whose session an address names,
# and keeps how that ended (`carried`), what was said (`answer`) and
# the words of the one refusal asked again here (`unheard`). The
# machine left may hear that the landing one was given the quest a
# moment after that one holds it, and a node that takes no asking of
# its maker's for that word refuses the carry until it has, with its
# session told nothing. That one refusal is asked again each two
# seconds, sixteen at the most (RETRIES.md).
asks_carry() {
	local again
	unheard="never said \"$to\" was given $1,"
	carried=0
	answer=$("${asks[@]}" carry "$1" --to "$to" --why "$why" 2>&1 </dev/null) || carried=$?
	for ((again = 0; carried != 0 && again < 16; again += 2)); do
		if [[ "$answer" != *"$unheard"* ]]; then
			break
		fi
		sleep 2
		say "asks the carry of $2 again: $from hadn't heard that $to was given $1"
		carried=0
		answer=$("${asks[@]}" carry "$1" --to "$to" --why "$why" 2>&1 </dev/null) ||
			carried=$?
	done
}

# A carry is out: of the session of an id, with its address, its
# quest, what it said of its carry before the asking and the second
# it was asked.
goes_out() {
	out+=("$1")
	out_address[$1]=$2 out_quest[$1]=$3 out_before[$1]=$4 out_began[$1]=$5
	out_waited[$1]=0 out_bound[$1]=$within out_under[$1]=""
}

# Waits until one of the carries out came in, where the node refused
# one more a turn of the two machines. It keeps a turn of theirs for
# each carry until it sees that carry's session, as many as it says
# and an older node one, so from here no more are out at once than
# were as it refused.
comes_one() {
	local had=${#out[@]} many
	if ((at_once > had)); then
		at_once=$had
		many="$had carries at once"
		((had != 1)) || many="one carry at a time"
		say "asks $many from here: the node kept the turn of $from and $to from one more"
	fi
	waits_one
}

# Looks at the carries out until one of them came in.
waits_one() {
	local had=${#out[@]}
	while ((${#out[@]} >= had)); do
		looks
	done
}

# What the landing machine says now (judges.sh): why it takes no
# arrival, or `unlisted` (`taken`); whether a carry onto it lays again
# what a session has standing to the person (`to_wants`); and how busy
# it is, where that bars a landing for now (`busy`).
lands_now() {
	local said
	said=$(unfit)
	taken=${said%%"$nl"*} to_wants=0 busy=""
	if [[ "$said" == *"${nl}wants${nl}"* ]]; then
		to_wants=1
	fi
	if [[ "$said" == *"$nl"* && "$said" != *"${nl}calm" ]]; then
		busy=${said##*"$nl"}
	fi
}
# How the landing machine stands for one more landing (`stands`):
# `fit`, `unlisted`, `unfit` or `busy`. Busy while carries of this run
# are out, their arrivals may be the work it is at: one is waited in,
# said each time, and the machine read again.
landing() {
	while :; do
		lands_now 2>/dev/null
		if [[ "$taken" == unlisted ]]; then
			stands=unlisted
		elif [[ -n "$taken" ]]; then
			stands=unfit
		elif [[ -z "$busy" ]]; then
			stands=fit
		elif ((${#out[@]} == 0 || stopped == 1)); then
			stands=busy
		else
			say "asks $1 once a carry of this run came in: $to is $busy"
			waits_one
			continue
		fi
		return
	done
}

# A carry is out no longer.
comes_in() {
	local one kept=()
	for one in "${out[@]}"; do
		[[ "$one" == "$1" ]] || kept+=("$one")
	done
	out=("${kept[@]+"${kept[@]}"}")
	unset "out_address[$1]" "out_quest[$1]" "out_began[$1]" "out_before[$1]"
	unset "out_waited[$1]" "out_bound[$1]" "out_under[$1]"
}

# One look at each carry out: after a second while one of them has
# been looked at for under two minutes, and after five else. The
# node is asked its list once a look, however many carries are out,
# and each is read from that one list: none where it can't be read
# this once, which the next look may mend.
looks() {
	local id pace=5 listed
	for id in "${out[@]}"; do
		((out_waited[$id] >= 120)) || pace=1
	done
	sleep "$pace"
	listed=$("${asks[@]}" sessions -o json </dev/null) || listed=""
	for id in "${out[@]}"; do
		looks_at "$id" "$pace" "$listed"
	done
}

# One look at the carry of an id, a pace of seconds after its last,
# in the list this look read.
# What the session says of this carry is read from the same list as
# where it stands: one that says it refused it moved nothing and is
# waited for no longer. Where a folder of arrivals is named its
# arrival's file is read too. A session stands on the landing machine
# only once its arrival ended, so one whose file says the arrival is
# under way is waited for an hour from its asking where the bound is
# shorter, and one whose file says it didn't come whole is waited for
# no longer.
looks_at() {
	local id=$1 look stood its whole
	look=$(stands_on "$id" "$3")
	stood=${look%%"$tab"*}
	its=$(of_this_carry "${out_before[$id]}" "${look#*"$tab"}")
	if [[ "$stood" == "$to" || "$its" == refused"$tab"* ]]; then
		ends_one "$id" "$stood" "$its"
		return
	fi
	if [[ -n "$arrivals" && -z "${ungiven[${out_quest[$id]}]-}" ]]; then
		whole=$(came_whole "${out_quest[$id]}" "$id" "${out_began[$id]}")
		case "$whole" in
		"still says it is under way"*)
			if [[ -z "${out_under[$id]}" ]] && ((out_bound[$id] < arriving_within)); then
				out_bound[$id]=$arriving_within
				say "waits for ${out_address[$id]} an hour from its asking at the most:" \
					"its arrival's file $whole"
			fi
			out_under[$id]=$whole
			;;
		says*)
			out_under[$id]=$whole
			ends_one "$id" "$stood" "$its"
			return
			;;
		*) ;;
		esac
	fi
	out_waited[$id]=$((out_waited[$id] + $2))
	if ((out_waited[$id] >= out_bound[$id])); then
		ends_one "$id" "$stood" "$its"
	fi
}

# What comes of the carry of an id, looked at for the last time: where
# its session stood by the list then and what it said of this carry.
# One that refused is asked again as the run next goes round, however
# many refused before it: a session that holds work it won't leave is
# ordinary. One not read back on the landing machine, whose arrival's
# file doesn't say it came whole, or whose scratch that file says
# wasn't laid there or says in a way that doesn't read, stops the
# run's asking. Any other moved.
ends_one() {
	local id=$1 stood=$2 its=$3 said took asked whole scratch kept ended=""
	local address=${out_address[$id]} quest=${out_quest[$id]}
	local began=${out_began[$id]} under=${out_under[$id]} brought=()
	comes_in "$id"
	if [[ "$stood" != "$to" && "$its" == refused"$tab"* ]]; then
		said=${its#*"$tab"}
		asked_of["$id"]=refused
		later "$address" "$quest" \
			"it refused its carry to $to, and nothing moved: ${said:-it says no more}"
		return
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
		return
	fi
	whole="not read, since no folder of arrivals was named"
	if [[ -n "${ungiven[$quest]-}" ]]; then
		whole="none comes of a quest this machine shares no longer, so it is read back"
		whole+=" by the list alone"
		brought=(ended)
	elif [[ -n "$arrivals" ]]; then
		whole=$(read_whole "$quest" "$id" "$began")
		if [[ "$whole" != whole ]]; then
			say "STOPS: $address stands on $to after $took s, and its arrival's file $whole"
			left+=("$address ($quest): on $to, its arrival's file $whole")
			keeps_all "$address" "$quest" stayed "on $to, its arrival's file $whole"
			stopped=1
			return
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
			return
			;;
		*)
			say "STOPS: $address stands on $to after $took s, and what its arrival's file" \
				"says of its scratch can't be read"
			left+=("$address ($quest): on $to, what came of its scratch not read")
			keeps_all "$address" "$quest" stayed \
				"what its arrival's file says of its scratch can't be read"
			stopped=1
			return
			;;
		esac
		by_file=$((by_file + 1))
		ended=$(ended_at "$quest" "$id")
	fi
	moved=$((moved + 1))
	landed+=("$id$tab$address")
	say "moved $address to $to in $took s; its arrival's file: $whole"
	# When the arrival ended is the landing machine's clock and this
	# line's own time is this machine's, so the two are said and not
	# taken from one another.
	if [[ -n "$ended" ]]; then
		say "$address's arrival ended $ended by its file"
	fi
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
	ended)
		# Nothing of it is one that may be needed: a quest's end takes
		# its scratch away where it ended, so none was there to stay.
		say "of $address's scratch no row is kept: its quest ended, which takes its" \
			"scratch away where it ended"
		;;
	*)
		keeps_all "$address" "$quest" "not told" \
			"no folder of arrivals was named, so what came of it isn't read"
		;;
	esac
}

# What the arrival's file of a session read on the landing machine
# says (`came_whole`), read each five seconds for a minute where it
# doesn't yet say whether it came whole: a file that says so is the
# answer, and any other may be one still being written.
read_whole() {
	local whole waited
	whole=$(came_whole "$1" "$2" "$3")
	for ((waited = 0; waited < 60; waited += 5)); do
		if [[ "$whole" == whole || "$whole" == says* ]]; then
			break
		fi
		sleep 5
		whole=$(came_whole "$1" "$2" "$3")
	done
	printf '%s\n' "$whole"
}
