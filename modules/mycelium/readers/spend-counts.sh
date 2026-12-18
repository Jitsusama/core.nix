#!/usr/bin/env bash
# Reads what the account's AI use has cost the realm, for the spend
# reader (spend.nix), from what spend-watch already keeps and nothing
# else: it starts no pass of the watch, reads no history and writes
# nothing of the watch's. sense-reader runs it as `spend-counts read`
# through a wrapper that adds the machine's word, the watch's runtime
# folder, the folder of the realm's hyphae and the realm's name,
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
# `today/budget` and `this-month/budget`. The watch sums every session
# under the account and knows no realm, so a total holds what the
# person's own money paid for beside what the realm's did. A tally cut
# by budget names which of its budgets are the person's own, under
# `own`, and what is said is the total less those budgets' dollars: a
# budget no one declared counts as the realm's, and a tally with no
# `own`, as a watch from before it tells one, is unsaid, since nothing
# then says whose its dollars are. Each ask is one connection, closed
# once answered and given
# three seconds from outside, two of them for the answer, as the
# watch's own command line asks (../../spend-watch/src/cli/cut.rs),
# and an answer in hand is kept however the connection then ended. An
# answer is taken only where the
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
# floor, and a ramus is counted apart, under its own tag. Only an id
# shaped as a hypha's is counted, letters, a date's eight digits and
# TAG, since the ids are what sessions' logs said, and a span that
# holds no sound number leaves its hypha unsaid.
#
# The watch names a hypha of any realm the account's sessions served,
# so a hypha is said only where it is shown to be REALM's: HYPHAE holds
# a folder named by its id whose README.md says, in its front matter
# and on one line alone, `realm: REALM`. A harness keeps each realm's
# hyphae in a folder of that realm's own and marks each with its
# realm, so an id with no such folder, or one whose README says no
# realm, another or more than one, is counted under no tag, and a tag
# with no id so shown is unsaid: neither that such a hypha is nor what
# it cost is told a cell of this realm.
#
# The file says nothing of when it was written or which day it is of,
# and the watch writes it again only when its text differs, so its own
# age says nothing either. What vouches for it is the watch's order in
# a pass (its daemon.rs): the file is written first and the pass's
# tallies are answered with only after. So the tally of today is asked
# first, and where it stands, summed within eleven minutes over
# today, the file read after it is that pass's or a later one's. It is
# taken then only where it isn't a watch on hold's and says how far
# back it names.
#
# What can't be read is unsaid, never said as it last stood. With
# nothing said it ends 69 where the watch gave no answer, and 75 where
# it answered and what it holds can't be said, which the reader takes
# as a host unread and gives a watch that is starting its time
# (../sense-reader/src/away.rs); with some said and some not, 1. A
# fault of its own ends 70 with the line it failed at, so it is never
# read as a watch that is starting.
#
# Usage: spend-counts read WORD FOLDER HYPHAE REALM
#
# Asked otherwise it ends 64 and reads nothing. Its help takes the shape
# every command of ours does (docs/commands.md), by hand.
set -Eeuo pipefail
trap 'echo "spend-counts: failed at its line $LINENO, a fault of its own" >&2; exit 70' ERR

case "${1:-}" in
-h | --help)
	cat <<'EOF'
mycelium-spend-counts  read the spend on AI use, in dollars

  Reads each unit named on its input, one JSON line a
  unit, from what spend-watch keeps in FOLDER, and says
  each as a JSON line with today and month in whole
  dollars. spend/WORD is the whole account, read from
  the watch's socket, less what the person's own
  budgets paid; spend/WORD/hyphae/TAG is one hypha,
  read from collection.json as a floor: the watch may
  not read every session that served it, and a ramus
  is counted under its own tag. A hypha is said only
  where HYPHAE holds its folder and its README says
  realm: REALM. A figure older than eleven minutes is
  unsaid. The spend reader runs it.

USAGE
  mycelium-spend-counts read WORD FOLDER HYPHAE REALM

EXAMPLES
  mycelium-spend-counts read kestrel /watch /hyphae work

EXIT
  0     every unit was read
  1     some were read
  64    asked wrongly: see USAGE
  69    none was read: the watch gave no answer
  70    none was read: a fault of its own
  75    none was read: what the watch holds is too old
EOF
	exit 0
	;;
*) ;;
esac

if [[ $# -ne 5 || $1 != read || ! $2 =~ ^[a-z][a-z0-9-]{0,31}$ || -z $3 || -z $4 ||
	! $5 =~ ^[A-Za-z0-9_-]+$ ]]; then
	echo "spend-counts: asked as other than its usage:" \
		"mycelium-spend-counts read WORD FOLDER HYPHAE REALM" >&2
	exit 64
fi
word=$2
folder=$3
hyphae_at=$4
realm=$5
# How old a pass may be and still be how spend stands, in seconds.
stands=660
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
spent=""
# Why nothing could be said: 69 while the watch has answered nothing,
# 75 once it answered and what it holds can't be said.
why=69

