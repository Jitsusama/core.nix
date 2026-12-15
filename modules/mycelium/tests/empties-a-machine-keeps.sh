#!/usr/bin/env bash
# Holds empties/a-machine.sh to what it keeps of a session's scratch
# that stayed on the machine left and says of letting that machine
# go: a path its arrival says isn't needed stays by design and bars
# nothing, the arrival's own count of what may be needed is the one
# kept, what the packing left out is said with what the laying left,
# the run's end names the sessions that bar the machine, four at the
# most, and a file of what stayed with no place for a session's rows
# asks no session more. What a carry brought is held in
# empties-a-machine-brings.sh.
#
# Usage: tests/empties-a-machine-keeps.sh EMPTIES [NODE [KIT]]
#
# NODE and KIT are as empties-a-machine-asks.sh takes them.
set -euo pipefail

# The kit may be handed in by its store path; shellcheck reads it from here.
# shellcheck source=SCRIPTDIR/empties-a-machine-kit.sh
. "${3:-$(dirname "$0")/empties-a-machine-kit.sh}" "$1" \
	"${2:-$(dirname "$0")/a-node-an-emptying-asks.sh}"

kept="$WORK/state/stayed-needed.tsv"
may="stayed on kestrel and may be needed"
bars="kestrel is not to be released:"
goes="kestrel goes once a later row of stayed-needed.tsv says each was laid elsewhere or \
isn't needed"
free="nothing that may be needed stayed on kestrel of the sessions this run moved"

# A row it is to have kept of skiff's scratch, less when and the
# machine left, a call a row: the PATH, then WHY.
tab=$'\t'
want=""
row() {
	want+="${want:+$'\n'}skiff${tab}Q-ONE$tab$1${tab}stayed: $2"
}

# The rows it kept of what stayed are those said since the last look
# (`row`), and no other.
keeps() {
	local rows
	rows=$(cut -f3- "$kept" 2>/dev/null) || rows=""
	[[ "$rows" == "$want" ]] || fail "$1: it kept «$rows» of what stayed, not «$want»"
	want=""
}

never_says() {
	if grep -qF -- "$1" "$WORK/out"; then
		fail "$2: it said «$1»"
	fi
}

# Skiff alone on kestrel, its arrival saying SCRATCH of its quest's
# scratch, moved.
brings() {
	fresh
	one=$(session skiff kestrel Q-ONE)
	listing "$one"
	printf '%s\n' "$1" >"$WORK/scratch.Q-ONE"
	run --all
}

# A path the arrival says isn't needed stays by design: it is said
# so, kept as no row, and bars nothing.
case="a path that stays by design"
brings '{"laid": true, "files": 1, "bytes": 1, "stayedNeeded": 0, "stayed": [
	{"path": "tmp", "why": "the quest'"'"'s temporary folder", "needed": false},
	{"path": "target", "why": "build output", "needed": false}]}'
ends 0 "$case"
closes "of skiff's scratch, stayed on kestrel by design: tmp (the quest's temporary folder)" \
	"$case"
closes "of skiff's scratch, stayed on kestrel by design: target (build output)" "$case"
never_says "may be needed:" "$case"
[[ ! -e "$kept" ]] || fail "$case: it kept a row of a path that isn't needed"
closes "$free" "$case"
never_says "is not to be released" "$case"
closes "and 2 paths stayed on kestrel" "$case"

# Only `needed` said false is a path that isn't needed: any other
# word of it, and none, is a path that may be.
case="a path whose need is said oddly"
brings '{"laid": true, "files": 1, "bytes": 1, "stayed": [
	{"path": "a", "why": "w", "needed": "false"}, {"path": "b", "why": "w", "needed": null},
	{"path": "c", "why": "w", "needed": 0}, {"path": "d", "why": "w", "needed": true}]}'
ends 0 "$case"
never_says "by design" "$case"
row a w
row b w
row c w
row d w
keeps "$case"

