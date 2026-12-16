#!/usr/bin/env bash
# Says how many of a realm's machines that cost money the work of the
# last two hours needed, beside how many were up and what all that is
# rented costs, as one record the hour's line and the telling of too many
# both read, so the two never work it out apart.
#
# Usage: needed.sh MYCELIUM REALM
#
# MYCELIUM is the program and REALM the realm read. The two hours are
# read as `mycelium balance --hours 2 -o json` says them, from the lines
# kept each minute, so no node is asked.
#
# What the work needed is worked out here each hour, never a number set by
# hand: the machines the busiest minute's busy cores would fill, a machine
# full at half the cores a machine has on average, or the machines the
# sessions held on average would at forty a machine, whichever is more,
# and two beside them for work that arrives before a machine can start.
# The readings keep no busiest minute of sessions, so theirs is the two
# hours' mean. A machine that was up and didn't say its cores is counted
# as needed, so a fact that is missing never reads as a machine to spare.
# More than two past that, by the whole numbers the line says, is more
# than the work needed.
#
# Busy cores alone say nothing of runs that wait to be placed, and a
# realm's machines stood half idle beside 44 such runs while this said
# eleven of them weren't needed (16 Dec 2026). So where the readings say
# `needed`, the most the work took and held waiting together at one
# reading, the machines are worked out from its cores in the busiest
# minute's place, and the line says how many of them were runs waiting
# for want of a machine. It is read only as a number no less than the
# busiest minute's busy cores: said by an older build not at all, or in
# any other way, the count is worked out as it was, so a word this
# doesn't know never lowers it.
#
# Half, since the cores a machine rented today says are its processors,
# two threads to a core, so past half of them no run has a core to
# itself: what a session ran beside 58 busy of 96 took 2.3 times what it
# took beside 32 (16 Dec 2026, one machine). It is the load at which the
# door a cloud machine keeps before its runs, which another repository
# holds, turns a run away, so a machine this counts full takes no more.
# A machine with one thread to a core is counted full early, which keeps
# a machine and never drops one. The forty sessions, the two beside, the
# two past and the two hours are those a replay of two days' readings
# ran no minute short on with a machine counted fuller than half, where
# the need is never more than it is here.
#
# Where spend-watch keeps what is rented on this machine, that is what
# all of it costs an hour and a day; where it keeps none, or can't say
# the rate now, no dollars are said rather than a guess. A rate is now's
# while the sample it is of was seen in the last hour: the file is
# rewritten only as it changes, so a watch that stopped leaves its last
# rate there for good. A rate that leaves out something the watch has no
# price for is said as the least it costs.
#
# The record it prints, in one line of JSON: `more`, whether more were up
# than the work needed; `line`, the whole of it as a person reads it, the
# realm first; `needs`, the count and the cost alone, to follow an hour's
# own line, where there is a count to say; `shown`, the line with no
# dollars in it, and `title`, for a notice, where one was judged.
#
# Readings that stopped more than ten minutes ago, a read that says
# nothing and a stretch whose machines didn't say their cores are faults:
# each ends as a failure, said why, and prints nothing. Fewer than half
# the stretch's minutes read, with the newest still fresh, is a machine
# that hasn't been up long: the busiest of a few readings says less than
# the work wanted, so the record says so and judges nothing. A stretch in
# which no paid machine was up says that.
#
# Asked with fewer words than its usage it ends 64 and reads nothing.
#
# Its help takes the shape every command of ours does (docs/commands.md),
# by hand.
set -euo pipefail

case "${1:-}" in
-h | --help)
	cat <<'EOF'
mycelium-says-needed  say how many machines work needed

  Reads the last two hours of a realm's machines that cost
  money and works out how many the work needed: what its
  busiest minute, or the most it took and held waiting,
  would fill, a machine full at half its cores, and two
  beside. Prints that,
  how many were up and what is rented in one record of
  JSON. The hour's line and the telling of too many read
  it.

USAGE
  mycelium-says-needed MYCELIUM REALM

EXAMPLES
  mycelium-says-needed mycelium home

EXIT
  0     the record was printed
  1     nothing could be judged: readings that stopped, a
        read that said nothing or no cores said
  64    asked wrongly: fewer words than its usage
  else  mycelium's own code, where it couldn't read them
EOF
	exit 0
	;;
*) ;;
esac

