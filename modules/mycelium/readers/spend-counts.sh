#!/usr/bin/env bash
# Reads what the account's AI use has cost, for the spend reader
# (spend.nix), from what spend-watch already keeps and nothing else: it
# starts no pass of the watch, reads no history and writes nothing of
# the watch's. sense-reader runs it as `spend-counts read` through a
# wrapper that adds the machine's word and the watch's runtime folder,
# hands it the wanted units on its input, a JSON line each as
# `{"unit", "fields"}`, and takes on its output what each holds now, a
# JSON line each as `{"unit", "fields"}`.
#
# A unit is `spend/WORD`, the whole account, or `spend/WORD/hyphae/TAG`,
# one hypha by the last part of its id. Each is said with `today` and
# `month`: the dollars spent since the local day began and since the
# month's first day, cut down to a whole number, so the count moves
# only when a dollar does and the node, which tells a cell what
# changed, tells it no oftener. `spend/WORD/hyphae` alone is above
# every hypha and names none, so it is read as nothing.
#
# The account is read from the watch's socket, FOLDER/socket, by its
# `tally` ask, which the watch answers from what its last pass summed:
# `today/budget` and `this-month/budget`, of which only the total is
# kept. Each ask is one connection, closed once answered and given two
# seconds from outside, as the watch's own command line asks
# (../../spend-watch/src/cli/cut.rs). An answer is taken only where the
# pass that summed it is at most eleven minutes old, the watch's own
# bar for a pass that still stands (its daemon.rs, FAILING), and summed
# the days the period holds now, so a pass from before midnight is not
# said as today.
#
# A hypha is read from FOLDER/collection.json, its `questsOver`, by
# every id there whose last part is TAG, summed: what the sessions on
# that hypha spent, with the runs they started. The watch says of that
# figure that it is whole only where it reads each session that served
# the hypha, that a hypha it doesn't name is not thereby one that spent
# nothing, and that it holds none of a hypha under it. So a hypha's
# count is a floor: a line it crosses was crossed, one it hasn't may
# have been, a hypha the watch names nothing of is said 0 as that
# floor, and a ramus is counted apart, under its own tag. The file is
# taken only where it was written today and within those eleven
# minutes, isn't a watch on hold's, says how far back it names, and
# FOLDER/status.json's heartbeat, which a watch that lives says again
# each half minute, is at most two minutes old.
#
# What can't be read is unsaid, never said as it last stood. With
# nothing said it ends 69 where the watch gave no answer and wrote no
# file, and 75 where what it holds is too old to say, which the reader
# takes as a host unread and gives a watch that is starting its time
# (../sense-reader/src/away.rs); with some said and some not, 1.
#
# Usage: spend-counts read WORD FOLDER
#
# Asked otherwise it ends 64 and reads nothing. Its help takes the shape
# every command of ours does (docs/commands.md), by hand.
set -Eeuo pipefail
trap 'exit 75' ERR

case "${1:-}" in
-h | --help)
	cat <<'EOF'
mycelium-spend-counts  read what AI use has cost, in whole dollars

  Reads each unit named on its input, one JSON line a
  unit, from what spend-watch keeps in FOLDER, and says
  each as a JSON line with today and month in whole
  dollars. spend/WORD is the whole account, read from
  the watch's socket; spend/WORD/hyphae/TAG is one
  hypha, read from collection.json as a floor: the
  watch may not read every session that served it, and
  a ramus is counted under its own tag. A figure older
  than eleven minutes is unsaid. The spend reader runs
  it.

USAGE
  mycelium-spend-counts read WORD FOLDER

EXAMPLES
  mycelium-spend-counts read kestrel /run/user/1000/spend-watch

EXIT
  0     every unit was read
  1     some were read
  64    asked wrongly: not read, a word and a folder
  69    none was read: the watch gave no answer
  75    none was read: what the watch holds is too old
EOF
	exit 0
	;;
*) ;;
esac