# The arrival's own count of what may be needed is the one kept: a
# count past the paths it names is kept as a row of those not named,
# and what it leaves unnamed past that count bars nothing.
case="a count of what may be needed"
brings '{"laid": true, "files": 1, "bytes": 1, "stayedNeeded": 4, "more": 9, "stayed": [
	{"path": "notes/.env", "why": "it is hidden"},
	{"path": "tmp", "why": "the quest'"'"'s temporary folder", "needed": false}]}'
ends 0 "$case"
closes "of skiff's scratch, $may: notes/.env (it is hidden)" "$case"
closes "of skiff's scratch, stayed on kestrel and not named: 9 more" "$case"
row notes/.env "it is hidden"
row "3 not named" "its arrival's file names no more"
keeps "$case"
closes "$bars 4 paths that may be needed stayed there, of skiff" "$case"
closes "$goes" "$case"

# A count smaller than the paths it names as needed is no count of
# them: each named is kept.
case="a count under what is named"
brings '{"laid": true, "files": 1, "bytes": 1, "stayedNeeded": 0, "stayed": [
	{"path": "a", "why": "w"}, {"path": "b", "why": "w"}]}'
ends 0 "$case"
row a w
row b w
keeps "$case"
closes "$bars 2 paths that may be needed stayed there, of skiff" "$case"

# A count that doesn't read is no word that a path isn't needed:
# every path the arrival names may be, whatever it says of each.
case="a count that doesn't read"
brings '{"laid": true, "files": 1, "bytes": 1, "stayedNeeded": "none", "stayed": [
	{"path": "tmp", "why": "w", "needed": false}]}'
ends 0 "$case"
never_says "by design" "$case"
row tmp w
keeps "$case"

