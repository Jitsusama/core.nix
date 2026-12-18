#!/usr/bin/env bash
# Reads what the account's AI use has cost the realm, for the spend
# reader (spend.nix), from what spend-watch already keeps and nothing
# else: it starts no pass of the watch, reads no history and writes
# nothing of the watch's. sense-reader runs it as `spend-counts read`
# through a wrapper that adds the machine's word, the watch's runtime
# folder, the folder of the realm's hyphae, the realm's name and the
# name of each budget the machine declares as money that isn't the
# person's own, hands it the wanted units on its input, a JSON line
# each as `{"unit", "fields"}`, and takes on its output what each holds
# now, a JSON line each as `{"unit", "fields"}`.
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
# by budget names each budget with its dollars, and what is said is
# the dollars of the budgets named in BUDGET and of no other: one the
# machine declares as the person's own is left out, and so is one a
# session's log names that the machine declares nowhere, nobody
# having said whose it is. So the count is a floor where a budget
# nobody declared paid for the realm's work, and with no BUDGET the
# account is unsaid, the machine declaring no money as the realm's.
# A total may hold dollars no budget is named for; they are nobody's
# here, and count as another budget's.
# Each ask is one connection, closed once answered and given three
# seconds from outside, two of them for the answer, as the watch's own
# command line asks (../../spend-watch/src/cli/cut.rs), and an answer
# in hand is kept however the connection then ended. An answer is
# taken only where the pass that summed it is at most eleven minutes
# old, the watch's own bar for a pass that still stands (its
# daemon.rs, FAILING), and summed the days the period holds now, so a
# pass from before midnight is not said as today.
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
# and on one line alone, `realm: REALM`, read as mycelium's node reads
# that line where it judges what leaves a machine
# (../../../mycelium/src/node/document/front.rs): in the README's
# first mebibyte, the space around the word and at each line's end
# left off, and nothing shown by a README that holds a NUL or is a
# link. One difference is kept: the node shows nothing of front
# matter that is no UTF-8, and this reads its bytes. A harness
# keeps each realm's hyphae in a folder of that realm's own and marks
# each with its realm, so an id with no such folder, or one whose
# README says no realm, another or more than one, is counted under no
# tag, and a tag with no id so shown is unsaid: neither that such a
# hypha is nor what it cost is told a cell of this realm. The mark is
# proof against nothing that can write in HYPHAE: whoever lays a
# folder there by another hypha's id, with a README of its own, is
# told that hypha's figure in a month only the realm's budgets paid
# in. A cell in no fence can ask the watch as much itself; a machine
# that opens spend to others trusts what writes in that folder.
#
# Nor is a hypha's figure cut by budget: the watch names a hypha with
# every dollar its sessions spent, the person's own among them
# (../../spend-watch/AGENTS.md). So no hypha is said in a month whose
# tally holds a cent of a budget that isn't named in BUDGET, since any
# hypha's figure might then hold it. With no BUDGET that is every
# month anything was paid in.
#
# The file says nothing of when it was written or which day it is of,
# and the watch writes it again only when its text differs, so its own
# age says nothing either. What vouches for it is the watch's order in
# a pass (its daemon.rs): the file is written first and the pass's
# tallies are answered with only after. So the tally of today is asked
# first, and where it stands, summed within eleven minutes over
# today, the file read after it is that pass's or a later one's. It is
# taken then only where it isn't a watch on hold's and says how far
# back it names. A later one's is the gap this leaves: a round that
# falls between a pass writing its file and answering with its
# tallies reads the next pass's figures under this pass's tallies, so
# the first cent another budget pays in a month can sit in a hypha's
# count for that one round. Closing it needs the file to say which
# pass wrote it, which is the watch's to add.
#
# What can't be read is unsaid, never said as it last stood. With
# nothing said it ends 69 where the watch gave no answer, and 75 where
# it answered and what it holds can't be said, which the reader takes
# as a host unread and gives a watch that is starting its time
# (../sense-reader/src/away.rs); with some said and some not, 1. What
# is unsaid for good is no failure to read and counts in none of
# those: the account with no BUDGET, a hypha not shown to be the
# realm's, and every hypha in a month a budget not the realm's paid
# in. Each is said on the error stream and what else was asked decides
# how the program ends, so a want that will never be answered doesn't
# have every round of the reader read as one that failed. A fault of
# its own ends 70 with the line it failed at, so it is never read as a
# watch that is starting.
#
# Usage: spend-counts read WORD FOLDER HYPHAE REALM [BUDGET...]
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
  dollars. spend/WORD is the account, read from the
  watch's socket: what each BUDGET paid, the budgets
  that aren't the person's own, and no other.
  spend/WORD/hyphae/TAG is one hypha, read from
  collection.json as a floor: the watch may not read
  every session that served it, and a ramus is counted
  under its own tag. A hypha is said only where HYPHAE
  holds its folder and its README says realm: REALM,
  and in no month another budget paid in. A figure
  older than eleven minutes is unsaid. The spend reader
  runs it.

