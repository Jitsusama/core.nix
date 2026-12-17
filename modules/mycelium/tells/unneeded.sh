#!/usr/bin/env bash
# Tells Joel and groups of a realm's mesh, in one line, when more of its
# machines that cost money were up over the last two hours than the work
# needed.
#
# Usage: unneeded.sh MYCELIUM NOTIFY REALM FROM GROUP...
#
# MYCELIUM is the program, NOTIFY the one that shows a notice, as
# notify-send does, REALM the realm read and sent in, FROM the name
# the line is sent from, and each GROUP one it goes to, as `mycelium send`
# names them. How many the work needed, how many were up and what all
# that is rented costs are read as `mycelium-says-needed`, the first of
# that name on its path, says them (needed.sh), which the hour's own
# line reads too, so the two say one count.
#
# The line is always printed, so the unit's journal keeps each hour's
# figure. It is sent to the groups, and shown as a notice, when the
# machines read as more than needed and neither was done in the last day:
# the hour's line says the count each hour, and a telling of too many
# each hour would be read past, as the hourly figure was. Each is
# kept as done on its own, so a notice nothing took is tried again the
# next hour without the groups hearing the line again, and a line the
# node didn't send without the notice showing twice. A day is half an
# hour short of one, so a telling at the same hour the next day isn't put
# off an hour by the second it ran in.
#
# The notice says the machines and leaves the dollars out, as spend-watch
# shows no amount where the screen may be shared; the line sent and
# printed says them where they were read.
#
# Where nothing could be judged it ends as that program did, having
# printed and told nothing, and a line the node didn't send or a notice
# nothing took is a failure too, once the other was tried. A stretch too
# short to judge by, and one in which no paid machine was up, is printed,
# tells nobody and ends well.
#
# Asked with fewer words than its usage it ends 64 and reads nothing.
#
# Its help takes the shape every command of ours does (docs/commands.md),
# by hand.
set -euo pipefail

case "${1:-}" in
-h | --help)
	cat <<'EOF'
mycelium-tells-unneeded  say when machines outnumber work

  Reads the last two hours of a realm's machines that cost
  money and works out how many of those that take work
  the work needed: what the most they had taken would
  fill, and two beside. Prints both
  in one line. Where more than two past that were up, it
  sends the line to each GROUP from FROM and shows a
  notice, each once a day while it lasts. Its hourly unit
  runs it.

USAGE
  mycelium-tells-unneeded MYCELIUM NOTIFY REALM FROM \
    GROUP...

EXAMPLES
  mycelium-tells-unneeded mycelium notify-send home \
    BALANCE peer.kelp01

EXIT
  0     the line was printed, and told where it was due
  1     nothing could be judged or told: readings that
        stopped, no cores said, or the node or the notice
        failed
  64    asked wrongly: fewer words than its usage
  else  mycelium's own code, where it couldn't read them
EOF
	exit 0
	;;
*) ;;
esac

if (($# < 5)); then
	echo "tells-unneeded: asked with $# words, fewer than its usage:" \
		"mycelium-tells-unneeded MYCELIUM NOTIFY REALM FROM GROUP..." >&2
	exit 64
fi
mycelium=$1 notify=$2 realm=$3 from=$4
shift 4

# How long a telling stands before the same is told again: a day, less
# half an hour of the timer's play.
again=$((86400 - 1800))

judged=$(mycelium-says-needed "$mycelium" "$realm")
now=$(date +%s)
line=$(jq -r '.line' <<<"$judged")
echo "$line"

more=$(jq -r '.more' <<<"$judged")
if [[ "$more" != true ]]; then
	exit 0
fi

# The notice's body is read as markup, so nothing of it is a tag. An
# ampersand in what replaces stands for what matched unless escaped.
body=$(jq -r '.shown' <<<"$judged")
body=${body//&/\&amp;}
body=${body//</\&lt;}
body=${body//>/\&gt;}
title=$(jq -r '.title' <<<"$judged")

# The groups are told and the notice shown, each where it wasn't in the
# last day, and each kept as done by itself once it was.
state="${XDG_STATE_HOME:-$HOME/.local/state}/mycelium"
failed=0
for done in told shown; do
	kept="$state/$done-unneeded"
	last=0
	if [[ -r "$kept" ]]; then
		last=$(<"$kept")
		# Read as base ten, so a nought at its head isn't taken for octal,
		# and one ahead of this clock as no telling at all.
		if [[ "$last" =~ ^[0-9]{1,12}$ ]]; then
			last=$((10#$last))
		else
			last=0
		fi
		((last <= now)) || last=0
	fi
	if ((now - last < again)); then
		continue
	fi
	case $done in
	told)
		answer=$("$mycelium" --realm "$realm" send --from "$from" --intent fyi --text - "$@" <<<"$line") ||
			answer="mycelium ended $?: $answer"
		if ! jq -e '.Ok.Sent' >/dev/null 2>&1 <<<"$answer"; then
			echo "tells-unneeded: the node didn't send the line: $answer" >&2
			failed=1
			continue
		fi
		;;
	*)
		if ! "$notify" -a Machines -u normal -- "$title" "$body"; then
			echo "tells-unneeded: no notice of the line was shown" >&2
			failed=1
			continue
		fi
		;;
	esac
	mkdir -p "$state"
	echo "$now" >"$kept"
done
exit "$failed"
