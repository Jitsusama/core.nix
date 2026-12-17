#!/usr/bin/env bash
# Holds tells/moved.sh to what its unit needs of it: the hour's moves
# read whole, their first line alone sent on standard input to each
# group, from the name given, in the realm given; nothing sent and no
# failure where the hour had no move; a failure where the hour couldn't
# be read or the node didn't send the line.
#
# Usage: tests/tells-moved.sh TELLS-MOVED
#
# The mycelium here is a stand-in that writes each call's words, and what
# a send was given on standard input, to files the cases read.
set -euo pipefail

tells=$1
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

fail() {
	echo "tells-moved: $*" >&2
	exit 1
}

# What a node answers a send it sent, and two it didn't.
sent_well='{"Ok":{"Sent":{"id":"0a1b2c3d"}}}'
refused='{"Refused":{"code":"flow","why":"no flow reaches that realm"}}'
failed='{"Err":"no such group"}'

# A stand-in mycelium whose `timings` says $1 and ends $2, and whose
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
timings)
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

line='2 moves in the last hour, 1 begun by software and 1 asked: median 31.2 s, slowest 40.8 s (QEST-20261128-HARBOR skiff to tern, its answer.tree 21.9 s); 1 whole, 0 not, 1 not known'
each='clock kind=move of=01b2 at=2026-11-28T20:00:00.25Z whole=40.8 end=ok by=software landed=whole'

# An hour with moves: read as asked, and its first line alone sent, a
# line a move staying with whoever asks the command.
standin "$line"$'\n'"$each"$'\n'"$each" 0
"$tells" "$work/mycelium" home BALANCE peer.kelp01 peer.reef02 || fail "an hour with moves failed"
read_as=$(sed -n 1p "$work/calls")
[ "$read_as" = "6: --realm home timings --moves --hours 1" ] ||
	fail "the hour wasn't read as asked: $read_as"
want="11: --realm home send --from BALANCE --intent fyi --text - peer.kelp01 peer.reef02"
sent_as=$(sed -n 2p "$work/calls")
[ "$sent_as" = "$want" ] || fail "the line wasn't sent as asked: $sent_as"
sent=$(cat "$work/sent")
[ "$sent" = "$line" ] || fail "what was sent isn't the hour's one line: $sent"

# An hour with no move says nothing: nothing is sent, and that is no
# failure.
standin "" 0
"$tells" "$work/mycelium" home BALANCE peer.kelp01 || fail "an hour with no move failed"
calls=$(wc -l <"$work/calls")
[ "$calls" -eq 1 ] || fail "an hour with no move was sent"
[ ! -e "$work/sent" ] || fail "an hour with no move sent a line"

# An hour that couldn't be read ends as mycelium did, and sends nothing,
# whatever it printed first.
for said in "" "$line"; do
	standin "$said" 3
	ended=0
	"$tells" "$work/mycelium" home BALANCE peer.kelp01 2>/dev/null || ended=$?
	[ "$ended" -eq 3 ] || fail "an hour that couldn't be read ended $ended, not as mycelium did"
	[ ! -e "$work/sent" ] || fail "an hour that couldn't be read was sent"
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
