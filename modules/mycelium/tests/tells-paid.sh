#!/usr/bin/env bash
# Holds tells-paid.sh to what its unit needs of it: the hour's line read
# whole and sent on standard input to each group, from the name given, in
# the realm given, nothing sent where the hour has nothing to say or
# says other than one line, and a failure where the node didn't send it.
#
# Usage: tests/tells-paid.sh TELLS-PAID
#
# The mycelium here is a stand-in that writes each call's words, and what
# a send was given on standard input, to files the cases read.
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

# A stand-in mycelium whose `balance` says $1 and ends $2, and whose
# `send` answers $3, ending well as mycelium's does whatever the answer.
# Each call is kept as how many words it had, then the words.
standin() {
	rm -f "$work"/calls "$work"/sent
	printf '%s' "$1" >"$work/says"
	printf '%s\n' "${3:-$sent_well}" >"$work/answers"
	cat >"$work/mycelium" <<EOF
#!$BASH
echo "\$#: \$*" >>"$work/calls"
case \$3 in
balance)
	[ ! -s "$work/says" ] || { cat "$work/says"; echo; }
	exit $2
	;;
send)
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
sent_as=$(sed -n 2p "$work/calls")
[ "$sent_as" = "$want" ] || fail "the line wasn't sent as asked: $sent_as"
sent=$(cat "$work/sent")
[ "$sent" = "$line" ] || fail "what was sent isn't the hour's line: $sent"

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
