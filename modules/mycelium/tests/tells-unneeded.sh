#!/usr/bin/env bash
# Holds tells/unneeded.sh to what its unit needs of it: the machines the
# work needed worked out from two hours' readings, a machine that said no
# cores counted as needed, and printed with those that were up; the line
# sent, and a notice with no dollars shown, only where more than two past
# the need were up by the whole numbers said, each once and again a day
# on, and each kept as done by itself; the rent said only where
# spend-watch says a rate seen inside the hour, and as the least where it
# leaves something out; a machine not long up, and a realm with none up,
# said and ended well; and a failure, telling nobody, where the readings
# stopped, say nothing or no cores, or the node or the notice failed.
#
# Usage: tests/tells-unneeded.sh TELLS-UNNEEDED
#
# The mycelium and the notify-send here are stand-ins that write each
# call's words, and what a send was given on standard input, to files
# the cases read.
set -euo pipefail

tells=$1
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
export XDG_STATE_HOME="$work/state" XDG_RUNTIME_DIR="$work/run"
told="$XDG_STATE_HOME/mycelium/told-unneeded"
noticed="$XDG_STATE_HOME/mycelium/shown-unneeded"
rent="$XDG_RUNTIME_DIR/spend-watch/collection.json"
mkdir -p "${rent%/*}" "${told%/*}"
# The words the unit gives it, and those of a realm whose name is markup.
asked=("$tells" "$work/mycelium" "$work/notify-send" home BALANCE peer.kelp01 quest.reef)
marked=("$tells" "$work/mycelium" "$work/notify-send" 'a<b&c' BALANCE peer.kelp01)

fail() {
	echo "tells-unneeded: $*" >&2
	exit 1
}

sent_well='{"Ok":{"Sent":{"id":"0a1b2c3d"}}}'
refused='{"Refused":{"code":"flow","why":"no flow reaches that realm"}}'
now=$(date +%s)
newest=$(date -u -d '-1 minute' +%FT%TZ)

# Two hours of READY machines of 96 cores each, BUSY cores busy at the
# busiest minute and SESSIONS sessions, over READINGS readings, the
# newest a minute old.
stretch() {
	local ready=$1 busy=$2 sessions=$3 readings=${4:-118}
	jq -cn --argjson ready "$ready" --argjson busy "$busy" --arg to "$newest" \
		--argjson sessions "$sessions" --argjson readings "$readings" '{
		measures: "paid-1", hours: 2, readings: $readings,
		from: "2026-12-15T02:17:03Z", to: $to,
		mean: { machines: 102, ready: $ready, stopped: 51, measured: $ready,
			cores: ($ready * 96), cores_busy: ($busy / 2),
			holding: $ready, sessions: $sessions },
		used: 0.1,
		busiest: { at: "2026-12-15T03:41:07Z", cores: ($ready * 96), cores_busy: $busy }
	}'
}
# Fifty-one machines where the busiest minute's 512 cores fill nine at
# six tenths of 96 and 118 sessions fill three: eleven needed with the
# two beside, forty more than that. Then the same work on thirteen and on
# fourteen, and on fifty-one read 59 times and 60, saying no cores, and
# with the newest reading eleven minutes old.
many=$(stretch 51 512 118)
within=$(stretch 13 512 118)
past=$(stretch 14 512 118)
few=$(stretch 51 512 118 59)
enough=$(stretch 51 512 118 60)
coreless=$(jq -c '.mean.measured = 0' <<<"$many")
long_since=$(date -u -d '-11 minutes' +%FT%TZ)
stopped=$(jq -c --arg to "$long_since" '.to = $to' <<<"$many")

# A stand-in mycelium whose `balance` says $1 and ends ${3:-0}, and whose
# `send` answers ${2:-sent well}; and a notify-send that ends ${4:-0}.
# Each call is kept as how many words it had, then the words.
standin() {
	rm -f "$work"/calls "$work"/sent "$work"/shown
	printf '%s\n' "$1" >"$work/says"
	printf '%s\n' "${2:-$sent_well}" >"$work/answers"
	cat >"$work/mycelium" <<EOF
#!$BASH
echo "\$#: \$*" >>"$work/calls"
case \$3 in
balance)
	cat "$work/says"
	exit ${3:-0}
	;;
send)
	cat >"$work/sent"
	cat "$work/answers"
	;;
esac
EOF
	cat >"$work/notify-send" <<EOF