# The whole dollars the watch's last pass summed for the report $1,
# whose days are $2 to $3, less what its own budgets paid; `away`
# where the watch gave no answer, `old` where it told no tally that
# stands, and `whose` where that tally doesn't say which budgets are
# the person's own or says one it holds no sound dollars for. The
# first line it answers is kept however socat then ends, so a watch
# slow to hang up, which the bound then stops, loses no answer already
# in hand. A sum of dollars may fall a hair under a whole one it
# equals, so what is cut down is the sum and a billionth.
tally() {
	local answer dollars
	answer=$({
		printf '{"id":1,"ask":"tally","report":"%s"}\n' "$1" |
			timeout 3 socat -t2 - "UNIX-CONNECT:$folder/socket" 2>/dev/null || true
	} | head -n 1 | head -c 1048576) || answer=""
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
		| if (.own | type) == "array" and (.names | type) == "array"
		    and (.own | all(type == "string")) then
		    .own as $own
		    | [.names[] | select(type == "array")
		        | select(.[0] as $name | any($own[]; . == $name)) | .[1]] as $theirs
		    | if ($theirs | length) == ($own | length)
		        and ($theirs | all(type == "number" and . >= 0)) then
		        .total - ($theirs | add // 0)
		        | if . < 0 then 0 else . + 1e-9 | floor end
		      else "whose" end
		  else "whose" end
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
		if [[ $spent == whose || $month == whose ]]; then
			echo "spend-counts: the watch's tally doesn't say which budgets are the person's own" >&2
		else
			echo "spend-counts: the watch told no tally that stands for today and the month" >&2
		fi
	fi
fi

tags=$(grep -vx account <<<"$wanted" || true)
if [ -n "$tags" ]; then
	hyphae=$(wc -l <<<"$tags")
	asks=$((asks + hyphae))
	# The pass the collection is of: today's tally, asked before the
	# file is read, and asked here where the account wasn't wanted.
	[ -n "$spent" ] || spent=$(tally today/budget "$to" "$to")
	lines=""
	if [[ $spent =~ ^[0-9]+$ ]]; then
		why=75
		# Each id of a wanted tag shown to be the realm's: a folder of
		# the realm's hyphae named by it, whose README's front matter
		# says the realm on one line alone, read in its first 8 kB.
		shown=$(while IFS= read -r tag; do
			find "$hyphae_at" -mindepth 1 -maxdepth 1 -type d -name "*-$tag" 2>/dev/null || true
		done <<<"$tags" | sort | while IFS= read -r at; do
			id=${at##*/}
			[[ $id =~ ^[A-Z]+-[0-9]{8}-[A-Z0-9]{1,32}$ ]] || continue
			says=$(head -c 8192 "$at/README.md" 2>/dev/null | tr -d '\0' | awk '
				NR == 1 { front = ($0 == "---"); next }
				!front || closed { next }
				$0 == "---" { closed = 1; next }
				/^realm:/ { said++; sub(/^realm:[ \t]*/, ""); sub(/[ \t]+$/, ""); realm = $0 }
				END { if (closed && said == 1) print realm }
			') || says=""
			if [[ $says == "$realm" ]]; then
				printf '%s\n' "$id"
			fi
		done) || shown=""
		lines=$(jq -c --arg word "$word" --arg tags "$tags" --arg shown "$shown" '
			def sound:
				type == "object"
				and (.today | type) == "object" and (.month | type) == "object"
				and (.today.dollars | type) == "number" and .today.dollars >= 0
				and (.month.dollars | type) == "number" and .month.dollars >= 0;
			select(.hold != true and .questsOverNames == "month"
				and (.questsOver | type) == "object")
			| .questsOver as $over
			| ($shown | split("\n") | map(select(. != ""))) as $shown
			| ($tags | split("\n"))[] as $tag
			| [$shown[] | select(test("^[A-Z]+-[0-9]{8}-" + $tag + "$"))] as $ids
			| select($ids != [])
			| [$ids[] as $id | $over | to_entries[] | select(.key == $id) | .value] as $spans
			| select($spans | map(sound) | all)
			| {
				today: ($spans | map(.today.dollars) | add // 0 | floor),
				month: ($spans | map(.month.dollars) | add // 0 | floor)
			} as $fields
			| select($fields.today < 1e9 and $fields.month < 1e9)
			| {unit: "spend/\($word)/hyphae/\($tag)", fields: $fields}
		' "$folder/collection.json" 2>/dev/null) || lines=""
	elif [[ $spent != away ]]; then
		why=75
	fi
	if [ -n "$lines" ]; then
		printf '%s\n' "$lines"
		told=$(wc -l <<<"$lines")
		said=$((said + told))
		hyphae=$((hyphae - told))
	fi
	[ "$hyphae" -eq 0 ] ||
		echo "spend-counts: $hyphae hyphae are unsaid: not shown to be the realm's here, or the" \
			"watch's collection holds no figures that stand for them" >&2
fi

if [ "$said" -ge "$asks" ]; then
	exit 0
elif [ "$said" -gt 0 ]; then
	exit 1
fi
exit "$why"
