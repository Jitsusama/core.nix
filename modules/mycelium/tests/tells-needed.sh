#!/usr/bin/env bash
# Holds tells/needed.sh to the record its two readers take from it: the
# whole line, the count and the cost alone for an hour's own line to end
# with, a notice's words with no dollars in them, and whether more were
# up than the work needed; a stretch too short to judge by said as its
# own count, one with no paid machine up given none, and a fault printing
# no record at all; and, where the readings say what the machines a
# verdict is said of carried, both sides of the count said of those
# machines alone and by the verdict's sums: fewer than needed by what
# asked for one more, more than needed by every run held beside what
# they had taken, both said and neither judged between the two, the
# machines that take no work said apart, and a run held a quarter of an
# hour named. So machines that refuse work aren't said as ones the work
# didn't need, nor are machines that stood beside runs nobody could
# place. What the need is worked out from, case by case, is held
# through the telling that reads it (tests/tells-unneeded.sh).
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

# Thirty-six paid machines up, twenty-three of them of 96 cores weighed
# by the readings' verdicts. At their most they had 961 cores taken with
# no run asking for one more, which fill twenty-one at half of 96,
# twenty-three with the two beside; with the 459 cores of runs held
# unplaced beside what they had taken then, 1,420 fill thirty,
# thirty-two with the two beside. Twenty-three up is between the two:
# both are said, neither is judged, the run held thirty-two minutes is
# named and the thirteen that take no work are said apart.
jq -c '.mean.ready = 36 | .mean.measured = 36 | .mean.cores = 3368 | .busiest.cores = 3368
	| .busiest.cores_busy = 1336
	| .needed = { at: "2026-12-15T03:10:05Z", cores: 1420, unplaced: 459 }
	| .weighed = { readings: 118, machines: 23, saying: 23, cores: 2208,
		asked: { at: "2026-12-15T03:25:59Z", cores: 961, unplaced: 0 },
		waited: { at: "2026-12-15T03:10:05Z", seconds: 1922, cores: 588 } }' \
	"$work/many" >"$work/weighed"
cp "$work/weighed" "$work/says"
record=$("$says" "$work/mycelium" home) || fail "two hours of machines weighed failed"
between='23 machines that take work were up and the work needed 23, or 32 counting every'
between+=' run that waited (no more than needed), with runs waiting as long as 32 minutes'
between+=' (03:10Z); 13 more are up that take no work'
got=$(jq -r '"\(.more) \(.needs)"' <<<"$record")
[ "$got" = "false over the last 2 hours $between" ] || fail "between the two it read: $got"
worked=' · over the last 2 hours, 118 readings, at its most (03:25Z) the work took 961 of'
worked+=' their 2208 cores, and 1420 (03:10Z) counting every run that waited, and there were'
worked+=' 118 sessions on average; 2 of the 23 are kept spare'
got=$(jq -r '.line' <<<"$record")
[ "$got" = "home · $between$worked" ] || fail "the line between the two read: $got"

# Three more of them up than every run held would fill is more than
# needed, by the machines that take work alone: the notice names them
# so, and one that takes no work is said as one.
jq -c '.weighed.machines = 35 | .weighed.saying = 35 | .weighed.cores = 3360' \
	"$work/weighed" >"$work/says"
record=$("$says" "$work/mycelium" home) || fail "more of those that take work failed"
got=$(jq -r '"\(.more) \(.title) | \(.needs)"' <<<"$record")
want='true 3 machines that take work more than the work needs | over the last 2 hours'
want+=' 35 machines that take work were up and the work needed 32 (3 more than needed), with'
want+=' runs waiting as long as 32 minutes (03:10Z); 1 more is up that takes no work'
[ "$got" = "$want" ] || fail "three past every run held read: $got"

