#!/usr/bin/env bash
# Holds tells/paid.sh to what its unit needs of it: the hour's line read
# whole, ended with how many machines the work needed where that is
# said, and sent on standard input to each group, from the name given,
# in the realm given; a need nothing judged said as that; nothing sent
# where the hour has nothing to say or says other than one line, and a
# failure where the node didn't send it.
#
# Usage: tests/tells-paid.sh TELLS-PAID
#
# The mycelium here is a stand-in that writes each call's words, and what
# a send was given on standard input, to files the cases read. The
# program that says the need is the built one's own, reading the
# stand-in.
set -euo pipefail

tells=$1
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

fail() {
	echo "tells-paid: $*" >&2
	exit 1
}

# What a node answers a send it sent, and two it didn't.
sent_well='{"Ok":{"Sent":{"id":"0a1b2c3d"}}}'
refused='{"Refused":{"code":"flow","why":"no flow reaches that realm"}}'
failed='{"Err":"no such group"}'

# Two hours of fifty-one machines whose work needed eleven, the newest
# reading a minute old, as the program that says the need reads them;
# then the same read 59 times, and with no paid machine up.
newest=$(date -u -d '-1 minute' +%FT%TZ)
many=$(jq -cn --arg to "$newest" '{
	measures: "paid-1", hours: 2, readings: 118,
	from: "2026-12-15T02:17:03Z", to: $to,
	mean: { machines: 102, ready: 51, stopped: 51, measured: 51,
		cores: 4896, cores_busy: 256, holding: 51, sessions: 118 },
	used: 0.1,
	busiest: { at: "2026-12-15T03:41:07Z", cores: 4896, cores_busy: 512 }
}')
few=$(jq -c '.readings = 59' <<<"$many")
at_rest=$(jq -c '.mean.ready = 0 | .mean.measured = 0 | .mean.cores = 0' <<<"$many")
needs='over the last 2 hours 51 paid machines were up and the work needed 11 (40 more than needed)'

# A stand-in mycelium whose `balance` of an hour says $1 and ends $2,
# whose `balance` of two hours as JSON says ${4:-the fifty-one} and ends
# ${5:-0}, and whose `send` answers $3, ending well as mycelium's does
# whatever the answer. Each call is kept as how many words it had, then
# the words.
standin() {
	rm -f "$work"/calls "$work"/sent
	printf '%s' "$1" >"$work/says"
	printf '%s\n' "${3:-$sent_well}" >"$work/answers"
	printf '%s\n' "${4-$many}" >"$work/stretch"
	cat >"$work/mycelium" <<EOF
#!$BASH
echo "\$#: \$*" >>"$work/calls"
case \$3:\$# in
balance:7)
	cat "$work/stretch"
	exit ${5:-0}
	;;
balance:*)
	[ ! -s "$work/says" ] || { cat "$work/says"; echo; }
	exit $2
	;;
send:*)
	cat >"$work/sent"
	cat "$work/answers"
	;;
esac
EOF
	chmod +x "$work/mycelium"
}

line='home · the last hour, 58 readings: 4 machines cost money, 3 ready; 72 of 288 cores busy'

standin "$line" 0
"$tells" "$work/mycelium" home BALANCE peer.kelp01 peer.reef02 || fail "an hour with a line failed"
read_as=$(sed -n 1p "$work/calls")
[ "$read_as" = "5: --realm home balance --hours 1" ] ||
	fail "the hour wasn't read as asked: $read_as"
want="11: --realm home send --from BALANCE --intent fyi --text - peer.kelp01 peer.reef02"
sent_as=$(sed -n 3p "$work/calls")
[ "$sent_as" = "$want" ] || fail "the line wasn't sent as asked: $sent_as"
sent=$(cat "$work/sent")
[ "$sent" = "$line · $needs" ] ||
	fail "what was sent isn't the hour's line and what the work needed: $sent"

# Too few readings to say the need are said as that; a realm with no paid
# machine up has no need to say, and the hour's line goes alone.
standin "$line" 0 "" "$few"
"$tells" "$work/mycelium" home BALANCE peer.kelp01 || fail "an hour not long read failed"
sent=$(cat "$work/sent")
[[ "$sent" == "$line · only 59 of the last 2 hours' minutes were read, too few to say"* ]] ||
	fail "an hour not long read sent: $sent"
standin "$line" 0 "" "$at_rest"
"$tells" "$work/mycelium" home BALANCE peer.kelp01 || fail "an hour with no paid machine up failed"
sent=$(cat "$work/sent")
[ "$sent" = "$line" ] || fail "an hour with no paid machine up sent: $sent"

# A need nothing judged, as where the two hours say nothing or can't be
# read, is said as that, and the hour's line is still sent: the hour was
# read, and the telling of too many fails by itself.
for unjudged in "|0" "$many|3"; do
	standin "$line" 0 "" "${unjudged%|*}" "${unjudged##*|}"
	"$tells" "$work/mycelium" home BALANCE peer.kelp01 2>/dev/null ||
		fail "an hour whose need nothing judged failed"
	sent=$(cat "$work/sent")
	[ "$sent" = "$line · how many machines the work needed wasn't judged" ] ||
		fail "an hour whose need nothing judged sent: $sent"
done

standin "" 1
if "$tells" "$work/mycelium" home BALANCE peer.kelp01 2>/dev/null; then
	fail "an hour with nothing to say didn't fail"
fi
calls=$(wc -l <"$work/calls")
[ "$calls" -eq 1 ] || fail "an hour with nothing to say was sent"
[ ! -e "$work/sent" ] || fail "an hour with nothing to say sent a line"

# A read that ends well saying nothing, or more than a line, sends nothing.
for said in "" "$line"$'\n'"and a second line"; do
	standin "$said" 0
	if "$tells" "$work/mycelium" home BALANCE peer.kelp01 2>/dev/null; then
		fail "a read of other than one line didn't fail"
	fi
	[ ! -e "$work/sent" ] || fail "a read of other than one line was sent"
done

# A line the node refused, failed or answered with nothing is a failure,
# said with the node's answer.
for answer in "$refused" "$failed" "{}"; do
	standin "$line" 0 "$answer"
	if "$tells" "$work/mycelium" home BALANCE peer.kelp01 2>"$work/why"; then
		fail "a line the node didn't send ended well: $answer"
	fi
	grep -qF "$answer" "$work/why" || fail "the node's answer wasn't said: $answer"
done

# Asked with fewer words than a program, a realm, a name and a group, it
# ends 64 as a command asked wrongly does, having read and sent nothing:
# a name with no group would be sent to nobody and count as told.
wrongly() {
	local ended=0
	"$tells" "$@" 2>"$work/why" || ended=$?
	[ "$ended" -eq 64 ] || fail "asked as '$*' it ended $ended, not 64"
	grep -q 'MYCELIUM REALM FROM GROUP' "$work/why" ||
		fail "asked as '$*' it didn't say its usage"
	[ ! -e "$work/calls" ] || fail "asked as '$*' it still ran mycelium"
}
standin "$line" 0
wrongly
wrongly "$work/mycelium"
wrongly "$work/mycelium" home
wrongly "$work/mycelium" home BALANCE
