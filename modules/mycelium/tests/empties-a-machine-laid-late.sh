#!/usr/bin/env bash
# Holds empties/a-machine.sh to what it makes, as a run starts, of a
# scratch a session's own pi laid after the session came on without
# it: the row it kept of that scratch whole, or of its archive, is
# ended by a row it appends, of whatever machine the row says was
# left, once the arrival's file of the session where it stands says
# the scratch is laid and when it was laid late; a row is ended once,
# a dry run ends none and says which it would, a file that is full
# takes no row more, and a whole scratch whose late laying left a
# path that may be needed stays kept. A row stands, and nothing is
# said of it, on any other word: no time of a late laying or one
# that reads as none, a scratch not laid, a laying older than the
# row or yet to come, an arrival later than the row or not whole, no
# file, a session the list doesn't hold or holds twice, another
# session's archive, a file an arrival names, a quest that is no
# plain name, and a row a later row ended. The row of a session's
# whole log, the file its arrival named among what stayed, is
# ended the same way once the arrival says that log was laid where
# the session landed, and stands on any other word: no time of its
# laying or one that reads as none, another log's name or none, a
# laying older than the row, an arrival later than the row or not
# whole, and a scratch's late laying alone. What it keeps as a carry
# is read back is held in empties-a-machine-keeps.sh.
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

# A row left as it was: the run ends 0, the file holds what it held,
# and nothing is said of a row.
stands() {
	ends 0 "$1"
	cmp -s "$kept" "$WORK/kept.before" || fail "$1: the file of what stayed was changed"
	never_says "the row of" "$1"
}

# Runs with the file as it is, kept aside to hold it to.
asked_again() {
	cp "$kept" "$WORK/kept.before"
	run --all
}

# The row of skiff's whole scratch stands, its arrival says SCRATCH
# with a filter laid over the rest, and a run is asked.
left() {
	stood
	row kestrel "all of it" "stayed: its scratch wasn't laid on osprey"
	arrives "$1" "${2:-.}"
	asked_again
}

# A scratch said laid with no word of when it was laid late is the
# arrival's own first word, which the row was kept in spite of.
case="a scratch said laid with no time of a late laying"
left "$whole" 'del(.scratchLate)'
stands "$case"

# A late laying is a time in UTC, to the second or finer: any other
# word of it is none.
for word in '"soon"' 1765920000 true '"2026-12-16 21:00:00"' '"2026-13-45T25:61:61Z"'; do
	case="a late laying said as $word"
	left "$whole" ".scratchLate = $word"
	stands "$case"
done

# A time of a late laying beside a scratch that isn't laid ends
# nothing.
case="a late laying of a scratch not laid"
left '{"laid": false, "files": 0, "bytes": 0}'
stands "$case"

# A laying over a minute older than the row is one the row was kept
# in spite of, as of a carry before the one the row is of.
case="a laying older than the row"
early=$(stamp '7200 seconds ago')
left "$whole" ".scratchLate = \"$early\""
stands "$case"

# A laying over a minute yet to come is no laying.
case="a laying yet to come"
ahead=$(stamp '3600 seconds')
left "$whole" ".scratchLate = \"$ahead\""
stands "$case"

# An arrival over a minute later than the row is a later carry's: it
# says nothing of what the row's carry left on the machine.
case="an arrival later than the row"
after=$(stamp '1800 seconds ago')
since=$(stamp '600 seconds ago')
left "$whole" ".at = \"$after\" | .scratchLate = \"$since\""
stands "$case"

# An arrival that didn't come whole ends nothing, whatever it says
# of a scratch.
case="an arrival that isn't whole"
left "$whole" '.whole = false'
stands "$case"

# No arrival's file is no word.
case="no arrival's file"
stood
row kestrel "all of it" "stayed: its scratch wasn't laid on osprey"
asked_again
stands "$case"

# A session the list doesn't hold has no machine to read its
# arrival from.
case="a session the list doesn't hold"
stood
listing
row kestrel "all of it" "stayed: its scratch wasn't laid on osprey"
arrives "$whole"
asked_again
stands "$case"

# Two sessions of one address and quest are read as neither.
case="two sessions of one address"
stood
one=$(session skiff osprey Q-ONE)
two=$(session skiff osprey Q-ONE '{"id": "id-other"}')
listing "$one" "$two"
row kestrel "all of it" "stayed: its scratch wasn't laid on osprey"
arrives "$whole"
asked_again
stands "$case"

# An archive is ended only by the arrival of the session it is of.
case="another session's archive"
stood
row kestrel id-other.scratch.tar "stayed: the archive wasn't there yet"
arrives "$whole"
asked_again
stands "$case"

