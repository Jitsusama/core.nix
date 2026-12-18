# shellcheck shell=bash # a-machine.sh, which reads it, runs under bash.
# The carries the program that empties a machine has out at once: how
# each is looked at beside the others, what comes of one once it
# is read back, its session refused it or its bound ran out, what is
# made of a refusal while the carry's order stands, and how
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

# The end of the last look in milliseconds, and the carries asked
# since then, whose own waits began later.
look_ended=""
declare -A newly_out=()
# The quests whose carry was asked with no gift: one that ended,
# which this machine shares no longer (a-machine.sh). No arrival's
# file comes here of such a quest, so its sessions are read back by
# the list alone.
declare -A ungiven=()

# Notes a quest whose giving ended saying it ended (`reason`,
# `ended`) as given to no machine, and says so. Its session isn't
# passed over: the carry is asked with no gift, which the machine
# left makes on its own word.
gives_none() {
	ungiven[$1]=1
	say "gives nothing of $1 to $to: it ended, and this machine shares it no longer, so" \
		"its carry is asked with no gift"
}

# How many seconds the order of a carry stands through its session's
# refusal (RETRIES.md), and whether the node's answer to the carry
# last asked said until when it does (`standsUntil`): a session that
# refuses such an order keeps it and goes once nothing holds it, and
# the node that carries it on waits the refusal out. A node from
# before that word says no time, and a refusal spends its order.
order_stands=1200 order_said=0
# Whether this machine's mycelium takes that word (`--stands`): one
# from before it ends on its own usage, which is no refusal of the
# carry, so from the first such answer each carry is asked without.
order_word=1
# The carries whose session refused while its order stands, by the id
# of their session: out no longer, so that another is asked in its
# place, and looked at beside those out until the session stands on
# the landing machine, the order's time passed or the run ends. Of
# each carry: the second its order stands until, by this machine's
# clock from its asking, nothing where a refusal spends it; and, once
# it refused, what the session said and what is said of it.
standing=()
declare -A out_until=() out_said=() out_why=()
# Whether the carry last looked at is kept though its session says
# it refused (`stands_by`).
waits_on=0
# The sessions of the list a look read, each as `judged` says it
# (judges.sh), made at the first order that look finds standing, and
# the quests whose order that look took back (`fits_still`).
look_judged="" look_back=" "

# One asking of a quest's carry, keeping how it ended (`carried`) and
# what was said (`answer`): with how long its order stands, or
# without where this machine's mycelium takes no such word.
asks_once() {
	carried=0
	if ((order_word == 1)); then
		answer=$("${asks[@]}" carry "$1" --to "$to" --why "$why" --stands "$order_stands" \
			2>&1 </dev/null) || carried=$?
	else
		answer=$("${asks[@]}" carry "$1" --to "$to" --why "$why" 2>&1 </dev/null) || carried=$?
	fi
}

# Asks the node the carry of a quest, whose session an address names,
# and keeps how that ended (`carried`), what was said (`answer`) and
# the words of the one refusal asked again here (`unheard`). The
# machine left may hear that the landing one was given the quest a
# moment after that one holds it, and a node that takes no asking of
# its maker's for that word refuses the carry until it has, with its
# session told nothing. That one refusal is asked again each two
# seconds, sixteen at the most (RETRIES.md). Each asking says how long
# its order stands, and whether the answer said until when is kept
# (`order_said`), unless this machine's mycelium takes no such word:
# that is said once, as its usage first ends an asking (64, naming
# the word), and the carry is asked again at once without it.
asks_carry() {
	local again until
	unheard="never said \"$to\" was given $1,"
	order_said=0
	asks_once "$1"
	if ((carried == 64 && order_word == 1)) && [[ "$answer" == *--stands* ]]; then
		order_word=0
		say "asks each carry with no time for its order to stand: this machine's mycelium" \
			"takes no --stands, so a session that refuses is asked again each time round"
		asks_once "$1"
	fi
	for ((again = 0; carried != 0 && again < 16; again += 2)); do
		if [[ "$answer" != *"$unheard"* ]]; then
			break
		fi
		sleep 2
		say "asks the carry of $2 again: $from hadn't heard that $to was given $1"
		asks_once "$1"
	done
	until=$(jq -Rr 'fromjson? | objects | .standsUntil | strings' <<<"$answer")
	if ((carried == 0)) && [[ -n "$until" ]]; then
		order_said=1
	fi
}

