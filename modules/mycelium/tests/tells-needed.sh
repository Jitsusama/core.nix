#!/usr/bin/env bash
# Holds tells/needed.sh to the record its two readers take from it: the
# whole line, the count and the cost alone for an hour's own line to end
# with, a notice's words with no dollars in them, and whether more were
# up than the work needed; a stretch too short to judge by said as its
# own count, one with no paid machine up given none, and a fault printing
# no record at all; and, where the readings say the most the work took
# and held waiting together, the need worked out from that, runs that
# waited for a machine among it, so machines that stood half idle beside
# runs nobody could place aren't said as more than the work needed. What
# the need is worked out from, case by case, is
# held through the telling that reads it (tests/tells-unneeded.sh).
#
# Usage: tests/tells-needed.sh SAYS-NEEDED
#
# The mycelium here is a stand-in that says what the file beside it
# holds, and keeps each call's words.
set -euo pipefail

says=$1
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
export XDG_RUNTIME_DIR="$work/run"
rent="$XDG_RUNTIME_DIR/spend-watch/collection.json"
mkdir -p "${rent%/*}"

fail() {
	echo "tells-needed: $*" >&2
	exit 1
}

cat >"$work/mycelium" <<EOF
#!$BASH
echo "\$#: \$*" >>"$work/calls"
cat "$work/says"
EOF
chmod +x "$work/mycelium"

# Two hours of fifty-one machines of 96 cores, whose busiest minute's 432
# busy cores fill nine at half of 96 and whose 118 sessions fill three:
# eleven needed with the two beside, forty more than that; the newest
# reading a minute old.
newest=$(date -u -d '-1 minute' +%FT%TZ)
jq -cn --arg to "$newest" '{
	measures: "paid-1", hours: 2, readings: 118,
	from: "2026-12-15T02:17:03Z", to: $to,
	mean: { machines: 102, ready: 51, stopped: 51, measured: 51,
		cores: 4896, cores_busy: 216, holding: 51, sessions: 118 },
	used: 0.1,
	busiest: { at: "2026-12-15T03:41:07Z", cores: 4896, cores_busy: 432 }
}' >"$work/many"

count='51 paid machines were up and the work needed 11 (40 more than needed)'
over=' · over the last 2 hours, 118 readings, the busiest minute (03:41Z) had 432 of 4896'
over+=' cores busy and there were 118 sessions on average; 2 of the 11 are kept spare'

# More than needed, with no rent kept: the line whole, the count for an
# hour's line, the notice's words, and that it is more.
cp "$work/many" "$work/says"
record=$("$says" "$work/mycelium" home) || fail "two hours with more than needed failed"
read_as=$(cat "$work/calls")
[ "$read_as" = "7: --realm home balance --hours 2 -o json" ] ||
	fail "the hours weren't read as asked: $read_as"
got=$(jq -r '.more' <<<"$record")
[ "$got" = true ] || fail "forty past the need read as more: $got"
got=$(jq -r '.line' <<<"$record")
[ "$got" = "home · $count$over" ] || fail "the line read: $got"
got=$(jq -r '.needs' <<<"$record")
[ "$got" = "over the last 2 hours $count" ] || fail "the count for an hour's line read: $got"
got=$(jq -r '.shown' <<<"$record")
[ "$got" = "home · $count$over" ] || fail "the notice's words read: $got"
got=$(jq -r '.title' <<<"$record")
[ "$got" = "40 paid machines more than the work needs" ] || fail "the notice's title read: $got"

# With a rent seen inside the hour the line and the count say it, to the
# cent, and the notice's words don't.
seen=$(date -u -d '-10 minutes' +%FT%TZ)
echo "{\"rent\":{\"rate\":153.36,\"seen\":\"$seen\"}}" >"$rent"
record=$("$says" "$work/mycelium" home) || fail "two hours with rent failed"
costs="; all that is rented costs \$153.36 an hour, \$3680.64 a day"
got=$(jq -r '.needs' <<<"$record")
[ "$got" = "over the last 2 hours $count$costs" ] || fail "the count with rent read: $got"
got=$(jq -r '.line' <<<"$record")
[ "$got" = "home · $count$costs$over" ] || fail "the line with rent read: $got"
got=$(jq -r '.shown' <<<"$record")
[[ "$got" != *rented* ]] || fail "the notice's words said the rent: $got"
rm -f "$rent"

# Two past the need is no more than needed, and the count says so.
jq -c '.mean.ready = 13 | .mean.measured = 13 | .mean.cores = 1248
	| .busiest.cores = 1248' "$work/many" >"$work/says"
record=$("$says" "$work/mycelium" home) || fail "two past the need failed"
got=$(jq -r '"\(.more) \(.needs)"' <<<"$record")
want='false over the last 2 hours 13 paid machines were up and the work needed 11 (no more than needed)'
[ "$got" = "$want" ] || fail "two past the need read: $got"

# Where the readings say the most the work took and held waiting at one
# reading, the need is worked out from that: 1,318 cores, 552 of them
# runs waiting to be placed, fill twenty-eight at half of 96, thirty
# with the two beside, where the busiest minute's 432 busy cores read as
# eleven. The line says the cores and how many of them waited.
jq -c '.mean.ready = 22 | .mean.measured = 22 | .mean.cores = 2112 | .busiest.cores = 2112
	| .needed = { at: "2026-12-15T03:32:33Z", cores: 1318, unplaced: 552 }' \
	"$work/many" >"$work/says"
