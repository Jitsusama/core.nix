#!/usr/bin/env bash
# Says how many of a realm's machines that cost money the work of the
# last two hours needed, and tells Joel and groups of its mesh when more
# than that took work, in one line.
#
# Usage: unneeded.sh MYCELIUM NOTIFY REALM FROM GROUP...
#
# MYCELIUM is the program, NOTIFY the one that shows a notice, as
# notify-send does, REALM the realm read and sent in, FROM the name
# the line is sent from, and each GROUP one it goes to, as `mycelium send`
# names them. The two hours are read as `mycelium balance --hours 2 -o
# json` says them, from the lines kept each minute, so no node is asked.
#
# What the work needed is worked out here each hour, never a number set by
# hand: the machines the busiest minute's cores would fill, a machine full
# at six tenths of its cores, or the machines its sessions would at forty
# a machine, whichever is more, and two beside them for work that arrives
# before a machine can start. More than two past that, over the whole two
# hours, is more than the work needed. The figures are those a replay of
# two days' readings ran no minute short on.
#
# The line is always printed, so the unit's journal keeps each hour's
# figure. It is sent, and shown as a notice, when the machines first read
# as more than needed and again each day they still do: a line an hour
# would be read past, as the hourly figure was. A stretch that needed
# them all forgets the telling, so the next time is told at once.
#
# Where spend-watch keeps what is rented on this machine, the line says
# what all of it costs an hour and a day; where it keeps none, or can't
# say the rate now, the line says no dollars rather than a guess.
#
# Fewer than half the stretch's minutes read is too few to judge by: the
# busiest of a few readings says less than the work wanted, so it ends as
# a failure and tells nobody. So does a stretch whose machines didn't say
# their cores, a line the node didn't send and a notice nothing took.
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
  money and works out how many the work needed: what its
  busiest minute would fill, and two beside. Prints both
  in one line. Where more than two past that took work, it
  sends the line to each GROUP from FROM and shows it as a
  notice, once and then daily while it lasts. Its hourly
  unit runs it.

USAGE
  mycelium-tells-unneeded MYCELIUM NOTIFY REALM FROM \
    GROUP...

EXAMPLES
  mycelium-tells-unneeded mycelium notify-send home \
    BALANCE peer.kelp01

EXIT
  0     the line was printed, and told where it was due
  1     nothing could be judged or told: too few readings,
        no cores said, or the node or the notice failed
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

# The stretch judged, and the fewest of its minutes that must have been
# read: half of them.
hours=2
fewest=$((hours * 30))
# How long a telling stands before the same is told again.
again=86400

stretch=$("$mycelium" --realm "$realm" balance --hours "$hours" -o json)

# What spend-watch says is rented, where it says it for now: a rate that
# is a number, read, on a watch that rents. Anything else is no rate.
account=$(id -u)
rent="${XDG_RUNTIME_DIR:-/run/user/$account}/spend-watch/collection.json"
rate=null
if [[ -r "$rent" ]]; then
	rate=$(jq -c '.rent
		| if type == "object" and (.unread | not) and (.rate | type) == "number"
		  then .rate else null end' "$rent" 2>/dev/null) || rate=null
fi

judged=$(jq -c --arg realm "$realm" --argjson rate "${rate:-null}" --argjson fewest "$fewest" '
	# A machine counts as full at this share of its cores.
	0.6 as $full
	# The sessions a machine holds.
	| 40 as $sessions
	# The machines kept beside what the work fills.
	| 2 as $beside
	# How many past that still count as needed.
	| 2 as $margin
	| def dollars: (. * 100 | round) as $cents
		| "$\($cents / 100 | floor)" + (if $cents % 100 == 0 then ""
			else "." + ("0\($cents % 100)" | .[-2:]) end);
	if .readings < $fewest then
		{ why: "only \(.readings) of the last \(.hours) hours\u0027 minutes were read" }
	elif (.mean.measured // 0) <= 0 or (.mean.cores // 0) <= 0 then
		{ why: "no machine that took work said its cores" }
	else
		(.mean.cores / .mean.measured) as $each
		| ([(.busiest.cores_busy / ($full * $each) | ceil),
			(.mean.sessions / $sessions | ceil)] | max + $beside) as $needed
		| (.mean.ready | round) as $ready
		| (.mean.ready - $needed > $margin) as $more
		| (.busiest.at | sub("^.*T(?<h>[0-9]{2}:[0-9]{2}).*$"; "\(.h)Z")) as $at
		| {
			more: $more,
			title: "\($ready - $needed) paid machines more than the work needs",
			line: ("\($realm) · the last \(.hours) hours, \(.readings) readings: "
				+ "\($ready) machines that cost money took work and the work needed "
				+ "\($needed), \($beside) of them beside what its busiest minute "
				+ "(\($at), \(.busiest.cores_busy | round) of \(.busiest.cores) cores busy) "
				+ "and \(.mean.sessions | round) sessions fill"
				+ (if $more then ": \($ready - $needed) more than needed"
					else ": no more than needed" end)
				+ (if $rate == null then ""
					else "; all that is rented costs \($rate | dollars) an hour, "
						+ "\($rate * 24 | dollars) a day" end))
		}
	end' <<<"$stretch")

why=$(jq -r '.why // empty' <<<"$judged")
if [[ -n "$why" ]]; then
	echo "tells-unneeded: $why, so nothing is judged" >&2
	exit 1
fi
line=$(jq -r '.line' <<<"$judged")
echo "$line"

told="${XDG_STATE_HOME:-$HOME/.local/state}/mycelium/told-unneeded"
more=$(jq -r '.more' <<<"$judged")
if [[ "$more" != true ]]; then
	rm -f "$told"
	exit 0
fi
now=$(date +%s)
last=0
if [[ -r "$told" ]]; then
	last=$(<"$told")
	[[ "$last" =~ ^[0-9]+$ ]] || last=0
fi
if ((now - last < again)); then
	exit 0
fi

answer=$("$mycelium" --realm "$realm" send --from "$from" --intent fyi --text - "$@" <<<"$line")
if ! jq -e '.Ok.Sent' >/dev/null 2>&1 <<<"$answer"; then
	echo "tells-unneeded: the node didn't send the line: $answer" >&2
	exit 1
fi
# The notice's body is read as markup, so nothing of the line is a tag.
# An ampersand in what replaces stands for what matched unless escaped.
body=${line//&/\&amp;}
body=${body//</\&lt;}
body=${body//>/\&gt;}
title=$(jq -r '.title' <<<"$judged")
if ! "$notify" -a Machines -u normal -- "$title" "$body"; then
	echo "tells-unneeded: the line was sent, and no notice of it was shown" >&2
	exit 1
fi
# Kept only once both were told, so an hour that failed tells again.
mkdir -p "${told%/*}"
echo "$now" >"$told"