# A carry is out: of the session of an id, with its address, its
# quest, what it said of its carry before the asking and the second
# it was asked.
goes_out() {
	out+=("$1")
	newly_out[$1]=1
	out_address[$1]=$2 out_quest[$1]=$3 out_before[$1]=$4 out_began[$1]=$5
	out_waited[$1]=0 out_bound[$1]=$within out_under[$1]=""
	out_until[$1]="" out_said[$1]="" out_why[$1]=""
	if ((order_said == 1)); then
		out_until[$1]=$(($5 + order_stands))
	fi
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

# A carry is out no longer, and kept for no order that stands.
comes_in() {
	local one kept=() stood=()
	for one in "${out[@]+"${out[@]}"}"; do
		[[ "$one" == "$1" ]] || kept+=("$one")
	done
	for one in "${standing[@]+"${standing[@]}"}"; do
		[[ "$one" == "$1" ]] || stood+=("$one")
	done
	out=("${kept[@]+"${kept[@]}"}") standing=("${stood[@]+"${stood[@]}"}")
	unset "out_address[$1]" "out_quest[$1]" "out_began[$1]" "out_before[$1]"
	unset "out_waited[$1]" "out_bound[$1]" "out_under[$1]"
	unset "out_until[$1]" "out_said[$1]" "out_why[$1]"
}

# Whether the carry of an id, whose session says it refused it and
# why, is kept all the same (`waits_on`): while its order stands. As
# it first is, the carry is out no longer and its session is said
# passed over for what the order's time may end, so the run goes
# round for it and asks it no other meanwhile (a-quest.sh).
stands_by() {
	local id=$1 one kept=() till now
	waits_on=0
	now=$(date -u +%s)
	if [[ -z "${out_until[$id]}" ]] || ((now >= out_until[$id])); then
		return 0
	fi
	waits_on=1
	till=$(date -u -d "@${out_until[$id]}" +%H:%M:%SZ)
	out_said[$id]=${2:-it says no more}
	out_why[$id]="it refused its carry to $to, and its order stands until $till: ${out_said[$id]}"
	for one in "${standing[@]+"${standing[@]}"}"; do
		[[ "$one" != "$id" ]] || return 0
	done
	for one in "${out[@]}"; do
		[[ "$one" == "$id" ]] || kept+=("$one")
	done
	out=("${kept[@]+"${kept[@]}"}")
	standing+=("$id")
	later "${out_address[$id]}" "${out_quest[$id]}" "${out_why[$id]}"
}

# Judges the session of an id again while its order stands, from the
# list a look read, as it was judged before its asking: it may have
# put a question to the person since, and a carry onto a machine that
# doesn't say it lays that again would ring them for it twice. One
# the judge now passes over is said so, with that it was read again
# while its order stood, and the order of its quest is taken back, a
# quest once a look (cordons.sh). Only one that still says it refused
# is judged: one that took the order up leaves all the same.
fits_still() {
	local id=$1 barred address quest
	if [[ -z "$look_judged" ]]; then
		look_judged=$(judged <<<"$2")
	fi
	barred=$(awk -F '\t' -v id="$id" '$2 == id && $1 == "pass" { print $8 }' <<<"$look_judged")
	if [[ -z "$barred" ]]; then
		return 0
	fi
	address=${out_address[$id]} quest=${out_quest[$id]}
	stands_no_more "$address" "$quest"
	comes_in "$id"
	asked_of["$id"]=refused
	pass "$address" "$quest" "$barred, read again while its order stood"
	if [[ "$look_back" != *" $quest "* ]]; then
		look_back+="$quest "
		withdraws "$quest" "$to"
	fi
}

# Takes from those left what was said of a session while its order
# stood, with what the run counted for it, as its carry ends another
# way: it went, its order's time passed or the run ends.
stands_no_more() {
	local one kept=() said="$1 ($2): it refused its carry to $to, and its order stands until "
	for one in "${left[@]+"${left[@]}"}"; do
		if [[ "$one" == "$said"* ]]; then
			passed=$((passed - 1)) due=$((due - 1))
		else
			kept+=("$one")
		fi
	done
	left=("${kept[@]+"${kept[@]}"}")
}

# Takes back each order that still stands as the run ends, a quest
# once (cordons.sh), and says its session passed over for it: the
# machine left keeps it, so it is to carry no more for this run.
takes_back() {
	local id quest address asked=" "
	for id in "${standing[@]+"${standing[@]}"}"; do
		quest=${out_quest[$id]} address=${out_address[$id]}
		if [[ "$asked" != *" $quest "* ]]; then
			asked+="$quest "
			withdraws "$quest" "$to"
		fi
		stands_no_more "$address" "$quest"
		asked_of["$id"]=refused
		pass "$address" "$quest" "it refused its carry to $to, and its order is taken back\
 as the run ends: ${out_said[$id]}"
	done
	standing=()
}

# Five seconds of the wait between two times round: a look at each
# order that stands, where one does, and a sleep else.
rests() {
	if ((${#standing[@]} > 0)); then
		looks
	else
		sleep 5
	fi
}

# Giving and asking more carries can take the whole time between
# looks. Wait only what remains, or the full pace before the first
# look and where the clock went back.
wait_for_look() {
	local pace=$1 spent=0 now left delay
	if [[ -n "$look_ended" ]]; then
		now=$(date -u +%s%3N)
		spent=$((now - look_ended))
	fi
	if ((spent <= 0)); then
		sleep "$pace"
		newly_out=()
	else
		left=$((pace * 1000 - spent))
		if ((left > 0)); then
			printf -v delay '%d.%03d' "$((left / 1000))" "$((left % 1000))"
			sleep "$delay"
		fi
	fi
}

# One look at each carry out, and at each kept for an order that
# stands: after a second while one of those out has been looked at
# for under two minutes, and after five else. The
# node is asked its list once a look, however many carries are out,
# and each is read from that one list (`listed`): none where it
# can't be read this once, which the next look may mend.
looks() {
	local id pace=5 listed
	for id in "${out[@]+"${out[@]}"}"; do
		((out_waited[$id] >= 120)) || pace=1
	done
	wait_for_look "$pace"
	listed=$(listed sessions 2>/dev/null)
	look_judged="" look_back=" "
	for id in "${out[@]+"${out[@]}"}" "${standing[@]+"${standing[@]}"}"; do
		# An early look can find a new carry home, but the time
		# before it was asked cannot spend its bound.
		if [[ -n "${newly_out[$id]-}" ]]; then
			looks_at "$id" 0 "$listed"
		else
			looks_at "$id" "$pace" "$listed"
		fi
	done
	newly_out=()
	look_ended=$(date -u +%s%3N)
}

# One look at the carry of an id, a pace of seconds after its last,
# in the list this look read.
# What the session says of this carry is read from the same list as
# where it stands: one that says it refused it moved nothing and is
# waited for no longer, unless its order stands (`stands_by`): then
# it is judged again (`fits_still`) and, still fit, looked at on, as
# any carry once its session took the order up. Where a folder of
# arrivals is named its arrival's file is read too. A session
# stands on the landing machine only once its arrival ended, so one
# whose file says the arrival is under way is waited for an hour
# from its asking where the bound is shorter, and one whose file
# says it didn't come whole is waited for no longer.
looks_at() {
	local id=$1 look stood its whole heard
	look=$(stands_on "$id" "$3")
	stood=${look%%"$tab"*}
	heard=$(carry_told "$id" <<<"${3:-null}")
	its=$(of_this_carry "${out_before[$id]}" "${look#*"$tab"}" "$heard")
	if [[ "$stood" != "$to" && "$its" == refused"$tab"* ]]; then
		stands_by "$id" "${its#*"$tab"}"
		if ((waits_on == 1)); then
			fits_still "$id" "$3"
			return 0
		fi
	fi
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

# Sets `follows` where the lines of what stayed of a session's scratch
# (`scratch_came`'s, from its third on) say the archive of that
# scratch, by the session's id, is awaited, and empties it where they
# don't; it is run on its own line, so a fault in it ends the run: its laying named it as
# one that may be needed and that wasn't there. An arrival names it
# so where the session came on ahead of the archive, and the
# session's own pi lays it at a later look. One that landed and
# wasn't laid is named with another why, and no pi reads that one
# again by itself, so it follows nothing; nor does another session's
# archive, a file a session named alike under a folder of its
# scratch, or a scratch that went in parts, whose row no run ends.
archive_follows() {
	local line
	follows=""
	for line in "${@:2}"; do
		if [[ "$line" == "awaited$tab$1.scratch.tar" ]]; then
			follows=1
		fi
	done
}

# What comes of the carry of an id, looked at for the last time: where
# its session stood by the list then and what it said of this carry.
# One that refused is asked again as the run next goes round, however
# many refused before it: a session that holds work it won't leave is
# ordinary. One not read back on the landing machine, whose arrival's
# file doesn't say it came whole, or whose scratch that file says
# wasn't laid there or says in a way that doesn't read, stops the
# run's asking. Any other moved, and so did one whose scratch isn't
# laid there and whose arrival names that scratch's own archive
# among what stayed (`archive_follows`): the row kept of the archive
# bars the machine left until a run reads it laid (laid-late.sh).
ends_one() {
	local id=$1 stood=$2 its=$3 said took asked whole scratch kept ended=""
	local address=${out_address[$id]} quest=${out_quest[$id]}
	local began=${out_began[$id]} under=${out_under[$id]} brought=() follows=""
	if [[ -n "${out_why[$id]}" ]]; then
		stands_no_more "$address" "$quest"
	fi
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
		whole="none comes of a hypha this machine shares no longer, so it is read back"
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
		# One that came on ahead of its archive is no such move: its
		# own pi lays the archive once it lands, and stopping here
		# would end an emptying at its first large scratch.
		scratch=$(scratch_came "$quest" "$id")
		mapfile -t brought <<<"$scratch"
		if [[ "${brought[0]}" == unlaid ]]; then
			archive_follows "$id" "${brought[@]:2}"
			if [[ -n "$follows" ]]; then
				brought[0]=follows
			fi
		fi
		case "${brought[0]}" in
		laid | unsaid | follows) ;;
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
	follows)
		awaited=$((awaited + 1))
		say "of $address's scratch the archive is still to land on $to (${brought[1]} laid" \
			"there): the session's pi lays it as a turn of the session next begins there," \
			"and a later run here ends the row kept of it"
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
		say "of $address's scratch no row is kept: its hypha ended, which takes its" \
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