#!$BASH
printf '%s\n' "\$@" >"$work/shown"
exit ${4:-0}
EOF
	chmod +x "$work/mycelium" "$work/notify-send"
}

# More than needed is printed, sent whole and shown, and each kept as
# done.
rm -f "$rent"
standin "$many"
said=$("${asked[@]}") || fail "two hours with more than needed failed"
count='home · 51 paid machines were up and the work needed 11 (40 more than needed)'
over=' · over the last 2 hours, 118 readings, the busiest minute (03:41Z) had 512 of 4896'
over+=' cores busy and there were 118 sessions on average; 2 of the 11 are kept spare'
want="$count$over"
[ "$said" = "$want" ] || fail "the line read: $said"
read_as=$(sed -n 1p "$work/calls")
[ "$read_as" = "7: --realm home balance --hours 2 -o json" ] ||
	fail "the hours weren't read as asked: $read_as"
sent_as=$(sed -n 2p "$work/calls")
[ "$sent_as" = "11: --realm home send --from BALANCE --intent fyi --text - peer.kelp01 quest.reef" ] ||
	fail "the line wasn't sent as asked: $sent_as"
sent=$(cat "$work/sent")
[ "$sent" = "$want" ] || fail "what was sent isn't the line: $sent"
shown=$(paste -sd'|' "$work/shown")
[ "$shown" = "-a|Machines|-u|normal|--|40 paid machines more than the work needs|$want" ] ||
	fail "the notice read: $shown"
[ -s "$told" ] && [ -s "$noticed" ] || fail "a telling and a notice weren't each kept"

# The next hour says its line and tells nobody again, nor does the hour
# before a day is up; at the same hour the next day, a second early, it
# tells.
standin "$many"
said=$("${asked[@]}") || fail "an hour already told failed"
[ "$said" = "$want" ] || fail "an hour already told printed: $said"
[ ! -e "$work/sent" ] && [ ! -e "$work/shown" ] || fail "an hour already told was told again"
for kept in "$told" "$noticed"; do echo $((now - 82800)) >"$kept"; done
standin "$many"
"${asked[@]}" >/dev/null || fail "twenty-three hours on it failed"
[ ! -e "$work/sent" ] && [ ! -e "$work/shown" ] || fail "twenty-three hours on it was told again"
for kept in "$told" "$noticed"; do echo $((now - 86399)) >"$kept"; done
standin "$many"
"${asked[@]}" >/dev/null || fail "a day on it failed"
[ -e "$work/sent" ] && [ -e "$work/shown" ] || fail "a day on it wasn't told again"

# A telling kept with a nought at its head is read as base ten, never as
# an octal number an 8 would end the hour on; one ahead of the clock, or
# that is no number, is no telling.
for kept_as in 0000000089 $((now + 7200)) soon; do
	for kept in "$told" "$noticed"; do echo "$kept_as" >"$kept"; done
	standin "$many"
	"${asked[@]}" >/dev/null || fail "a telling kept as $kept_as failed"
	[ -e "$work/sent" ] && [ -e "$work/shown" ] || fail "a telling kept as $kept_as kept it quiet"
done

# A busiest minute kept as no time is left out, with whatever it held.
timeless=$(jq -c '.busiest.at = "<b>no time</b> at all"' <<<"$many")
standin "$timeless"
said=$("${asked[@]}") || fail "a busiest minute that is no time failed"
[[ "$said" == *"the busiest minute had 512 of 4896 cores busy"* ]] ||
	fail "a busiest minute that is no time read: $said"

# What the work fills is rounded up: 520 busy cores are a little over
# nine machines and fill ten, and 401 sessions at forty a machine fill
# eleven, each with the two beside.
busier=$(stretch 51 520 118)
standin "$busier"
said=$("${asked[@]}") || fail "a little over nine machines' cores failed"
[[ "$said" == *"the work needed 12 ("* ]] || fail "a little over nine machines' cores needed: $said"
crowded=$(stretch 51 96 401)
standin "$crowded"
said=$("${asked[@]}") || fail "many sessions failed"
[[ "$said" == *"the work needed 13 ("* ]] || fail "many sessions needed: $said"

# A machine that was up and said no cores is counted as needed: eleven
# of fifty-one unsaid make the need twenty-two, and the line says so.
unsaid=$(jq -c '.mean.measured = 40 | .mean.cores = 3840' <<<"$many")
standin "$unsaid"
said=$("${asked[@]}") || fail "machines that said no cores failed"
[[ "$said" == *"the work needed 22 (29 more than needed)"* ]] ||
	fail "machines that said no cores needed: $said"
