#!/usr/bin/env bash
# Holds tells/unneeded.sh to what its unit needs of it: the machines the
# work needed worked out from two hours' readings and printed with those
# that took work; the line sent and shown as a notice only where more
# than two past the need took work, once and again after a day, and
# forgotten once they are needed; the rent said only where spend-watch
# says a rate; and a failure, telling nobody, where the readings are too
# few, say no cores, or the node or the notice failed.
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
rent="$XDG_RUNTIME_DIR/spend-watch/collection.json"
mkdir -p "${rent%/*}"
# The words the unit gives it, and those of a realm whose name is markup.
asked=("$tells" "$work/mycelium" "$work/notify-send" home BALANCE peer.kelp01 quest.reef)
marked=("$tells" "$work/mycelium" "$work/notify-send" 'a<b&c' BALANCE peer.kelp01)

fail() {
	echo "tells-unneeded: $*" >&2
	exit 1
}

sent_well='{"Ok":{"Sent":{"id":"0a1b2c3d"}}}'
refused='{"Refused":{"code":"flow","why":"no flow reaches that realm"}}'

# Two hours of READY machines of 96 cores each, BUSY cores busy at the
# busiest minute and SESSIONS sessions, over READINGS readings.
stretch() {
	local ready=$1 busy=$2 sessions=$3 readings=${4:-118}
	jq -cn --argjson ready "$ready" --argjson busy "$busy" \
		--argjson sessions "$sessions" --argjson readings "$readings" '{
		measures: "paid-1", hours: 2, readings: $readings,
		from: "2026-12-15T02:17:03Z", to: "2026-12-15T04:16:58Z",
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
# fourteen, on fifty-one with 400 sessions, read 59 times, and saying no
# cores.
many=$(stretch 51 512 118)
within=$(stretch 13 512 118)
past=$(stretch 14 512 118)
crowded=$(stretch 51 96 400)
few=$(stretch 51 512 118 59)
coreless=$(jq -c '.mean.measured = 0' <<<"$many")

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

# More than needed is printed, sent whole and shown, and kept as told.
rm -f "$rent"
standin "$many"
said=$("${asked[@]}") || fail "two hours with more than needed failed"
want='home · the last 2 hours, 118 readings: 51 machines that cost money took work and'
want+=' the work needed 11, 2 of them beside what its busiest minute (03:41Z, 512 of 4896'
want+=' cores busy) and 118 sessions fill: 40 more than needed'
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
[ -s "$told" ] || fail "a telling wasn't kept"

# The next hour says its line and tells nobody again; a day on, it tells.
standin "$many"
said=$("${asked[@]}") || fail "an hour already told failed"
[ "$said" = "$want" ] || fail "an hour already told printed: $said"
[ ! -e "$work/sent" ] && [ ! -e "$work/shown" ] || fail "an hour already told was told again"
now=$(date +%s)
echo $((now - 86401)) >"$told"
"${asked[@]}" >/dev/null || fail "a day on it failed"
[ -e "$work/sent" ] && [ -e "$work/shown" ] || fail "a day on it wasn't told again"

# Sessions fill more machines than cores where they are many: 400 at
# forty a machine fill ten, twelve with the two beside.
standin "$crowded"
said=$("${asked[@]}") || fail "many sessions failed"
[[ "$said" == *"the work needed 12,"* ]] || fail "many sessions needed: $said"

# Two past the need is still needed: nothing is told, and an earlier
# telling is forgotten, so the next time is told at once.
standin "$within"
said=$("${asked[@]}") || fail "two past the need failed"
[[ "$said" == *"needed 11,"*": no more than needed" ]] || fail "two past the need read: $said"
[ ! -e "$work/sent" ] && [ ! -e "$work/shown" ] || fail "two past the need was told"
[ ! -e "$told" ] || fail "the telling wasn't forgotten once they were needed"
standin "$past"
"${asked[@]}" >/dev/null || fail "three past the need failed"
[ -e "$work/sent" ] || fail "three past the need wasn't told"

# The rent is said where spend-watch says a rate, to the cent, and left
# out where it holds none, says it unread or says no rate for now.
rm -f "$told"
echo '{"rent":{"rate":153.36,"machines":[]}}' >"$rent"
standin "$many"
said=$("${asked[@]}") || fail "an hour with rent failed"
[[ "$said" == *"; all that is rented costs \$153.36 an hour, \$3680.64 a day" ]] ||
	fail "the rent read: $said"
grep -qF "costs \$153.36 an hour" "$work/sent" || fail "the rent wasn't sent"
for held in '{"spend":1}' '{"rent":{"unread":true,"rate":0}}' '{"rent":{"rate":null}}' 'no'; do
	echo "$held" >"$rent"
	standin "$many"
	said=$("${asked[@]}") || fail "a rent of $held failed"
	[[ "$said" != *rented* ]] || fail "a rent of $held was said: $said"
done
rm -f "$rent" "$told"

# Markup in a realm's name is no tag in the notice.
standin "$many"
"${marked[@]}" >/dev/null || fail "an odd realm failed"
shown=$(cat "$work/shown")
[[ "$shown" == *'a&lt;b&amp;c · '* ]] || fail "the notice kept markup: $shown"
rm -f "$told"

# Too few readings, or machines that said no cores, judge nothing: a
# failure that says why, and nobody told.
for case in "$few|only 59 of the last 2 hours' minutes" "$coreless|said its cores"; do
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

# A line the node didn't send is a failure said with its answer, shows
# no notice and keeps no telling; so does a notice nothing took, and the
# next hour tells again.
standin "$many" "$refused"
if "${asked[@]}" >/dev/null 2>"$work/why"; then
	fail "a line the node refused ended well"
fi
grep -qF "$refused" "$work/why" || fail "the node's answer wasn't said"
[ ! -e "$work/shown" ] && [ ! -e "$told" ] || fail "a refused line was shown or kept"
standin "$many" "" 0 1
if "${asked[@]}" >/dev/null 2>"$work/why"; then
	fail "a notice nothing took ended well"
fi
grep -q 'no notice' "$work/why" || fail "a notice nothing took wasn't said"
[ ! -e "$told" ] || fail "a notice nothing took was kept as told"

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
