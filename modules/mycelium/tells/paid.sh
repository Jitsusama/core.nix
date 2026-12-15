#!/usr/bin/env bash
# Tells groups of a realm's mesh what its machines that cost money carried
# over the last hour, in the line `mycelium balance --hours 1` says, and
# how many of them the work needed.
#
# Usage: paid.sh MYCELIUM REALM FROM GROUP...
#
# MYCELIUM is the program, REALM the realm read and sent in, FROM the name
# it is sent from, and each GROUP one it goes to, as `mycelium send` names
# them. The hour is read whole before anything is sent, so an hour with
# nothing to say ends here with what mycelium said of it, and nobody is
# sent an empty line. Only one line is sent: a read that ends well saying
# nothing, or more than its line, is a fault here and sends nothing. The
# line goes in on standard input, never as a word of a command every
# process here can read.
#
# The hour's line says how much of what is paid for was used and never
# how many machines would have done, which is how fifty stood where the
# work filled ten. So it ends with that count: how many were up over the
# last two hours, how many the work needed and, where it is known, what
# all that is rented costs a day, as `mycelium-says-needed`, the first of
# that name on its path, says them (needed.sh). Where that program judges
# nothing the line says so and is sent all the same, since the hour was
# read and the telling of too many fails by itself; where it has no count
# to say, as with no paid machine up, the hour's line goes alone.
#
# `mycelium send` ends well whatever the node answers, and prints the
# answer: only one saying the message was sent counts, so an hour the
# node refused or failed ends here as a failure with that answer. It
# prints one answer however many groups it names, since it asks the node
# once.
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
mycelium-tells-paid  tell groups what paid machines carried

  Reads the last hour of a realm's machines that cost
  money, as `mycelium balance --hours 1` says it in one
  line, ends it with how many machines the work needed,
  and sends that line to each GROUP as an fyi from FROM.
  An hour with nothing to say sends nothing. Its hourly
  unit runs it.

USAGE
  mycelium-tells-paid MYCELIUM REALM FROM GROUP...

EXAMPLES
  mycelium-tells-paid mycelium home BALANCE peer.kelp01

EXIT
  0     the line was sent
  1     nothing was sent: the hour said no one line, or
        the node didn't send it
  64    asked wrongly: fewer words than its usage
  else  mycelium's own code, where it couldn't read the hour
EOF
	exit 0
	;;
*) ;;
esac

if (($# < 4)); then
	echo "tells-paid: asked with $# words, fewer than its usage:" \
		"mycelium-tells-paid MYCELIUM REALM FROM GROUP..." >&2
	exit 64
fi
mycelium=$1 realm=$2 from=$3
shift 3
said=$("$mycelium" --realm "$realm" balance --hours 1)
if [[ -z "$said" || "$said" == *$'\n'* ]]; then
	echo "tells-paid: the hour was read as other than one line, so nothing is sent" >&2
	exit 1
fi
# What the work needed, to end the line with: the record's own words, or
# that nothing judged it, which that program has said why on its own.
if record=$(mycelium-says-needed "$mycelium" "$realm"); then
	needs=$(jq -r '.needs // empty | gsub("\\p{Cc}"; " ")' <<<"$record")
else
	needs="how many machines the work needed wasn't judged"
fi
if [[ -n "$needs" ]]; then
	said+=" · $needs"
fi
answer=$("$mycelium" --realm "$realm" send --from "$from" --intent fyi --text - "$@" <<<"$said")
if ! jq -e '.Ok.Sent' >/dev/null 2>&1 <<<"$answer"; then
	echo "tells-paid: the node didn't send the hour's line: $answer" >&2
	exit 1
fi
