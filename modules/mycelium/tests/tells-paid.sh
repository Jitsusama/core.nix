#!/usr/bin/env bash
# Holds tells-paid.sh to what its unit needs of it: the hour's line read
# whole and sent on standard input to each group, from the name given, in
# the realm given, and nothing sent where the hour has nothing to say.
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

# A stand-in mycelium whose `balance` says $1 and ends $2.
standin() {
	rm -f "$work"/calls "$work"/sent
	cat >"$work/mycelium" <<EOF
#!$BASH
echo "\$*" >>"$work/calls"
case \$3 in
balance)
	[ -z "$1" ] || echo "$1"
	exit $2
	;;
send) cat >"$work/sent" ;;
esac
EOF
	chmod +x "$work/mycelium"
}

line='home · the last hour, 58 readings: 4 machines cost money, 3 ready; 72 of 288 cores busy (25%)'

standin "$line" 0
"$tells" "$work/mycelium" home BALANCE peer.kelp01 peer.reef02 || fail "an hour with a line failed"
[ "$(sed -n 1p "$work/calls")" = "--realm home balance --hours 1" ] ||
	fail "the hour wasn't read as asked: $(sed -n 1p "$work/calls")"
want="--realm home send --from BALANCE --intent fyi --text - peer.kelp01 peer.reef02"
[ "$(sed -n 2p "$work/calls")" = "$want" ] ||
	fail "the line wasn't sent as asked: $(sed -n 2p "$work/calls")"
[ "$(cat "$work/sent")" = "$line" ] || fail "what was sent isn't the hour's line: $(cat "$work/sent")"

standin "" 1
if "$tells" "$work/mycelium" home BALANCE peer.kelp01 2>/dev/null; then
	fail "an hour with nothing to say didn't fail"
fi
[ "$(wc -l <"$work/calls")" -eq 1 ] || fail "an hour with nothing to say was sent"
[ ! -e "$work/sent" ] || fail "an hour with nothing to say sent a line"
