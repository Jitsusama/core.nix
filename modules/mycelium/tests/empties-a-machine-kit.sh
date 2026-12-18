# shellcheck shell=bash
# What each file of cases for empties/a-machine.sh stands on, which
# sources this as its first step: a folder of its own for the run, a
# stand-in mycelium, a stand-in sleep and a clock a case may put ahead
# (`ahead`, in seconds), each put first on the path, the
# lists a case lays for them, and the words a case holds the program
# to. It is sourced with the program and then the stand-in mycelium
# (a-node-an-emptying-asks.sh, which says what marks a case lays for
# it). Sleep is a stand-in so a wait takes no time and is counted, and
# a case may say what happens during one (`on-sleep`, a script run
# once). A carry the stand-in mycelium took to land later (`landings`:
# its quest, its machine and the count of sleeps it lands at, a line
# each) lands as that sleep ends: its quest's sessions stand on that
# machine in the list, and their arrival files say they came whole.
set -euo pipefail

empties=$1
node=$2
WORK=$(mktemp -d)
export WORK
trap 'rm -rf "$WORK"' EXIT
mkdir -p "$WORK/bin"
export PATH="$WORK/bin:$PATH"

fail() {
	echo "empties-a-machine: $*" >&2
	if [[ -f "$WORK/out" ]]; then
		sed 's/^/  said: /' "$WORK/out" >&2
	fi
	if [[ -f "$WORK/calls" ]]; then
		sed 's/^/  asked: /' "$WORK/calls" >&2
	fi
	exit 1
}

printf '#!%s\n' "$BASH" >"$WORK/bin/sleep"
cat >>"$WORK/bin/sleep" <<'EOF'
echo "$*" >>"$WORK/sleeps"
if [[ -e "$WORK/on-sleep" ]]; then
	mv "$WORK/on-sleep" "$WORK/on-sleep.ran"
	bash "$WORK/on-sleep.ran"
fi
if [[ -s "$WORK/landings" ]]; then
	slept=$(wc -l <"$WORK/sleeps")
	: >"$WORK/landings.next"
	while read -r quest to due; do
		if ((due > slept)); then
			echo "$quest $to $due" >>"$WORK/landings.next"
			continue
		fi
		at=$(date -u +%Y-%m-%dT%H:%M:%S.000Z)
		for id in $(jq -r --arg quest "$quest" \
			'.Ok.Sessions[] | select(.quest == $quest) | .id' "$WORK/sessions"); do
			echo "{\"at\":\"$at\",\"whole\":true}" \
				>"$WORK/arrivals/$quest/outbox.from-$to/$id.arrival.json"
		done
		jq -c --arg quest "$quest" --arg to "$to" \
			'.Ok.Sessions |= map(if .quest == $quest then .machine = $to else . end)' \
			"$WORK/sessions" >"$WORK/sessions.next"
		mv "$WORK/sessions.next" "$WORK/sessions"
	done <"$WORK/landings"
	mv "$WORK/landings.next" "$WORK/landings"
fi
EOF
printf '#!%s\n' "$BASH" >"$WORK/bin/mycelium"
cat "$node" >>"$WORK/bin/mycelium"
chmod +x "$WORK/bin/sleep" "$WORK/bin/mycelium"

# A clock a case may put ahead: asked the second, it answers that of
# the true clock and as many more as `ahead` holds. The millisecond
# clock between looks stands still unless a case says how much time
# passed by the asking of a particular carry. Other reads are real.
clock=$(command -v date)
printf '#!%s\n' "$BASH" >"$WORK/bin/date"
cat >>"$WORK/bin/date" <<EOF
if [[ "\$*" == "-u +%s%3N" ]]; then
	millis=10000
	if [[ -s "\$WORK/between" ]]; then
		read -r quest spent <"\$WORK/between"
		if [[ -d "\$WORK/arrivals/\$quest" ]]; then
			millis=\$((millis + spent))
		fi
	fi
	echo "\$millis"
elif [[ "\$*" == "-u +%s" && -s "\$WORK/ahead" ]]; then
	now=\$("$clock" -u +%s)
	ahead=\$(cat "\$WORK/ahead")
	echo \$((now + ahead))
else
	exec "$clock" "\$@"
fi
EOF
chmod +x "$WORK/bin/date"

