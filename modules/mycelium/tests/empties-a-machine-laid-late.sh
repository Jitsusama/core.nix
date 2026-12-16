#!/usr/bin/env bash
# Holds empties/a-machine.sh to what it makes, as a run starts, of a
# scratch a session's own pi laid after the session came on without
# it: the row it kept of that scratch whole, or of its archive, is
# ended by a row it appends, of whatever machine the row says was
# left, once the arrival's file of the session where it stands says
# the scratch is laid and when it was laid late; a row is ended once,
# a dry run ends none and says which it would, a file that is full
# takes no row more, and a whole scratch whose late laying left a
# path that may be needed stays kept. What it keeps as a carry is
# read back is held in empties-a-machine-keeps.sh.
#
# Usage: tests/empties-a-machine-laid-late.sh EMPTIES [NODE [KIT]]
#
# NODE and KIT are as empties-a-machine-asks.sh takes them.
set -euo pipefail

# The kit may be handed in by its store path; shellcheck reads it from here.
# shellcheck source=SCRIPTDIR/empties-a-machine-kit.sh
. "${3:-$(dirname "$0")/empties-a-machine-kit.sh}" "$1" \
	"${2:-$(dirname "$0")/a-node-an-emptying-asks.sh}"

kept="$WORK/state/stayed-needed.tsv"
tab=$'\t'
# When the row was kept, an hour ago; when the session had arrived,
# half a minute before that; and when its pi laid the scratch, ten
# minutes after, those two with a part of a second as a harness
# writes them.
stamp() {
	date -u -d "$1" +%Y-%m-%dT%H:%M:%SZ
}
at=$(stamp '3600 seconds ago')
arrived=$(stamp '3630 seconds ago')
arrived=${arrived%Z}.250Z
late=$(stamp '3000 seconds ago')
late=${late%Z}.417Z
# What an arrival says of a scratch laid with nothing left behind.
whole='{"laid": true, "files": 3, "bytes": 9, "stayedNeeded": 0}'

# Skiff stands on osprey, moved there from kestrel, and nothing is
# kept yet of what stayed.
stood() {
	fresh
	one=$(session skiff osprey Q-ONE)
	listing "$one"
	mkdir -p "$WORK/state" "$WORK/arrivals/Q-ONE/outbox.from-osprey"
	: >"$kept"
}

# A row kept of skiff's scratch: the machine left, the PATH and WHY,
# kept when `at` says, or at a time said after them.
row() {
	printf '%s\t%s\tskiff\tQ-ONE\t%s\t%s\n' "${4:-$at}" "$1" "$2" "$3" >>"$kept"
}

# Skiff's arrival on osprey says it came whole when `arrived` says,
# that its scratch was laid late when `late` says, and SCRATCH of
# that scratch; then whatever filter is laid over that.
arrives() {
	jq -nc --arg at "$arrived" --arg late "$late" --argjson scratch "$1" \
		"{at: \$at, whole: true, scratchLate: \$late, scratch: \$scratch} | ${2:-.}" \
		>"$WORK/arrivals/Q-ONE/outbox.from-osprey/id-skiff.arrival.json"
}

# The file holds as many rows.
holds() {
	local rows
	rows=$(wc -l <"$kept")
	((rows == $1)) || fail "$2: the file holds $rows rows, not $1"
}

# Its last row, less when it was written, is this, and was written
# at a time.
last_row() {
	local last
	last=$(tail -n 1 "$kept")
	[[ "${last#*"$tab"}" == "$1" ]] ||
		fail "$2: its last row is «${last#*"$tab"}», not «$1»"
	[[ "${last%%"$tab"*}" =~ ^[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9:]{8}Z$ ]] ||
		fail "$2: its last row opens «${last%%"$tab"*}», which is no time"
}

# The why of a row that ends one, as it is to be written.
by_pi="laid: by the session's pi at $late"

# A scratch kept whole is ended once its arrival says it was laid
# late, and a run after that ends it no second time.
case="a whole scratch its pi laid late"
stood
row kestrel "all of it" "stayed: its scratch wasn't laid on osprey"
arrives "$whole"
run --all
ends 0 "$case"
holds 2 "$case"
last_row "kestrel${tab}skiff${tab}Q-ONE${tab}all of it${tab}$by_pi" "$case"
closes "ends the row of skiff's scratch that stayed on kestrel (all of it): its arrival on \
osprey says the session's pi laid it at $late" "$case"
run --all
ends 0 "$case, asked again"
holds 2 "$case, asked again"
never_says "ends the row" "$case, asked again"

# The row of its archive is ended, whatever else its arrival says
# stayed, and the row of a file it names stands.
case="an archive its pi laid late"
stood
row kestrel id-skiff.scratch.tar "stayed: the archive wasn't there yet"
row kestrel big.bin "stayed: it is past 64 MiB"
arrives '{"laid": true, "files": 3, "bytes": 9, "stayedNeeded": 1,
	"stayed": [{"path": "big.bin", "why": "it is past 64 MiB"}]}'
run --all
ends 0 "$case"
holds 3 "$case"
last_row "kestrel${tab}skiff${tab}Q-ONE${tab}id-skiff.scratch.tar${tab}$by_pi" "$case"
closes "ends the row of skiff's scratch that stayed on kestrel (id-skiff.scratch.tar): its \
arrival on osprey says the session's pi laid it at $late" "$case"
never_says "(big.bin)" "$case"

# A row is ended whatever machine it says was left: the run that
# empties one machine reads the rows of every other too.
case="a row of a machine this run doesn't empty"
stood
row heron "all of it" "not told: its arrival's file says nothing of it"
arrives "$whole"
run --all
ends 0 "$case"
holds 2 "$case"
last_row "heron${tab}skiff${tab}Q-ONE${tab}all of it${tab}$by_pi" "$case"

# A dry run ends no row, and says which it would.
case="a dry run"
stood
row kestrel "all of it" "stayed: its scratch wasn't laid on osprey"
arrives "$whole"
run --all --dry
ends 0 "$case"
holds 1 "$case"
closes "would end the row of skiff's scratch that stayed on kestrel (all of it): its arrival \
on osprey says the session's pi laid it at $late" "$case"

# A whole scratch whose late laying left a path that may be needed
# stays kept: nothing here keeps that path in the row's place.
case="a late laying that left a path"
stood
row kestrel "all of it" "stayed: its scratch wasn't laid on osprey"
arrives '{"laid": true, "files": 3, "bytes": 9, "stayedNeeded": 2,
	"stayed": [{"path": "big.bin", "why": "it is past 64 MiB"}]}'
run --all
ends 0 "$case"
holds 1 "$case"
closes "leaves the row of skiff's scratch that stayed on kestrel (all of it): its arrival on \
osprey says the session's pi laid it at $late, and that 2 paths that may be needed stayed" \
	"$case"

# A file that is full takes no row more, one that ends a row among
# them: it is said once, and the rows that ended are cut by hand.
case="a file of what stayed that is full"
stood
jq -nr 'range(4095) | "2026-01-02T03:04:05Z\tkestrel\told\tQ\tp\(.)\tw"' >"$kept"
row kestrel "all of it" "stayed: its scratch wasn't laid on osprey"
arrives "$whole"
run --all
ends 0 "$case"
holds 4096 "$case"
closes "ends no row: $kept holds 4096 rows, 4096 at the most: cut from it the rows that ended" \
	"$case"

echo "empties-a-machine-laid-late: every case held"