record=$("$says" "$work/mycelium" home) || fail "two hours with runs waiting failed"
got=$(jq -r '"\(.more) \(.needs)"' <<<"$record")
want='false over the last 2 hours 22 paid machines were up and the work needed 30 (no more than needed)'
[ "$got" = "$want" ] || fail "runs waiting for a machine read: $got"
got=$(jq -r '.line' <<<"$record")
waited=' · over the last 2 hours, 118 readings, at its most (03:32Z) the work took 1318 cores,'
waited+=' 552 of them runs waiting for want of a machine, and there were 118 sessions on'
waited+=' average; 2 of the 30 are kept spare'
[ "$got" = "home · ${want#false over the last 2 hours }$waited" ] ||
	fail "the line with runs waiting read: $got"

# With none of it waiting the line says the cores alone, and a time kept
# as no time is left out with whatever it held.
jq -c '.needed = { at: "<b>no time</b>", cores: 1318, unplaced: 0 }' "$work/says" >"$work/none"
cp "$work/none" "$work/says"
record=$("$says" "$work/mycelium" home) || fail "two hours with none waiting failed"
got=$(jq -r '.line' <<<"$record")
alone='118 readings, at its most the work took 1318 cores, and there were 118 sessions'
[[ "$got" == *"needed 30 (no more than needed) · over the last 2 hours, $alone"* ]] ||
	fail "the line with none waiting read: $got"

# The most taken is never read as less than the busiest minute's busy
# cores, and a word of it in no shape known is passed over: each reads
# as the readings of a build that doesn't say it do.
for most in '{ at: "2026-12-15T03:32:33Z", cores: 400, unplaced: 0 }' \
	'{ at: "2026-12-15T03:32:33Z", cores: "1318", unplaced: 552 }' \
	'{ at: "2026-12-15T03:32:33Z", cores: -5 }' '1318' 'null' '[1318, 552]'; do
	jq -c ".needed = $most" "$work/many" >"$work/says"
	record=$("$says" "$work/mycelium" home) || fail "the most taken said as $most failed"
	got=$(jq -r '.line' <<<"$record")
	[ "$got" = "home · $count$over" ] || fail "the most taken said as $most read: $got"
done

# Cores waiting said as no number, or as more than were taken, are said
# as none waiting rather than guessed at; the need stands by the cores.
for waiting in '"552"' '2000' '-1' 'null'; do
	jq -c ".needed.unplaced = $waiting" "$work/none" >"$work/says"
	record=$("$says" "$work/mycelium" home) || fail "cores waiting said as $waiting failed"
	got=$(jq -r '.line' <<<"$record")
	[[ "$got" == *"needed 30 (no more than needed) · over the last 2 hours, $alone"* ]] ||
		fail "cores waiting said as $waiting read: $got"
done

# Too few readings to judge by are said as the count, and are no more.
jq -c '.readings = 59' "$work/many" >"$work/says"
record=$("$says" "$work/mycelium" home) || fail "a machine not long up failed"
got=$(jq -r '"\(.more) \(.needs)"' <<<"$record")
want="false only 59 of the last 2 hours' minutes were read, too few to say how many machines the work needed"
[ "$got" = "$want" ] || fail "a machine not long up read: $got"
got=$(jq -r '.line' <<<"$record")
[ "$got" = "home · ${want#false }" ] || fail "a machine not long up's line read: $got"

# With no paid machine up there is no count to end an hour's line with.
jq -c '.mean.ready = 0 | .mean.measured = 0 | .mean.cores = 0' "$work/many" >"$work/says"
record=$("$says" "$work/mycelium" home) || fail "a realm with no paid machine up failed"
got=$(jq -r '"\(.more) \(.needs)"' <<<"$record")
[ "$got" = "false null" ] || fail "a realm with no paid machine up read: $got"

# A fault prints no record and says why: readings that stopped, machines
# that said no cores and a read that says nothing.
long_since=$(date -u -d '-11 minutes' +%FT%TZ)
jq -c --arg to "$long_since" '.to = $to' "$work/many" >"$work/stopped"
jq -c '.mean.measured = 0' "$work/many" >"$work/coreless"
: >"$work/nothing"
for case in "stopped|more than 10 minutes old" "coreless|said its cores" "nothing|said nothing"; do
	cp "$work/${case%|*}" "$work/says"
	if "$says" "$work/mycelium" home >"$work/out" 2>"$work/why"; then
		fail "a stretch that ${case##*|} didn't fail"
	fi
	grep -qF "${case##*|}" "$work/why" || fail "nothing said ${case##*|}"
	[ ! -s "$work/out" ] || fail "a stretch nothing judged printed a record"
done

# Asked with fewer words than a program and a realm it ends 64, having
# read nothing.
rm -f "$work/calls"
asked=("$work/mycelium" home)
for words in 0 1; do
	ended=0
	"$says" "${asked[@]:0:words}" 2>"$work/why" || ended=$?
	[ "$ended" -eq 64 ] || fail "asked with $words words it ended $ended, not 64"
	grep -q 'MYCELIUM REALM' "$work/why" || fail "asked with $words words it didn't say its usage"
	[ ! -e "$work/calls" ] || fail "asked with $words words it still ran mycelium"
done