[[ "$said" == *"are kept spare, with 11 that said no cores counted as needed" ]] ||
	fail "machines that said no cores weren't said: $said"

# Two past the need is still needed, and nothing is told; three past is
# told. What is judged is the whole number said: 13.4 up reads as 13 and
# is needed, 13.5 as 14 and is told as 3 more.
rm -f "$told" "$noticed"
for case in "$within|13" "$(jq -c '.mean.ready = 13.4 | .mean.measured = 13.4 | .mean.cores = 1286.4' <<<"$within")|13"; do
	standin "${case%|*}"
	said=$("${asked[@]}") || fail "two past the need failed"
	[[ "$said" == "home · ${case##*|} paid machines were up and the work needed 11 (no more than needed) · "* ]] ||
		fail "two past the need read: $said"
	[ ! -e "$work/sent" ] && [ ! -e "$work/shown" ] || fail "two past the need was told"
done
for case in "$past" "$(jq -c '.mean.ready = 13.5 | .mean.measured = 13.5 | .mean.cores = 1296' <<<"$within")"; do
	rm -f "$told" "$noticed"
	standin "$case"
	said=$("${asked[@]}") || fail "three past the need failed"
	[[ "$said" == "home · 14 paid machines were up and the work needed 11 (3 more than needed) · "* ]] ||
		fail "three past the need read: $said"
	[ -e "$work/sent" ] && [ -e "$work/shown" ] || fail "three past the need wasn't told"
done

# An hour that needed them all forgets no telling: a realm at the edge
# is told once a day, not each time it crosses.
standin "$within"
"${asked[@]}" >/dev/null || fail "an hour that needed them all failed"
[ -s "$told" ] && [ -s "$noticed" ] || fail "an hour that needed them all forgot the telling"

# The rent is said where spend-watch says a rate of a sample seen inside
# the hour, to the cent, and as the least where it leaves something out;
# the notice says the machines and no dollars. It is left out where the
# watch holds none, says it unread, says no rate for now or a rate of
# nought, says no time it was seen, one an hour past, as a watch that
# stopped leaves, or one ahead of the clock.
rm -f "$told" "$noticed"
seen=$(date -u -d '-10 minutes' +%FT%T.250Z)
stale=$(date -u -d '-2 hours' +%FT%TZ)
early=$(date -u -d '+1 hour' +%FT%TZ)
echo "{\"rent\":{\"rate\":153.36,\"seen\":\"$seen\",\"machines\":{}}}" >"$rent"
standin "$many"
said=$("${asked[@]}") || fail "an hour with rent failed"
[ "$said" = "$count; all that is rented costs \$153.36 an hour, \$3680.64 a day$over" ] ||
	fail "the rent read: $said"
grep -qF "costs \$153.36 an hour" "$work/sent" || fail "the rent wasn't sent"
shown=$(sed -n 7p "$work/shown")
[ "$shown" = "$want" ] || fail "the notice with rent read: $shown"
rm -f "$told" "$noticed"
echo "{\"rent\":{\"rate\":153.36,\"seen\":\"$seen\",\"unpriced\":true}}" >"$rent"
standin "$many"
said=$("${asked[@]}") || fail "an hour with a rent that leaves something out failed"
[[ "$said" == *"; all that is rented costs at least \$153.36 an hour, \$3680.64 a day · "* ]] ||
	fail "a rent that leaves something out read: $said"
for held in '{"spend":1}' '{"rent":{"unread":true,"rate":0}}' '{"rent":{"rate":null}}' 'no' \
	'{"rent":{"rate":153.36}}' '{"rent":{"rate":153.36,"seen":""}}' \
	"{\"rent\":{\"rate\":0,\"seen\":\"$seen\"}}" \
	"{\"rent\":{\"rate\":153.36,\"seen\":\"$early\"}}" \
	"{\"rent\":{\"rate\":153.36,\"seen\":\"$stale\"}}"; do
	echo "$held" >"$rent"
	standin "$many"
	said=$("${asked[@]}") || fail "a rent of $held failed"
	[[ "$said" != *rented* ]] || fail "a rent of $held was said: $said"
done
rm -f "$rent" "$told" "$noticed"

# Markup in a realm's name is no tag in the notice.
standin "$many"
"${marked[@]}" >/dev/null || fail "an odd realm failed"
shown=$(cat "$work/shown")
[[ "$shown" == *'a&lt;b&amp;c · '* ]] || fail "the notice kept markup: $shown"
rm -f "$told" "$noticed"

