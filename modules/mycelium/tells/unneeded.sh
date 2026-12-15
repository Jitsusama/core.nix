#!/usr/bin/env bash
# Says how many of a realm's machines that cost money the work of the
# last two hours needed, and tells Joel and groups of its mesh when more
# than that were up, in one line.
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
# hand: the machines the busiest minute's busy cores would fill, a machine
# full at six tenths of the cores a machine has on average, or the
# machines the sessions held on average would at forty a machine,
# whichever is more, and two beside them for work that arrives before a
# machine can start. The readings keep no busiest minute of sessions, so
# theirs is the two hours' mean. A machine that was up and didn't say its
# cores is counted as needed, so a fact that is missing never reads as a
# machine to spare. More than two past that, by the whole numbers the
# line says, is more than the work needed. The figures are those a replay
# of two days' readings ran no minute short on.
#
# The line is always printed, so the unit's journal keeps each hour's
# figure. It is sent to the groups, and shown as a notice, when the
# machines read as more than needed and neither was done in the last day:
# a line an hour would be read past, as the hourly figure was. Each is
# kept as done on its own, so a notice nothing took is tried again the
# next hour without the groups hearing the line again, and a line the
# node didn't send without the notice showing twice. A day is half an
# hour short of one, so a telling at the same hour the next day isn't put
# off an hour by the second it ran in.
#
# The notice says the machines and leaves the dollars out, as spend-watch
# shows no amount where the screen may be shared; the line sent and
# printed says them. Where spend-watch keeps what is rented on this
# machine, that is what all of it costs an hour and a day; where it keeps
# none, or can't say the rate now, the line says no dollars rather than a
# guess. A rate is now's while the sample it is of was seen in the last
# hour: the file is rewritten only as it changes, so a watch that stopped
# leaves its last rate there for good. A rate that leaves out something
# the watch has no price for is said as the least it costs.
#
# Readings that stopped more than ten minutes ago, a read that says
# nothing and a stretch whose machines didn't say their cores are faults:
# each ends as a failure and tells nobody, and so does a line the node
# didn't send or a notice nothing took, once the other was tried. Fewer
# than half the stretch's minutes read, with the newest still fresh, is a
# machine that hasn't been up long: the busiest of a few readings says
# less than the work wanted, so it says so, judges nothing and ends well.
# A stretch in which no paid machine was up says that and ends well too.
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

# The stretch judged, and the fewest of its minutes that must have been
# read: half of them.
hours=2
fewest=$((hours * 30))
# How old the newest reading may be before the readings have stopped.
recent=600
# How long a telling stands before the same is told again: a day, less
# half an hour of the timer's play.
again=$((86400 - 1800))
# How old a rate's sample may be, as long as the watch itself keeps one,
# and how far ahead of this clock its time may read.
fresh=3600
ahead=300

stretch=$("$mycelium" --realm "$realm" balance --hours "$hours" -o json)
if [[ -z "$stretch" ]]; then
	echo "tells-unneeded: the read of the last $hours hours said nothing," \
		"so nothing is judged" >&2
	exit 1
fi
now=$(date +%s)

# What spend-watch says is rented, where it says it for now: a rate that
# is a number above nought, read, of a sample seen inside the last hour,
# and whether it leaves something out. Anything else is no rate.
account=$(id -u)
rent="${XDG_RUNTIME_DIR:-/run/user/$account}/spend-watch/collection.json"
rented=null
if [[ -r "$rent" ]]; then
	rented=$(jq -c --argjson since "$((now - fresh))" --argjson until "$((now + ahead))" '.rent
		| if type == "object" and (.unread | not) and (.rate | type) == "number"
			and .rate > 0 and (.seen | type) == "string"
		  then (.seen | sub("\\.[0-9]+Z$"; "Z") | try fromdateiso8601 catch 0) as $seen
			| if $seen > $since and $seen < $until
			  then { rate, least: (.unpriced == true) } else null end
		  else null end' "$rent" 2>/dev/null) || rented=null
fi

judged=$(jq -c --arg realm "$realm" --argjson rented "${rented:-null}" \
	--argjson fewest "$fewest" --argjson now "$now" --argjson recent "$recent" '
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
	(.to | if type == "string"
		then (sub("\\.[0-9]+Z$"; "Z") | try fromdateiso8601 catch 0) else 0 end) as $to
	| " · over the last \(.hours) hours, \(.readings) readings" as $over
	| if $now - $to > $recent then
		{ why: "the newest reading of the last \(.hours) hours is more than \($recent / 60 | floor) minutes old" }
	elif .readings < $fewest then
		{ more: false, line: ("\($realm) · only \(.readings) of the last \(.hours) hours\u0027 "
			+ "minutes were read, too few to say how many machines the work needed") }
	elif ((.mean.ready // 0) | round) <= 0 then
		{ more: false, line: "\($realm) · no paid machine was up\($over)" }
	elif (.mean.measured // 0) <= 0 or (.mean.cores // 0) <= 0 then
		{ why: "no machine that was up said its cores" }
	else
		(.mean.cores / .mean.measured) as $each
		| (.mean.ready | round) as $ready
		# Those up that said no cores, on average: each is counted as needed.
		| ([.mean.ready - .mean.measured, 0] | max | round) as $unsaid
		| ([(.busiest.cores_busy / ($full * $each) | ceil),
			(.mean.sessions / $sessions | ceil)] | max + $beside + $unsaid) as $needed
		| ($ready - $needed > $margin) as $more
		# The minute alone, and nothing where what was kept is no time, so
		# no text a kept line holds is sent on or shown.
		| (.busiest.at | if type == "string" then
				(capture("T(?<h>[0-9]{2}:[0-9]{2})") // null | if . then " (\(.h)Z)" else "" end)
			else "" end) as $at
		# The count first, as what he reads it for, then the money, then
		# what the count was worked out from.
		| ("\($realm) · \($ready) paid machines were up and the work needed "
			+ "\($needed) ("
			+ (if $more then "\($ready - $needed) more than needed"
				else "no more than needed" end)
			+ ")") as $count
		| (if $rented == null then ""
			else "; all that is rented costs "
				+ (if $rented.least then "at least " else "" end)
				+ "\($rented.rate | dollars) an hour, "
				+ "\($rented.rate * 24 | dollars) a day" end) as $costs
		| ("\($over), the busiest minute\($at) had "
			+ "\(.busiest.cores_busy | round) of \(.busiest.cores) cores busy and "
			+ "there were \(.mean.sessions | round) sessions on average; "
			+ "\($beside) of the \($needed) are kept spare"
			+ (if $unsaid > 0
				then ", with \($unsaid) that said no cores counted as needed"
				else "" end)) as $from
		| {
			more: $more,
			title: "\($ready - $needed) paid machines more than the work needs",
			line: ($count + $costs + $from),
			shown: ($count + $from)
		}
	end' <<<"$stretch")
if [[ -z "$judged" ]]; then
	echo "tells-unneeded: the read of the last $hours hours was no reading," \
		"so nothing is judged" >&2
	exit 1
fi

why=$(jq -r '.why // empty' <<<"$judged")
if [[ -n "$why" ]]; then
	echo "tells-unneeded: $why, so nothing is judged" >&2
	exit 1
fi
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