# A session as the node lists one: its id and address from NAME, on
# MACHINE under QUEST (`-` for none), idle, no terminal joined, driven
# by nobody, and whatever MORE lays over that.
session() {
	local quest=null
	if [[ "$3" != - ]]; then
		quest="\"$3\""
	fi
	jq -nc --arg name "$1" --arg machine "$2" --argjson quest "$quest" \
		--argjson more "${4:-{\}}" '
		{id: "id-\($name)", address: $name, machine: $machine, quest: $quest,
			state: "idle", window: null, presence: {busy: false, driven: false}} * $more'
}

# The list of sessions holds these, each as `session` made it.
listing() {
	printf '%s\n' "$@" | jq -sc '{Ok: {Sessions: .}}' >"$WORK/sessions"
}

# A machine as the node lists one, ready, saying `arrives_fenced` and
# that a carry onto it lays a session's trees, lacking nothing, and
# whatever MORE lays over that.
machine() {
	jq -nc --arg name "$1" --argjson more "${2:-{\}}" '
		{name: $name, state: "ready", room: {lacks: [], over: [], saturated: false},
			declared: {arrives_fenced: true,
				carry_takes: ({takes: 1, roomTrees: true} | tojson)}} * $more'
}

# The list of machines holds these.
made() {
	printf '%s\n' "$@" | jq -sc '{Ok: {Machines: .}}' >"$WORK/machines"
}

# A case starts from two fit machines, no marks and nothing asked.
fresh() {
	find "$WORK" -mindepth 1 -maxdepth 1 ! -name bin -exec rm -rf {} +
	: >"$WORK/sleeps"
	kestrel=$(machine kestrel)
	osprey=$(machine osprey)
	made "$kestrel" "$osprey"
}

# Runs the program from kestrel onto osprey with WORDS, keeping what
# it said and how it ended. It asks each session once (`--again 0`)
# unless WORDS say how long it goes round again, as the cases of
# empties-a-machine-again.sh do.
run() {
	ended=0
	bash "$empties" --from kestrel --to osprey --state "$WORK/state" \
		--arrivals "$WORK/arrivals" --again 0 --at-once 1 "$@" \
		>"$WORK/out" 2>"$WORK/err" || ended=$?
}

ends() {
	((ended == $1)) || fail "$2: it ended $ended, not $1"
}

says() {
	grep -qF -- "$1" "$WORK/out" || fail "$2: it never said «$1»"
}

# No line it said holds these words.
never_says() {
	if grep -qF -- "$1" "$WORK/out"; then
		fail "$2: it said «$1»"
	fi
}

# A line it said ends with these words, so nothing follows them.
closes() {
	awk -v words="$1" '
		length($0) >= length(words) &&
			substr($0, length($0) - length(words) + 1) == words { found = 1 }
		END { exit !found }' "$WORK/out" || fail "$2: no line it said ends «$1»"
}

# It said the first words on a line before any line with the second.
before() {
	awk -v first="$1" -v second="$2" '
		!a && index($0, first) { a = NR }
		!b && index($0, second) { b = NR }
		END { exit !(a && b && a < b) }' "$WORK/out" ||
		fail "$3: it didn't say «$1» before it said «$2»"
}

# It said these words on as many lines.
said_times() {
	local times
	times=$(grep -cF -- "$1" "$WORK/out") || times=0
	((times == $2)) || fail "$3: it said «$1» $times times, not $2"
}

# What LAYS over the session of an address in the list, as a filter.
later() {
	printf '.Ok.Sessions |= map(if .address == "%s" then . * %s else . end)\n' "$1" "$2"
}

asked() {
	grep -qxF -- "$1" "$WORK/calls" || fail "$2: it never asked «$1»"
}

# No share and no carry was asked.
asked_nothing() {
	if grep -qE '(^| )(share|carry) ' "$WORK/calls" 2>/dev/null; then
		fail "$1: a share or a carry was asked"
	fi
}

# The shares and carries asked were these, in this order.
ordered() {
	local got
	got=$(grep -oE '(share|carry) [^ ]+' "$WORK/calls" | tr '\n' ' ') || got=""
	[[ "$got" == "$1 " ]] || fail "$2: it asked ${got:-nothing }and not $1"
}