if [[ $# -ne 3 || $1 != read || ! $2 =~ ^[a-z][a-z0-9-]{0,31}$ || -z $3 ]]; then
	echo "spend-counts: asked as other than its usage: mycelium-spend-counts read WORD FOLDER" >&2
	exit 64
fi
word=$2
folder=$3
# How old a pass may be and still be how spend stands, and a heartbeat
# and still be a watch that lives, in seconds.
stands=660
lives=120
now=$(date +%s)
today=$(date -d "@$now" +%F)
# A local day as the watch numbers one: days since 1970-01-01.
day() {
	local at
	at=$(date -u -d "$1" +%s)
	echo $((at / 86400))
}
to=$(day "$today")
first=$(day "${today%-*}-01")

# What is wanted: whether the account, and each hypha's tag, once.
wanted=$(jq -r --arg word "$word" '
	(.unit | split("/")) as $parts
	| select($parts[0] == "spend" and $parts[1] == $word)
	| if ($parts | length) == 2 then "account"
	  elif ($parts | length) == 4 and $parts[2] == "hyphae"
	    and ($parts[3] | test("^[A-Z0-9]{1,32}$")) then $parts[3]
	  else empty end
' | awk '!seen[$0]++')
[ -n "$wanted" ] || exit 0

asks=0
said=0
# Why nothing could be said: 69 while the watch has answered nothing,
# 75 once something it holds was too old.
why=69

# The whole dollars the watch's last pass summed for the report $1,
# whose days are $2 to $3; `away` where the watch gave no answer, and
# `old` where it told no tally that stands.
tally() {
	local answer dollars
	answer=$(printf '{"id":1,"ask":"tally","report":"%s"}\n' "$1" |
		timeout 2 socat -t2 - "UNIX-CONNECT:$folder/socket" 2>/dev/null |
		head -n 1 | head -c 1048576) || answer=""
	if [ -z "$answer" ]; then
		echo away
		return 0
	fi
	dollars=$(jq -r --argjson now "$now" --argjson stands "$stands" \
		--argjson from "$2" --argjson to "$3" '
		.tally
		| select(type == "object")
		| select((.total | type) == "number" and .total >= 0 and .total < 1e9)
		| select((.at | type) == "number" and .at <= $now + 1 and $now - .at <= $stands)
		| select(.from == $from and .to == $to)
		| .total | floor
	' <<<"$answer" 2>/dev/null) || dollars=""
	echo "${dollars:-old}"
}

if grep -qx account <<<"$wanted"; then
	asks=$((asks + 1))
	spent=$(tally today/budget "$to" "$to")
	month=$(tally this-month/budget "$first" "$to")
	if [[ $spent =~ ^[0-9]+$ && $month =~ ^[0-9]+$ ]]; then
		jq -cn --arg unit "spend/$word" --argjson today "$spent" --argjson month "$month" \
			'{unit: $unit, fields: {today: $today, month: $month}}'
		said=$((said + 1))
	else
		[[ $spent == away && $month == away ]] || why=75
		echo "spend-counts: the watch told no tally that stands for today and the month" >&2
	fi
fi

tags=$(grep -vx account <<<"$wanted" || true)
if [ -n "$tags" ]; then
	hyphae=$(wc -l <<<"$tags")
	asks=$((asks + hyphae))
	collection=$folder/collection.json
	status=$folder/status.json
	written=0
	wrote=""
	if [ -r "$collection" ] && [ -r "$status" ]; then
		why=75
		written=$(stat -c %Y "$collection")
		wrote=$(date -d "@$written" +%F)
	fi
	# Written today and within the time a pass stands, by a watch whose
	# heart still beats.
	if [ "$written" -gt 0 ] && [ $((now - written)) -le "$stands" ] &&
		[ "$wrote" = "$today" ] &&
		jq -e --argjson now "$now" --argjson lives "$lives" \
			'(.heartbeat | type) == "number" and $now - .heartbeat <= $lives' \
			"$status" >/dev/null 2>&1; then
		lines=$(jq -c --arg word "$word" --arg tags "$tags" '
			select(.hold != true and .questsOverNames == "month"
				and (.questsOver | type) == "object")
			| .questsOver as $over
			| ($tags | split("\n"))[] as $tag
			| [$over | to_entries[] | select(.key | split("-") | last == $tag) | .value]
			| {
				unit: "spend/\($word)/hyphae/\($tag)",
				fields: {
					today: (map(.today.dollars) | add // 0 | floor),
					month: (map(.month.dollars) | add // 0 | floor)
				}
			}
		' "$collection" 2>/dev/null) || lines=""
		if [ -n "$lines" ]; then
			printf '%s\n' "$lines"
			said=$((said + hyphae))
			hyphae=0
		fi
	fi
	[ "$hyphae" -eq 0 ] ||
		echo "spend-counts: the watch's collection holds no figures that stand for $hyphae hyphae" >&2
fi

if [ "$said" -ge "$asks" ]; then
	exit 0
elif [ "$said" -gt 0 ]; then
	exit 1
fi
exit "$why"
