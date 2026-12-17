#!/usr/bin/env bash
# Tells groups of a realm's mesh the moves of the last hour, each a
# session carried from one machine to another, in the first line
# `mycelium timings --moves --hours 1` says: how many there were, how
# many of them software began, how long they took at the middle and the
# slowest with its slowest step, and how many landed whole.
#
# Usage: moved.sh MYCELIUM REALM FROM GROUP...
#
# MYCELIUM is the program, REALM the realm sent in, FROM the name it is
# sent from, and each GROUP one it goes to, as `mycelium send` names
# them. The hour is read whole before anything is sent. An hour with no
# move says nothing, and nobody is sent an empty line: that ends well,
# since an hour with no move is no fault. Only the first line is sent:
# the lines after it, a line a move, are for whoever asks the command
# and would be a message a move. The line goes in on standard input,
# never as a word of a command every process here can read.
#
# The moves are read from this machine's own folders: the carries its
# node kept, and those each machine it made laid in a quest's outbox,
# which its node took home. So no node and no other machine is asked
# for them, and a run costs one read of those folders.
#
# `mycelium send` ends well whatever the node answers, and prints the
# answer: only one saying the message was sent counts, so an hour the
# node refused or failed ends here as a failure with that answer.
#
# Asked with fewer words than its usage it ends 64 and reads nothing: a
# name with no group would be sent to nobody and count as told.
#
# Its help takes the shape every command of ours does (docs/commands.md),
# by hand.
set -euo pipefail

case "${1:-}" in
-h | --help)
	cat <<'EOF'
mycelium-tells-moved  tell groups the hour's moves

  Reads the last hour's moves, each a session carried
  from one machine to another, as the first line of
  `mycelium timings --moves --hours 1` says them, and
  sends that line to each GROUP as an fyi from FROM.
  An hour with no move sends nothing. Its hourly unit
  runs it.

USAGE
  mycelium-tells-moved MYCELIUM REALM FROM GROUP...

EXAMPLES
  mycelium-tells-moved mycelium home BALANCE peer.kelp01

EXIT
  0     the line was sent, or the hour had no move
  1     nothing was sent: the node didn't send the line
  64    asked wrongly: fewer words than its usage
  else  mycelium's own code, where it couldn't read the hour
EOF
	exit 0
	;;
*) ;;
esac

if (($# < 4)); then
	echo "tells-moved: asked with $# words, fewer than its usage:" \
		"mycelium-tells-moved MYCELIUM REALM FROM GROUP..." >&2
	exit 64
fi
mycelium=$1 realm=$2 from=$3
shift 3
said=$("$mycelium" --realm "$realm" timings --moves --hours 1)
if [[ -z "$said" ]]; then
	exit 0
fi
line=${said%%$'\n'*}
answer=$("$mycelium" --realm "$realm" send --from "$from" --intent fyi --text - "$@" <<<"$line")
if ! jq -e '.Ok.Sent' >/dev/null 2>&1 <<<"$answer"; then
	echo "tells-moved: the node didn't send the hour's moves: $answer" >&2
	exit 1
fi