# A machine not long up has too few readings to judge by, and a realm
# may have no paid machine up: each is said, tells nobody and ends well.
# Half the stretch's minutes are enough.
standin "$few"
said=$("${asked[@]}") || fail "a machine not long up failed"
[ "$said" = "home · only 59 of the last 2 hours' minutes were read, too few to say how many machines the work needed" ] ||
	fail "a machine not long up read: $said"
[ ! -e "$work/sent" ] && [ ! -e "$work/shown" ] || fail "a machine not long up was told"
at_rest=$(jq -c '.mean.ready = 0 | .mean.measured = 0 | .mean.cores = 0' <<<"$many")
standin "$at_rest"
said=$("${asked[@]}") || fail "a realm with no paid machine up failed"
[ "$said" = "home · no paid machine was up · over the last 2 hours, 118 readings" ] ||
	fail "a realm with no paid machine up read: $said"
[ ! -e "$work/sent" ] && [ ! -e "$work/shown" ] || fail "a realm with no paid machine up was told"
standin "$enough"
"${asked[@]}" >/dev/null || fail "half the stretch's minutes failed"
[ -e "$work/sent" ] || fail "half the stretch's minutes weren't judged"
rm -f "$told" "$noticed"

# Readings that stopped, machines that said no cores and a read that
# says nothing judge nothing: a failure that says why, and nobody told.
for case in "$stopped|more than 10 minutes old" "$coreless|said its cores" "|said nothing"; do
	standin "${case%|*}"
	if "${asked[@]}" >"$work/out" 2>"$work/why"; then
		fail "a stretch that ${case##*|} didn't fail"
	fi
	grep -qF "${case##*|}" "$work/why" || fail "nothing said ${case##*|}"
	[ ! -s "$work/out" ] || fail "a stretch nothing judged printed a line"
	[ ! -e "$work/sent" ] && [ ! -e "$work/shown" ] || fail "a stretch nothing judged was told"
done

# Where mycelium can't read the hours it ends as mycelium did.
standin "" "" 3
ended=0
"${asked[@]}" >/dev/null 2>&1 || ended=$?
[ "$ended" -eq 3 ] || fail "a read that ended 3 ended $ended"

# A line the node didn't send is a failure said with its answer, and
# the notice is still shown and kept: the next hour sends alone.
standin "$many" "$refused"
if "${asked[@]}" >/dev/null 2>"$work/why"; then
	fail "a line the node refused ended well"
fi
grep -qF "$refused" "$work/why" || fail "the node's answer wasn't said"
[ -e "$work/shown" ] && [ -s "$noticed" ] || fail "a refused line kept the notice from him"
[ ! -e "$told" ] || fail "a refused line was kept as told"
standin "$many"
"${asked[@]}" >/dev/null || fail "the hour after a refused line failed"
[ -e "$work/sent" ] && [ ! -e "$work/shown" ] ||
	fail "the hour after a refused line didn't send alone"
rm -f "$told" "$noticed"

# A notice nothing took is a failure too, and the line is still sent
# and kept: the next hour shows the notice alone, so the groups don't
# hear the line each hour no notice can be shown.
standin "$many" "" 0 1
if "${asked[@]}" >/dev/null 2>"$work/why"; then
	fail "a notice nothing took ended well"
fi
grep -q 'no notice' "$work/why" || fail "a notice nothing took wasn't said"
[ -e "$work/sent" ] && [ -s "$told" ] || fail "a notice nothing took kept the line from the groups"
[ ! -e "$noticed" ] || fail "a notice nothing took was kept as shown"
standin "$many"
"${asked[@]}" >/dev/null || fail "the hour after a notice nothing took failed"
[ ! -e "$work/sent" ] && [ -e "$work/shown" ] ||
	fail "the hour after a notice nothing took didn't show it alone"

# Asked with any fewer words than a group's it ends 64, having read
# nothing: a name with no group would be told to nobody.
standin "$many"
for words in 1 2 3 4 5; do
	ended=0
	"${asked[@]:0:words}" 2>"$work/why" || ended=$?
	[ "$ended" -eq 64 ] || fail "asked with $((words - 1)) words it ended $ended, not 64"
	grep -q 'MYCELIUM NOTIFY REALM FROM GROUP' "$work/why" ||
		fail "asked with $((words - 1)) words it didn't say its usage"
	[ ! -e "$work/calls" ] || fail "asked with $((words - 1)) words it still ran mycelium"
done
