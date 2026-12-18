#!/usr/bin/env bash
# Holds readers/spend-counts.sh to what the spend reader needs of it: the
# account said in whole dollars from the watch's two tallies, each asked
# by one connection given two seconds, and only where the pass that
# summed it stands and summed the days the period holds now; a hypha
# said from the collection's `questsOver` by its tag, every id of that
# tag summed and a hypha the watch names nothing of said 0, and only
# from a collection written within the time a pass stands, by a watch
# whose heart beats, that is on no hold and says how far back it names;
# and what can't be read unsaid, ending 69 where the watch answered
# nothing, 75 where what it holds is too old and 1 where some was said.
#
# Usage: readers/tests/spend-counts.sh SPEND-COUNTS
#
# The socat here is a stand-in, first on the path, that writes what it
# was asked and where to a file the cases read and answers what the
# case set for that report; so is timeout, which writes its bound.
set -euo pipefail

counts=$1
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
folder=$work/spend-watch
mkdir -p "$folder" "$work/bin" "$work/answers"
export PATH="$work/bin:$PATH"
now=$(date +%s)
today=$(date -d "@$now" +%F)
to=$(($(date -u -d "$today" +%s) / 86400))
first=$(($(date -u -d "${today%-*}-01" +%s) / 86400))

fail() {
	echo "spend-counts: $*" >&2
	exit 1
}

# A stand-in socat that keeps its words and the ask on its input, and
# answers what the case set for the report asked, or ends 1 where the
# case set none, as socat does at a socket nothing listens on.
cat >"$work/bin/socat" <<EOF
#!$BASH
ask=\$(cat)
report=\$(jq -r '.report' <<<"\$ask")
echo "\$* \$ask" >>"$work/calls"
[ -e "$work/answers/\${report//\//-}" ] || exit 1
cat "$work/answers/\${report//\//-}"
EOF
cat >"$work/bin/timeout" <<EOF
#!$BASH
echo "\$1" >>"$work/bounds"
shift
exec "\$@"
EOF
chmod +x "$work/bin/socat" "$work/bin/timeout"

# Sets what the watch answers the report $1: a tally of $2 dollars,
# summed $3 seconds ago over the days $4 to $5.
tally() {
	jq -cn --argjson total "$2" --argjson at "$((now - $3))" \
		--argjson from "$4" --argjson to "$5" '
		{id: 1, tally: {at: ($at + 0.25), from: $from, to: $to, total: $total,
			estimated: false, source: "planted words", names: [["planted", 1.5, false, 0]]}}
	' >"$work/answers/${1//\//-}"
}

# Writes the watch's collection as $1 says its keys beside the hyphae's
# spans, and a status whose heart beat $2 seconds ago.
collection() {
	jq -cn --argjson more "$1" '
		def spans($today; $month): {
			hour: {dollars: 0.5, estimated: false, said: "planted words"},
			today: {dollars: $today, estimated: false, said: "planted words"},
			week: {dollars: $month, estimated: false, said: "planted words"},
			month: {dollars: $month, estimated: true, said: "planted words"}
		};
		{v: 1, today: "planted words", questsOver: {
			"QEST-20261218-HKFY60": spans(12.7; 40.2),
			"HYPH-20261218-HKFY60": spans(1.4; 2.9),
			"QEST-20261218-FF8F14": spans(250.99; 999.99),
			"QEST-20261218-HKFY60-NOT": spans(7; 7)
		}} + $more
	' >"$folder/collection.json"
	jq -cn --argjson heartbeat "$((now - $2))" '{v: 1, heartbeat: ($heartbeat + 0.5)}' \
		>"$folder/status.json"
}

# Runs spend-counts asked for each unit given, keeping how it ended,
# what it said, why, and what it asked the watch.
asked() {
	ended=0
	rm -f "$work/calls" "$work/bounds"
	for unit in "$@"; do
		printf '{"unit":"%s","fields":{}}\n' "$unit"
	done | bash "$counts" read kestrel "$folder" >"$work/said" 2>"$work/why" || ended=$?
	said=$(cat "$work/said")
	why=$(cat "$work/why")
	calls=$(cat "$work/calls" 2>/dev/null || true)
	bounds=$(sort -u "$work/bounds" 2>/dev/null || true)
}

# Fails unless the last run ended $1 having said exactly $2.
holds() {
	[[ $ended == "$1" ]] || fail "$3: ended $ended, not $1: $why"
	[[ $said == "$2" ]] || fail "$3: said: $said"
}

account='{"unit":"spend/kestrel","fields":{"today":412,"month":3051}}'
names='{"questsOverNames":"month"}'