USAGE
  mycelium-spend-counts read WORD FOLDER HYPHAE REALM
      [BUDGET...]

EXAMPLES
  mycelium-spend-counts read kestrel /watch /hyphae work
  mycelium-spend-counts read kestrel /w /h work proxy

EXIT
  0     every unit that can be said was read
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

asked_wrongly() {
	echo "spend-counts: asked as other than its usage:" \
		"mycelium-spend-counts read WORD FOLDER HYPHAE REALM [BUDGET...]" >&2
	exit 64
}
if [[ $# -lt 5 || $1 != read || ! $2 =~ ^[a-z][a-z0-9-]{0,31}$ || -z $3 || -z $4 ||
	! $5 =~ ^[A-Za-z0-9_-]+$ ]]; then
	asked_wrongly
fi
word=$2
folder=$3
hyphae_at=$4
realm=$5
shift 5
for budget in "$@"; do
	[ -n "$budget" ] || asked_wrongly
done
# The budgets whose dollars are the realm's, as a JSON list.
budgets=$(jq -cn '$ARGS.positional' --args "$@")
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
tags=$(grep -vx account <<<"$wanted" || true)
account=0
if grep -qx account <<<"$wanted"; then
	account=1
	if [ "$#" -eq 0 ]; then
		account=0
		echo "spend-counts: the account is unsaid: this machine declares no budget" \
			"that isn't the person's own" >&2
	fi
fi
[[ $account == 1 || -n $tags ]] || exit 0

# What the watch's last pass summed for the report $1, whose days are
# $2 to $3: the whole dollars the realm's budgets paid, then `ours`
# where no other budget paid a cent and `others` where one did, or
# where the total holds a cent no budget is named for. `away`
# where the watch gave no answer, `old` where it told no tally that
# stands, and `names` where that tally's budgets can't be read: a name
# that is no word, dollars that are no count, or more of them than the
# total. The first line it answers is kept however socat then ends, so
# a watch slow to hang up, which the bound then stops, loses no answer
# already in hand. A sum of dollars may fall a hair under a whole one
# it equals, so what is cut down is the sum and a billionth.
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
		--argjson from "$2" --argjson to "$3" --argjson budgets "$budgets" '
		def sum: add // 0;
		.tally
		| select(type == "object")
		| select((.total | type) == "number" and .total >= 0 and .total < 1e9)
		| select((.at | type) == "number" and .at <= $now + 1 and $now - .at <= $stands)
		| select(.from == $from and .to == $to)
		| .total as $total
		| if (.names | type) == "array" and (.names | all(
		      type == "array" and (.[0] | type) == "string"
		      and (.[1] | type) == "number" and .[1] >= 0)) then
		    ([.names[] | select(.[0] as $name | any($budgets[]; . == $name)) | .[1]] | sum)
		      as $ours
		    | ([.names[] | select(.[0] as $name | all($budgets[]; . != $name)) | .[1]] | sum)
		      as $others
		    | if $ours + $others <= $total + 0.01 then
		        (if $others >= 0.005 or $total - $ours >= 0.005 then "others" else "ours" end)
		          as $whose
		        | "\($ours + 1e-9 | floor) \($whose)"
		      else "names" end
		  else "names" end
	' <<<"$answer" 2>/dev/null) || dollars=""
	echo "${dollars:-old}"
}

asks=0
said=0
# Why nothing could be said: 69 while the watch has answered nothing,
# 75 once it answered and what it holds can't be said.
why=69
# Both tallies, today's first, since it vouches for the file a hypha
# is read from; the month's says the account's month and whether a
# hypha may be said at all.
sound='^([0-9]+) (ours|others)$'
spent=$(tally today/budget "$to" "$to")
month=$(tally this-month/budget "$first" "$to")
stand=0
others=0
if [[ $spent =~ $sound ]]; then
	spent=${BASH_REMATCH[1]}
	[[ ${BASH_REMATCH[2]} == ours ]] || others=1
	if [[ $month =~ $sound ]]; then
		month=${BASH_REMATCH[1]}
		[[ ${BASH_REMATCH[2]} == ours ]] || others=1
		stand=1
	fi