# What the packing left out of the archive is said after what the
# laying left of it, held to the same shape, and its unnamed counted
# with the laying's.
case="what the packing left out"
brings '{"laid": true, "files": 1, "bytes": 1, "more": 1,
	"stayed": [{"path": "laid-not", "why": "it is past 64 MiB"}],
	"packed": {"more": 2, "stayed": [{"path": "big.bin", "why": "it is past 64 MiB"},
		{"path": "tmp", "why": "the quest'"'"'s temporary folder", "needed": false}]}}'
ends 0 "$case"
closes "of skiff's scratch, $may: laid-not (it is past 64 MiB)" "$case"
closes "of skiff's scratch, $may: big.bin (it is past 64 MiB)" "$case"
closes "of skiff's scratch, stayed on kestrel by design: tmp (the quest's temporary folder)" \
	"$case"
closes "of skiff's scratch, stayed on kestrel and not named: 3 more" "$case"
row laid-not "it is past 64 MiB"
row big.bin "it is past 64 MiB"
row "3 not named" "its arrival's file names no more"
keeps "$case"
closes "and 6 paths stayed on kestrel" "$case"

# Sixty-four paths are read of one arrival, the laying's first; the
# rest are counted as not named, and kept so.
case="more paths than are read"
many=$(jq -nc '{laid: true, files: 1, bytes: 1,
	stayed: [range(1; 61) | {path: "l\(.)", why: "w"}],
	packed: {stayed: [range(1; 11) | {path: "k\(.)", why: "w"}]}}')
brings "$many"
ends 0 "$case"
rows=$(wc -l <"$kept")
((rows == 65)) || fail "$case: it kept $rows rows, not 65"
rows=$(cut -f5 "$kept" | tail -n 3 | tr '\n' ' ')
[[ "$rows" == "k3 k4 6 not named " ]] || fail "$case: its last rows name «$rows»"
closes "$bars 70 paths that may be needed stayed there, of skiff" "$case"

# Sixteen paths are said of one session, those that stay by design
# among them: the rest are counted as not named.
case="more paths by design than are said"
many=$(jq -nc '{laid: true, files: 1, bytes: 1, stayedNeeded: 0,
	stayed: [range(1; 18) | {path: "d\(.)", why: "w", needed: false}]}')
brings "$many"
ends 0 "$case"
closes "of skiff's scratch, stayed on kestrel by design: d16 (w)" "$case"
never_says "d17 (w)" "$case"
closes "of skiff's scratch, stayed on kestrel and not named: 1 more" "$case"
[[ ! -e "$kept" ]] || fail "$case: it kept a row of a path that isn't needed"
closes "$free" "$case"

# The end names the sessions that bar the machine left, four at the
# most and the rest counted, in a line under 240 letters after its
# time. A scratch no file says came is no path: with no path kept,
# the sessions' whole scratch alone is counted.
case="five sessions that bar the machine"
fresh
lists=()
for name in auk1 auk2 auk3 auk4 auk5; do
	lists+=("$(session "$name" kestrel "Q-$name")")
done
listing "${lists[@]}"
run --all
ends 0 "$case"
closes "$bars all of 5 sessions' scratch stayed there, of auk1, auk2, auk3, auk4 and 1 more" \
	"$case"
closes "$goes" "$case"
# Each line of a release is under 240 letters after its time.
short_lines() {
	local lines line
	lines=$(grep -E "is not to be released| goes once " "$WORK/out") || lines=""
	while read -r line; do
		line=${line#* }
		((${#line} < 240)) || fail "$1: a line of the release is ${#line} letters"
	done <<<"$lines"
}
short_lines "$case"

# Addresses and counts as long as they come keep it under 240: five
# sessions whose arrivals count all they can, and a sixth whose
# arrival says nothing of a scratch.
case="the longest line of a release"
fresh
lists=()
for name in a b c d e; do
	long=$name$name$name$name$name$name
	echo '{"laid": true, "files": 1, "bytes": 1, "stayedNeeded": 9007199254740991}' \
		>"$WORK/scratch.Q-$long"
	lists+=("$(session "$long" kestrel "Q-$long")")
done
lists+=("$(session ffffff kestrel Q-ffffff)")
listing "${lists[@]}"
run --all
ends 0 "$case"
says "$bars 45035996273704955 paths that may be needed and all of 1 session's scratch stayed \
there, of aaaaaa, bbbbbb, cccccc, dddddd and 2 more" "$case"
short_lines "$case"

# Nothing moved and nothing kept says nothing of a release.
case="a run that moved none"
fresh
listing
run --all
ends 0 "$case"
never_says "is not to be released" "$case"
never_says "$free" "$case"

# A run that asked one session and moved none says nothing of a
# release either: its end is reached with no session to say it of.
case="a run whose one session refused"
fresh
one=$(session skiff kestrel Q-ONE)
listing "$one"
touch "$WORK/carry-refused.Q-ONE"
run --all
ends 0 "$case"
says "passes over skiff: its carry was refused, and nothing moved" "$case"
never_says "is not to be released" "$case"
never_says "$free" "$case"

# A file of what stayed with no place for one session's rows, 65 at
# the most of 4096, asks no session more: the run ends 69, the session
# is said left, and nothing is given or asked.
case="a file of what stayed that is full"
full() {
	fresh
	one=$(session skiff kestrel Q-ONE)
	listing "$one"
	mkdir -p "$WORK/state"
	jq -nr --argjson rows "$1" 'range($rows) | "2026-01-02T03:04:05Z\tkestrel\told\tQ\tp\(.)\tw"' \
		>"$kept"
	run --all
}
full 4032
ends 69 "$case"
closes "stops asking: $kept holds 4032 rows, 4096 at the most: cut from it the rows that ended" \
	"$case"
closes "left: skiff (Q-ONE): not asked, what stays of its scratch couldn't be kept" "$case"
asked_nothing "$case"
rows=$(wc -l <"$kept")
((rows == 4032)) || fail "$case: the file holds $rows rows, not the 4032 it had"

# One row fewer leaves a place for all a session may add.
case="a file of what stayed one row short of full"
full 4031
ends 0 "$case"
says "moved skiff to osprey in" "$case"
rows=$(wc -l <"$kept")
((rows == 4032)) || fail "$case: the file holds $rows rows, not 4032"

echo "empties-a-machine-keeps: every case held"