# The account, from the two tallies, cut down to whole dollars.
tally today/budget 412.99 30 "$to" "$to"
tally this-month/budget 3051.5 30 "$first" "$to"
asked spend/kestrel
holds 0 "$account" "the account"
want="-t2 - UNIX-CONNECT:$folder/socket {\"id\":1,\"ask\":\"tally\",\"report\":\"today/budget\"}
-t2 - UNIX-CONNECT:$folder/socket {\"id\":1,\"ask\":\"tally\",\"report\":\"this-month/budget\"}"
[[ $calls == "$want" ]] || fail "the watch was asked: $calls"
[[ $bounds == 2 ]] || fail "an ask was given other than two seconds: $bounds"
[[ $said != *planted* ]] || fail "a word of the watch's was said on: $said"

# The days are the zone's the script runs in, as the watch's are its
# own: one of these two is on another day than the first at any hour.
for zone in XXX-14 XXX11; do
	there=$(TZ=$zone date -d "@$now" +%F)
	day=$(($(date -u -d "$there" +%s) / 86400))
	month=$(($(date -u -d "${there%-*}-01" +%s) / 86400))
	tally today/budget 412.99 30 "$day" "$day"
	tally this-month/budget 3051.5 30 "$month" "$day"
	TZ=$zone asked spend/kestrel
	holds 0 "$account" "the account in the zone $zone"
done
tally today/budget 412.99 30 "$to" "$to"
tally this-month/budget 3051.5 30 "$first" "$to"

# Wanted twice, said once; a unit of another machine's word, or of no
# shape the source has, is read as nothing and asks the watch nothing.
asked spend/kestrel spend/kestrel
holds 0 "$account" "the account wanted twice"
asked spend/osprey spend/kestrel/hyphae spend/kestrel/hyphae/hkfy60 spend/kestrel/days/HKFY60
holds 0 "" "units that name nothing here"
[[ -z $calls ]] || fail "the watch was asked for a unit that names nothing: $calls"

# A pass that no longer stands, one that summed other days, a total
# that is no number and an answer that tells no tally are each unsaid.
tally today/budget 412.99 700 "$to" "$to"
asked spend/kestrel
holds 75 "" "a tally eleven minutes and more old"
tally today/budget 412.99 30 "$((to - 1))" "$((to - 1))"
asked spend/kestrel
holds 75 "" "a tally of yesterday"
tally today/budget 412.99 30 "$to" "$to"
tally this-month/budget 3051.5 30 "$((first - 1))" "$to"
asked spend/kestrel
holds 75 "" "a tally of a month begun another day"
tally this-month/budget '"planted words"' 30 "$first" "$to"
asked spend/kestrel
holds 75 "" "a total that is no number"
echo '{"id":1,"error":{"code":"no-line","message":"no tally this-month/budget here"}}' \
	>"$work/answers/this-month-budget"
asked spend/kestrel
holds 75 "" "a watch that has summed no tally yet"

# A watch that answers nothing is away, which the reader gives time.
rm -f "$work"/answers/*
asked spend/kestrel
holds 69 "" "a watch that isn't there"

# A hypha by its tag: every id of that tag summed, a hypha the watch
# names nothing of said 0, none of another hypha's and no word.
collection "$names" 20
hypha='{"unit":"spend/kestrel/hyphae/HKFY60","fields":{"today":14,"month":43}}'
asked spend/kestrel/hyphae/HKFY60 spend/kestrel/hyphae/ZZZZZZ spend/kestrel/hyphae/HKFY60
holds 0 "$hypha
{\"unit\":\"spend/kestrel/hyphae/ZZZZZZ\",\"fields\":{\"today\":0,\"month\":0}}" "a hypha"
[[ -z $calls ]] || fail "the watch was asked for a hypha: $calls"
asked spend/kestrel/hyphae/FF8F14
holds 0 '{"unit":"spend/kestrel/hyphae/FF8F14","fields":{"today":250,"month":999}}' \
	"a hypha's dollars cut down"

# The account with it: both said, and one alone ends 1.
tally today/budget 412.99 30 "$to" "$to"
tally this-month/budget 3051.5 30 "$first" "$to"
asked spend/kestrel/hyphae/HKFY60 spend/kestrel
holds 0 "$account
$hypha" "the account and a hypha"
rm -f "$work"/answers/*
asked spend/kestrel/hyphae/HKFY60 spend/kestrel
holds 1 "$hypha" "a hypha while the watch tells no tally"

# A collection on hold, one that doesn't say how far back it names,
# one whose watch's heart stopped and one written too long ago are
# each unsaid, as is a watch that has written none.
collection '{"questsOverNames":"month","hold":true}' 20
asked spend/kestrel/hyphae/HKFY60
holds 75 "" "a collection on hold"
collection '{}' 20
asked spend/kestrel/hyphae/HKFY60
holds 75 "" "a collection that doesn't say how far back it names"
collection "$names" 200
asked spend/kestrel/hyphae/HKFY60
holds 75 "" "a watch whose heart stopped"
collection "$names" 20
touch -d "@$((now - 700))" "$folder/collection.json"
asked spend/kestrel/hyphae/HKFY60
holds 75 "" "a collection eleven minutes and more old"
echo '{"torn' >"$folder/collection.json"
asked spend/kestrel/hyphae/HKFY60
holds 75 "" "a collection torn"
rm -f "$folder/collection.json"
asked spend/kestrel/hyphae/HKFY60
holds 69 "" "a watch that has written no collection"

# Asked as other than its usage it reads nothing.
for words in "" "read" "read kestrel" "read Kestrel $folder" "write kestrel $folder"; do
	ended=0
	# shellcheck disable=SC2086 # The words are parted on purpose.
	bash "$counts" $words </dev/null >"$work/said" 2>/dev/null || ended=$?
	[[ $ended == 64 && ! -s $work/said ]] || fail "asked as '$words' it ended $ended"
done
bash "$counts" --help | grep -q '^USAGE$' || fail "its help names no usage"