fi
if [ "$stand" -eq 0 ]; then
	[[ $spent == away && $month == away ]] || why=75
	if [[ $spent == names || $month == names ]]; then
		echo "spend-counts: the watch's tally names no sound dollars by budget" >&2
	else
		echo "spend-counts: the watch told no tally that stands for today and the month" >&2
	fi
fi

if [ "$account" -eq 1 ]; then
	asks=$((asks + 1))
	if [ "$stand" -eq 1 ]; then
		jq -cn --arg unit "spend/$word" --argjson today "$spent" --argjson month "$month" \
			'{unit: $unit, fields: {today: $today, month: $month}}'
		said=$((said + 1))
	fi
fi

if [[ -n $tags && $stand -eq 0 ]]; then
	hyphae=$(wc -l <<<"$tags")
	asks=$((asks + hyphae))
elif [[ -n $tags && $others -eq 1 ]]; then
	echo "spend-counts: no hypha is said this month: a budget that isn't the realm's" \
		"paid in it, and a hypha's figure isn't cut by budget" >&2
elif [ -n "$tags" ]; then
	why=75
	# Each id of a wanted tag shown to be the realm's: a folder of the
	# realm's hyphae named by it and shaped as a hypha's id, whose
	# README's front matter says the realm on one line alone.
	shown=$(while IFS= read -r tag; do
		find -H "$hyphae_at" -mindepth 1 -maxdepth 1 -type d -name "*-$tag" 2>/dev/null || true
	done <<<"$tags" | sort | while IFS= read -r at; do
		id=${at##*/}
		[[ $id =~ ^[A-Z]+-[0-9]{8}-[A-Z0-9]{1,32}$ && ! -L $at/README.md ]] || continue
		says=$(head -c 1048576 "$at/README.md" 2>/dev/null | tr '\0' '\1' | awk '
			/\001/ { nul = 1 }
			{ line = $0; sub(/[ \t\r]+$/, "", line) }
			NR == 1 { front = (line == "---"); next }
			!front || closed { next }
			line == "---" { closed = 1; next }
			/^realm:/ { said++; realm = substr(line, 7); sub(/^[ \t\r]+/, "", realm) }
			END { if (!nul && closed && said == 1) print realm }
		') || says=""
		if [[ $says == "$realm" ]]; then
			printf '%s\n' "$id"
		fi
	done) || shown=""
	# The wanted tags a shown id ends with; the rest are unsaid for good.
	ours=""
	theirs=""
	while IFS= read -r tag; do
		if grep -q -- "-$tag\$" <<<"$shown"; then
			ours+=$tag$'\n'
		else
			theirs+=" $tag"
		fi
	done <<<"$tags"
	ours=${ours%$'\n'}
	[ -z "$theirs" ] ||
		echo "spend-counts: unsaid, not shown to be the realm's in $hyphae_at:$theirs" >&2
	lines=""
	hyphae=0
	if [ -n "$ours" ]; then
		hyphae=$(wc -l <<<"$ours")
		asks=$((asks + hyphae))
		lines=$(jq -c --arg word "$word" --arg tags "$ours" --arg shown "$shown" '
			def sound:
				type == "object"
				and (.today | type) == "object" and (.month | type) == "object"
				and (.today.dollars | type) == "number" and .today.dollars >= 0
				and (.month.dollars | type) == "number" and .month.dollars >= 0;
			select(.hold != true and .questsOverNames == "month"
				and (.questsOver | type) == "object")
			| .questsOver as $over
			| ($shown | split("\n")) as $shown
			| ($tags | split("\n"))[] as $tag
			| [$shown[] | select(endswith("-" + $tag))] as $ids
			| [$ids[] as $id | $over | to_entries[] | select(.key == $id) | .value] as $spans
			| select($spans | map(sound) | all)
			| {
				today: ($spans | map(.today.dollars) | add // 0 | floor),
				month: ($spans | map(.month.dollars) | add // 0 | floor)
			} as $fields
			| select($fields.today < 1e9 and $fields.month < 1e9)
			| {unit: "spend/\($word)/hyphae/\($tag)", fields: $fields}
		' "$folder/collection.json" 2>/dev/null) || lines=""
	fi
	if [ -n "$lines" ]; then
		printf '%s\n' "$lines"
		told=$(wc -l <<<"$lines")
		said=$((said + told))
		hyphae=$((hyphae - told))
	fi
	[ "$hyphae" -eq 0 ] ||
		echo "spend-counts: the watch's collection holds no figures that stand for" \
			"$hyphae hyphae" >&2
fi

if [ "$said" -ge "$asks" ]; then
	exit 0
elif [ "$said" -gt 0 ]; then
	exit 1
fi
exit "$why"