if (($# < 2)); then
	echo "says-needed: asked with $# words, fewer than its usage:" \
		"mycelium-says-needed MYCELIUM REALM" >&2
	exit 64
fi
mycelium=$1 realm=$2

# The stretch judged, and the fewest of its minutes that must have been
# read: half of them.
hours=2
fewest=$((hours * 30))
# How old the newest reading may be before the readings have stopped.
recent=600
# How old a rate's sample may be, as long as the watch itself keeps one,
# and how far ahead of this clock its time may read.
fresh=3600
ahead=300

stretch=$("$mycelium" --realm "$realm" balance --hours "$hours" -o json)
if [[ -z "$stretch" ]]; then
	echo "says-needed: the read of the last $hours hours said nothing," \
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
	0.5 as $full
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
		("only \(.readings) of the last \(.hours) hours\u0027 "
			+ "minutes were read, too few to say how many machines the work needed") as $few
		| { more: false, line: "\($realm) · \($few)", needs: $few }
	elif ((.mean.ready // 0) | round) <= 0 then
		{ more: false, line: "\($realm) · no paid machine was up\($over)" }
	elif (.mean.measured // 0) <= 0 or (.mean.cores // 0) <= 0 then
		{ why: "no machine that was up said its cores" }
	else
		(.mean.cores / .mean.measured) as $each
		| (.mean.ready | round) as $ready
		# Those up that said no cores, on average: each is counted as needed.
		| ([.mean.ready - .mean.measured, 0] | max | round) as $unsaid
		# The most the work took and held waiting together, where that is
		# said as cores past those busy in the busiest minute, and how many
		# of them waited: none where that is no number within them.
		| .busiest.cores_busy as $busy
		| (.needed | if type == "object" and (.cores | type) == "number" and .cores > $busy
			then . else null end) as $most
		| (if $most then $most.cores else $busy end) as $took
		| ($most | if . and (.unplaced | type) == "number" and .unplaced > 0
				and .unplaced <= .cores
			then .unplaced | round else 0 end) as $waited
		| ([($took / ($full * $each) | ceil),
			(.mean.sessions / $sessions | ceil)] | max + $beside + $unsaid) as $needed
		| ($ready - $needed > $margin) as $more
		# The minute alone, and nothing where what was kept is no time, so
		# no text a kept line holds is sent on or shown.
		| def minute: if type == "string" then
				(capture("T(?<h>[0-9]{2}:[0-9]{2})") // null | if . then " (\(.h)Z)" else "" end)
			else "" end;
		(.busiest.at | minute) as $at
		# The count first, as what he reads it for, then the money, then
		# what the count was worked out from.
		| ("\($ready) paid machines were up and the work needed "
			+ "\($needed) ("
			+ (if $more then "\($ready - $needed) more than needed"
				else "no more than needed" end)
			+ ")") as $count
		| (if $rented == null then ""
			else "; all that is rented costs "
				+ (if $rented.least then "at least " else "" end)
				+ "\($rented.rate | dollars) an hour, "
				+ "\($rented.rate * 24 | dollars) a day" end) as $costs
		| (if $most then "at its most\($most.at | minute) the work took "
				+ "\($most.cores | round) cores, "
				+ (if $waited > 0
					then "\($waited) of them runs waiting for want of a machine, " else "" end)
				+ "and "
			else "the busiest minute\($at) had "
				+ "\(.busiest.cores_busy | round) of \(.busiest.cores) cores busy and "
			end) as $worked
		| ("\($over), \($worked)"
			+ "there were \(.mean.sessions | round) sessions on average; "
			+ "\($beside) of the \($needed) are kept spare"
			+ (if $unsaid > 0
				then ", with \($unsaid) that said no cores counted as needed"
				else "" end)) as $from
		| {
			more: $more,
			title: "\($ready - $needed) paid machines more than the work needs",
			line: ("\($realm) · " + $count + $costs + $from),
			needs: ("over the last \(.hours) hours " + $count + $costs),
			shown: ("\($realm) · " + $count + $from)
		}
	end' <<<"$stretch")
if [[ -z "$judged" ]]; then
	echo "says-needed: the read of the last $hours hours was no reading," \
		"so nothing is judged" >&2
	exit 1
fi

why=$(jq -r '.why // empty' <<<"$judged")
if [[ -n "$why" ]]; then
	echo "says-needed: $why, so nothing is judged" >&2
	exit 1
fi
printf '%s\n' "$judged"