# The row of a file an arrival named is never ended here: only who
# lays that file elsewhere, or says it isn't needed, ends it.
case="a row of a named file"
stood
row kestrel big.bin "stayed: it is past 64 MiB"
arrives "$whole"
asked_again
stands "$case"

# A quest that is no plain name is read as no folder: its arrival,
# laid where such a name would lead, is never read.
case="a quest that is no plain name"
fresh
one=$(session skiff osprey ..)
listing "$one"
mkdir -p "$WORK/state" "$WORK/arrivals" "$WORK/outbox.from-osprey"
printf '%s\tkestrel\tskiff\t..\tall of it\tstayed: not laid\n' "$at" >"$kept"
jq -nc --arg at "$arrived" --arg late "$late" --argjson scratch "$whole" \
	'{$at, whole: true, scratchLate: $late, $scratch}' \
	>"$WORK/outbox.from-osprey/id-skiff.arrival.json"
asked_again
stands "$case"

# A row a later row ended is ended no second time.
case="a row a later row ended"
stood
row kestrel "all of it" "stayed: its scratch wasn't laid on osprey"
row kestrel "all of it" "not needed: said by its holder"
arrives "$whole"
asked_again
stands "$case"

# The file a session's whole log follows it in, as its arrival
# names it among what stayed until it is laid.
log=2026-11-07_id-skiff.jsonl.parent.gz
owed="stayed: the session's whole log, no part of its scratch"

# Skiff's arrival on osprey says it came whole when `arrived` says,
# that the log FILE follows it and was laid when `late` says; then
# whatever filter is laid over that.
log_arrives() {
	jq -nc --arg at "$arrived" --arg laid "$late" --arg file "$1" --argjson scratch "$whole" \
		"{at: \$at, whole: true, scratch: \$scratch, parentLaid: \$laid,
			parent: {file: \$file, bytes: 9, place: \"/store/skiff.jsonl.parent\"}} | ${2:-.}" \
		>"$WORK/arrivals/Q-ONE/outbox.from-osprey/id-skiff.arrival.json"
}

# The why of a row that ends one of a log, as it is to be written.
by_log="laid: beside its session's file on osprey at $late"

# The row of a session's whole log is ended once its arrival says
# the log was laid where it landed, and no second time; one that
# crossed as it was, not gzipped, the same.
for name in "$log" "${log%.gz}"; do
	case="a whole log laid since, as $name"
	stood
	row kestrel "$name" "$owed"
	log_arrives "$name"
	run --all
	ends 0 "$case"
	holds 2 "$case"
	last_row "kestrel${tab}skiff${tab}Q-ONE${tab}$name${tab}$by_log" "$case"
	closes "ends the row of skiff's whole log that stayed on kestrel ($name): its arrival \
on osprey says it was laid there at $late" "$case"
	run --all
	ends 0 "$case, asked again"
	holds 2 "$case, asked again"
	never_says "ends the row" "$case, asked again"
done

# A dry run ends no such row, and says which it would.
case="a dry run over a whole log's row"
stood
row kestrel "$log" "$owed"
log_arrives "$log"
run --all --dry
ends 0 "$case"
holds 1 "$case"
closes "would end the row of skiff's whole log that stayed on kestrel ($log): its arrival \
on osprey says it was laid there at $late" "$case"

# The row of skiff's whole log stands, its arrival says that log
# laid with a filter laid over the word, and a run is asked.
log_left() {
	stood
	row kestrel "$log" "$owed"
	log_arrives "$log" "$1"
	asked_again
}

# An arrival that names the log and no time it was laid is its
# first word, which the row was kept on.
case="a whole log not said laid"
log_left 'del(.parentLaid)'
stands "$case"

# A laying is a time in UTC: any other word of it is none.
for word in true '"soon"' 1765920000; do
	case="a whole log said laid as $word"
	log_left ".parentLaid = $word"
	stands "$case"
done

# The log an arrival says laid is the one it names: another's name,
# or none, ends no row.
case="an arrival that names another log"
log_left '.parent.file = "2026-11-07_id-other.jsonl.parent.gz"'
stands "$case"
case="an arrival that names no log"
log_left 'del(.parent)'
stands "$case"

# A laying over a minute older than the row is an earlier carry's.
case="a whole log laid before the row"
log_left ".parentLaid = \"$early\""
stands "$case"

# An arrival over a minute later than the row is a later carry's,
# so the time a session arrived stays its own in a word said again.
case="a whole log said laid by an arrival later than the row"
log_left ".at = \"$after\" | .parentLaid = \"$since\""
stands "$case"

case="a whole log said laid by an arrival that isn't whole"
log_left '.whole = false'
stands "$case"

# A scratch laid late says nothing of a log.
case="a whole log's row and a scratch laid late"
stood
row kestrel "$log" "$owed"
arrives "$whole"
asked_again
stands "$case"

echo "empties-a-machine-laid-late: every case held"