# Runs held a quarter of an hour on a list short of a machine ask for
# one more beside what was taken: 1,318 cores, 552 of them such runs,
# fill twenty-eight, thirty with the two beside, and twenty-three up is
# seven fewer than needed. With as many up as paid, none is said apart.
jq -c '.mean.ready = 23 | .needed = { at: "2026-12-15T03:32:33Z", cores: 1318, unplaced: 552 }
	| .weighed.asked = { at: "2026-12-15T03:32:33Z", cores: 1318, unplaced: 552 }
	| .weighed.waited = { at: "2026-12-15T03:32:33Z", seconds: 905, cores: 552 }' \
	"$work/weighed" >"$work/says"
record=$("$says" "$work/mycelium" home) || fail "runs asking for one more failed"
fewer='23 machines that take work were up and the work needed 30 (7 fewer than needed),'
fewer+=' with runs waiting as long as 15 minutes (03:32Z)'
got=$(jq -r '"\(.more) \(.needs)"' <<<"$record")
[ "$got" = "false over the last 2 hours $fewer" ] || fail "fewer than needed read: $got"
asked='at its most (03:32Z) the work took 1318 of their 2208 cores, 552 of them runs that had'
asked+=' waited a quarter of an hour or more, and there were 118 sessions'
got=$(jq -r '.line' <<<"$record")
[[ "$got" == "home · $fewer · over the last 2 hours, 118 readings, $asked"* ]] ||
	fail "the line fewer than needed read: $got"

# One of those weighed that didn't say its figures is counted as needed
# and said so; a wait under a quarter of an hour, or said as no number,
# is not named; and what every run held came to, said as no number or
# as less than what asked, is passed over, leaving the one count.
jq -c '.weighed.machines = 24 | .needed = null' "$work/weighed" >"$work/says"
record=$("$says" "$work/mycelium" home) || fail "one that didn't say its figures failed"
got=$(jq -r '.line' <<<"$record")
[[ "$got" == "home · 24 machines that take work were up and the work needed 24 (no more"* ]] ||
	fail "one that didn't say its figures read: $got"
[[ "$got" == *"2 of the 24 are kept spare, with 1 that said no cores counted as needed" ]] ||
	fail "one that didn't say its figures wasn't said: $got"
for waited in '{ at: "2026-12-15T03:10:05Z", seconds: 899, cores: 588 }' \
	'{ at: "2026-12-15T03:10:05Z", seconds: "1922" }' '1922' 'null'; do
	for whole in '{ at: "2026-12-15T03:10:05Z", cores: 960, unplaced: 0 }' \
		'{ cores: "1420" }' '1420' 'null'; do
		jq -c ".weighed.waited = $waited | .needed = $whole" "$work/weighed" >"$work/says"
		record=$("$says" "$work/mycelium" home) || fail "a wait said as $waited failed"
		got=$(jq -r '.needs' <<<"$record")
		want='over the last 2 hours 23 machines that take work were up and the work needed 23'
		want+=' (no more than needed); 13 more are up that take no work'
		[ "$got" = "$want" ] || fail "a wait said as $waited beside $whole read: $got"
	done
done

# What the machines weighed carried, said in no shape known or of fewer
# than half the stretch's minutes, is passed over whole: each reads as
# the readings of a build that doesn't say it do, every paid machine
# counted by the busiest minute.
for weighed in '.weighed.readings = 59' '.weighed.saying = 0' '.weighed.cores = "2208"' \
	'.weighed.asked = 961' '.weighed.asked.cores = null' '.weighed.machines = null' \
	'.weighed = [23, 2208]' '.weighed = null'; do
	jq -c "$weighed" "$work/weighed" >"$work/says"
	record=$("$says" "$work/mycelium" home) || fail "machines weighed said as $weighed failed"
	got=$(jq -r '.needs' <<<"$record")
	want='over the last 2 hours 36 paid machines were up and the work needed 31 (5 more than needed)'
	[ "$got" = "$want" ] || fail "machines weighed said as $weighed read: $got"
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
