#!/usr/bin/env bash
# Holds readers/spend-counts.sh to what the spend reader needs of it: the
# account said in whole dollars from the watch's two tallies, each asked
# by one connection given three seconds, less what the budgets the
# tally names as the person's own paid, and only where the pass that
# summed it stands, summed the days the period holds now and says
# whose its budgets are; a hypha said from the collection's
# `questsOver` by its tag, every id of that tag summed that the
# realm's folder of hyphae shows to be the realm's, a hypha so shown
# that the watch names nothing of said 0 and one not shown unsaid, and
# only where today's tally, asked first, stands, from a collection that
# is on no hold and says how far back it names; and what can't be read
# unsaid, ending 69 where the watch answered nothing, 75 where what it
# holds can't be said and 1 where some was said.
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
hyphae=$work/hyphae
mkdir -p "$folder" "$hyphae" "$work/bin" "$work/answers"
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
# case set none, as socat does at a socket nothing listens on. Where
# the case names an end it ends so after answering, as one the bound
# stopped does.
cat >"$work/bin/socat" <<EOF
#!$BASH
ask=\$(cat)
report=\$(jq -r '.report' <<<"\$ask")
echo "\$* \$ask" >>"$work/calls"
[ -e "$work/answers/\${report//\//-}" ] || exit 1
cat "$work/answers/\${report//\//-}"
[ ! -e "$work/ends" ] || exit "\$(cat "$work/ends")"
EOF
cat >"$work/bin/timeout" <<EOF
#!$BASH
echo "\$1" >>"$work/bounds"
shift
exec "\$@"
EOF
chmod +x "$work/bin/socat" "$work/bin/timeout"

# Sets what the watch answers the report $1: a tally of $2 dollars,
# summed $3 seconds ago over the days $4 to $5, with what it says of
# whose its budgets are as $6 gives it, an object laid over the
# tally: by default that none of its names is the person's own.
tally() {
	local whose=${6:-}
	[ -n "$whose" ] || whose='{"own":[]}'
	jq -cn --argjson total "$2" --argjson at "$((now - $3))" \
		--argjson from "$4" --argjson to "$5" --argjson whose "$whose" '
		{id: 1, tally: ({at: ($at + 0.25), from: $from, to: $to, total: $total,
			estimated: false, source: "planted words",
			names: [["planted", 1.5, false, 0], ["mine", 12.25, false, 0],
				["plan", 0, false, 0]]} + $whose)}
	' >"$work/answers/${1//\//-}"
}

# Lays a hypha's folder named $1 among the realm's, its README opening
# with the front matter $2, a line each.
hypha() {
	mkdir -p "$hyphae/$1"
	printf '%s\n' --- "id: $1" "${@:2}" --- '' "# Planted Words" 'realm: planted' \
		>"$hyphae/$1/README.md"
}

# Sets both tallies as a pass half a minute old summed them.
tallies() {
	tally today/budget 412.99 30 "$to" "$to"
	tally this-month/budget 3051.5 30 "$first" "$to"
}

# Writes the watch's collection as $1 says its keys beside the hyphae's
# spans.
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
			"QEST-20261218-HKFY60-NOT": spans(7; 7),
			"planted-HKFY60": spans(7; 7),
			"QEST-2026121-HKFY60": spans(7; 7),
			"HKFY60": spans(7; 7),
			"QEST-20261218-WORDS1": {today: {dollars: "planted words"}, month: {dollars: 3}},
			"QEST-20261218-UNDER1": spans(-1; 3),
			"QEST-20261218-GREAT1": spans(1; 1e9),
			"PLAN-20261218-HKFY60": spans(100; 100),
			"QEST-20261218-OTHER1": spans(5; 5),
			"QEST-20261218-TWICE1": spans(5; 5),
			"QEST-20261218-QUOTE1": spans(5; 5),
			"QEST-20261218-NOTED1": spans(5; 5),
			"QEST-20261218-UNSAID": spans(5; 5),
			"QEST-20261218-BELOW1": spans(5; 5),
			"QEST-20261218-OPEN01": spans(5; 5),
			"QEST-20261218-BARE01": spans(5; 5),
			"QEST-20261218-FRONT0": spans(5; 5),
			"QEST-20261218-BENEAT": spans(5; 5),
			"QEST-20261218-LINKED": spans(5; 5),
			"QEST-20261218-NOFOLD": spans(5; 5)
		}} + $more
	' >"$folder/collection.json"
}

# Runs spend-counts asked for each unit given, keeping how it ended,
# what it said, why, and what it asked the watch.
asked() {
	ended=0
	rm -f "$work/calls" "$work/bounds"
	for unit in "$@"; do
		printf '{"unit":"%s","fields":{}}\n' "$unit"
	done | bash "$counts" read kestrel "$folder" "$hyphae" harbour >"$work/said" 2>"$work/why" ||
		ended=$?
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
ours=spend/kestrel/hyphae/HKFY60
# What the stand-in socat keeps of an ask for the report $1.
kept() {
	echo "-t2 - UNIX-CONNECT:$folder/socket {\"id\":1,\"ask\":\"tally\",\"report\":\"$1\"}"
}
day=$(kept today/budget)
month=$(kept this-month/budget)

# The account, from the two tallies, cut down to whole dollars.
tallies
asked spend/kestrel
holds 0 "$account" "the account"
[[ $calls == "$day"$'\n'"$month" ]] || fail "the watch was asked: $calls"
[[ $bounds == 3 ]] || fail "an ask was given other than three seconds: $bounds"
[[ $said != *planted* ]] || fail "a word of the watch's was said on: $said"

# What the person's own budgets paid is taken off, a plan among them
# that paid nothing, and a budget no one declared counts as the
# realm's; a sum that falls a hair under a whole dollar is that dollar.
tally today/budget 412.99 30 "$to" "$to" '{"own":["mine","plan"]}'
tally this-month/budget 3051.5 30 "$first" "$to" '{"own":["mine"]}'
asked spend/kestrel
holds 0 '{"unit":"spend/kestrel","fields":{"today":400,"month":3039}}' "the account less its own"
tally today/budget 8.2 30 "$to" "$to" '{"own":["mine"],"names":[["mine",0.2,false,0]]}'
tally this-month/budget 10 30 "$first" "$to" '{"own":["mine","planted"]}'
asked spend/kestrel
holds 0 '{"unit":"spend/kestrel","fields":{"today":8,"month":0}}' \
	"a sum a hair under a dollar, and own budgets that paid more than the total"

# A tally that doesn't say whose its budgets are, as a watch from
# before it tells one, one that says so as other than names, one that
# names a budget the tally doesn't hold, and one whose own budget holds
# no sound dollars are each unsaid, and never said as the total.
for whose in '{}' '{"own":"mine"}' '{"own":[7]}' '{"own":["gone"]}' '{"own":null}' \
	'{"own":["mine"],"names":[["mine","planted words",false,0]]}' \
	'{"own":["mine"],"names":[["mine",-1,false,0]]}' '{"own":[],"names":"planted words"}'; do
	tally today/budget 412.99 30 "$to" "$to" "$whose"
	tally this-month/budget 3051.5 30 "$first" "$to"
	asked spend/kestrel
	holds 75 "" "a tally that says whose its budgets are as $whose"
	grep -q "doesn't say which budgets are the person's own" <<<"$why" ||
		fail "a tally with $whose was unsaid as another thing: $why"
done
tallies

# An answer in hand is kept though the ask then ended as one stopped.
echo 124 >"$work/ends"
asked spend/kestrel
holds 0 "$account" "the account from a watch slow to hang up"
rm -f "$work/ends"

# The days are the zone's the script runs in, as the watch's are its
# own: one of these two is on another day than the first at any hour.
for zone in XXX-14 XXX11; do
	there=$(TZ=$zone date -d "@$now" +%F)
	its=$(($(date -u -d "$there" +%s) / 86400))
	begun=$(($(date -u -d "${there%-*}-01" +%s) / 86400))
	tally today/budget 412.99 30 "$its" "$its"
	tally this-month/budget 3051.5 30 "$begun" "$its"
	TZ=$zone asked spend/kestrel
	holds 0 "$account" "the account in the zone $zone"
done
tallies

# Wanted twice, said once; a unit of another machine's word, or of no
# shape the source has, is read as nothing and asks the watch nothing.
asked spend/kestrel spend/kestrel
holds 0 "$account" "the account wanted twice"
asked spend/osprey spend/kestrel/hyphae spend/kestrel/hyphae/hkfy60 spend/kestrel/days/HKFY60
holds 0 "" "units that name nothing here"
[[ -z $calls ]] || fail "the watch was asked for a unit that names nothing: $calls"

# A pass that no longer stands, one summed ahead of the clock, one that
# summed other days, a total that is no number or none a count holds,
# and an answer that tells no tally are each unsaid.
tally today/budget 412.99 700 "$to" "$to"
asked spend/kestrel
holds 75 "" "a tally eleven minutes and more old"
tally today/budget 412.99 -100 "$to" "$to"
asked spend/kestrel
holds 75 "" "a tally summed ahead of the clock"
tally today/budget 412.99 30 "$((to - 1))" "$((to - 1))"
asked spend/kestrel
holds 75 "" "a tally of yesterday"
tally today/budget -1 30 "$to" "$to"
asked spend/kestrel
holds 75 "" "a total under nothing"
tally today/budget 1e9 30 "$to" "$to"
asked spend/kestrel
holds 75 "" "a total past what a count holds"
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
collection "$names"
asked "$ours"
holds 69 "" "a hypha of a watch that isn't there, whatever it wrote"

# The realm's hyphae, as its harness keeps them: a folder each, named
# by the id, whose README's front matter says the realm. Beside them,
# ones the realm's folder doesn't show to be its own: another realm's,
# one that says its realm twice, in quotes or with a note, one that
# says none, one that says it below the front matter alone or with
# none opened, one whose front matter never closes, one with no README,
# one kept a folder further down, as another realm's are, one that is
# a link to a hypha of the realm's and one with no folder.
for id in QEST-20261218-HKFY60 HYPH-20261218-HKFY60 QEST-20261218-FF8F14 QEST-20261218-ZZZZZZ \
	QEST-20261218-WORDS1 QEST-20261218-UNDER1 QEST-20261218-GREAT1 planted-HKFY60 \
	QEST-2026121-HKFY60 QEST-20261218-HKFY60-NOT; do
	hypha "$id" "realm: harbour" "kind: quest"
done
hypha PLAN-20261218-HKFY60 "realm: elsewhere"
hypha QEST-20261218-OTHER1 "kind: quest" "realm: elsewhere"
hypha QEST-20261218-TWICE1 "realm: harbour" "realm: harbour"
hypha QEST-20261218-QUOTE1 'realm: "harbour"'
hypha QEST-20261218-NOTED1 "realm: harbour # planted words"
hypha QEST-20261218-UNSAID "kind: quest"
mkdir -p "$hyphae/QEST-20261218-BELOW1" "$hyphae/QEST-20261218-OPEN01" \
	"$hyphae/QEST-20261218-BARE01"
printf '%s\n' --- "kind: quest" --- "realm: harbour" >"$hyphae/QEST-20261218-BELOW1/README.md"
printf '%s\n' --- "realm: harbour" >"$hyphae/QEST-20261218-OPEN01/README.md"
mkdir -p "$hyphae/QEST-20261218-FRONT0"
printf '%s\n' "# Planted Words" "realm: harbour" --- >"$hyphae/QEST-20261218-FRONT0/README.md"
ln -s QEST-20261218-HKFY60 "$hyphae/QEST-20261218-LINKED"
mkdir -p "$hyphae/realms/elsewhere/QEST-20261218-BENEAT"
printf '%s\n' --- "realm: harbour" --- \
	>"$hyphae/realms/elsewhere/QEST-20261218-BENEAT/README.md"

# A hypha by its tag: every id of that tag summed that is shown to be
# the realm's, a hypha the watch names nothing of said 0, none of
# another hypha's, none of an id that only ends as the tag does, none
# of another realm's hypha of the same tag, and no word; vouched for
# by today's tally alone, asked once and before the file is read.
tallies
hypha="{\"unit\":\"$ours\",\"fields\":{\"today\":14,\"month\":43}}"
asked "$ours" spend/kestrel/hyphae/ZZZZZZ "$ours"
holds 0 "$hypha
{\"unit\":\"spend/kestrel/hyphae/ZZZZZZ\",\"fields\":{\"today\":0,\"month\":0}}" "a hypha"
[[ $calls == "$day" ]] || fail "for a hypha the watch was asked: $calls"
asked spend/kestrel/hyphae/FF8F14
holds 0 '{"unit":"spend/kestrel/hyphae/FF8F14","fields":{"today":250,"month":999}}' \
	"a hypha's dollars cut down"

# The account with it: both said, today's tally asked once; and a hypha
# alone, ending 1, where the month's tally doesn't stand.
asked "$ours" spend/kestrel
holds 0 "$account
$hypha" "the account and a hypha"
[[ $calls == "$day"$'\n'"$month" ]] || fail "for both the watch was asked: $calls"
tally this-month/budget 3051.5 700 "$first" "$to"
asked "$ours" spend/kestrel
holds 1 "$hypha" "a hypha while the month's tally is too old"
tallies

# A hypha the realm's folder doesn't show to be the realm's is unsaid,
# never said 0, whatever the watch holds of it, and the others said.
for tag in OTHER1 TWICE1 QUOTE1 NOTED1 UNSAID BELOW1 OPEN01 FRONT0 BARE01 BENEAT LINKED \
	NOFOLD NEVER1; do
	asked "spend/kestrel/hyphae/$tag" "$ours"
	holds 1 "$hypha" "a hypha not shown to be the realm's, $tag"
	asked "spend/kestrel/hyphae/$tag"
	holds 75 "" "a hypha not shown to be the realm's alone, $tag"
	grep -q "not shown to be the realm's here" <<<"$why" ||
		fail "a hypha of no realm shown was unsaid as another thing: $why"
done
# Nor is one said where the folder of hyphae isn't there, or is another
# realm's, which marks its own otherwise.
ended=0
printf '{"unit":"%s","fields":{}}\n' "$ours" |
	bash "$counts" read kestrel "$folder" "$work/no-such-folder" harbour >"$work/said" 2>/dev/null ||
	ended=$?
[[ $ended == 75 && ! -s $work/said ]] || fail "with no folder of hyphae it ended $ended"
ended=0
printf '{"unit":"%s","fields":{}}\n' "$ours" |
	bash "$counts" read kestrel "$folder" "$hyphae" nowhere >"$work/said" 2>/dev/null ||
	ended=$?
[[ $ended == 75 && ! -s $work/said ]] || fail "asked for a realm that marks none it ended $ended"
# And another realm's reader is told its own hypha of that tag alone.
ended=0
printf '{"unit":"%s","fields":{}}\n' "$ours" |
	bash "$counts" read kestrel "$folder" "$hyphae" elsewhere >"$work/said" 2>/dev/null ||
	ended=$?
said=$(cat "$work/said")
[[ $ended == 0 && $said == "{\"unit\":\"$ours\",\"fields\":{\"today\":100,\"month\":100}}" ]] ||
	fail "another realm's reader was told other than its own hypha: ended $ended, $said"

# A span that holds no sound number leaves its hypha unsaid and the
# others said.
for tag in WORDS1 UNDER1 GREAT1; do
	asked "spend/kestrel/hyphae/$tag" "$ours"
	holds 1 "$hypha" "a hypha whose span is unsound, $tag"
done

# The collection of a pass that no longer stands, of a pass of
# yesterday, of a watch on hold, one that doesn't say how far back it
# names, one torn and none at all are each unsaid.
tally today/budget 412.99 700 "$to" "$to"
asked "$ours"
holds 75 "" "a collection whose pass is eleven minutes and more old"
tally today/budget 412.99 30 "$((to - 1))" "$((to - 1))"
asked "$ours"
holds 75 "" "a collection whose pass summed yesterday"
tallies
collection '{"questsOverNames":"month","hold":true}'
asked "$ours"
holds 75 "" "a collection on hold"
collection '{}'
asked "$ours"
holds 75 "" "a collection that doesn't say how far back it names"
echo '{"torn' >"$folder/collection.json"
asked "$ours"
holds 75 "" "a collection torn"
rm -f "$folder/collection.json"
asked "$ours"
holds 75 "" "a watch that answers and has written no collection"

# Asked as other than its usage it reads nothing.
for words in "" "read" "read kestrel" "read kestrel $folder" "read kestrel $folder $hyphae" \
	"read Kestrel $folder $hyphae harbour" "write kestrel $folder $hyphae harbour" \
	"read kestrel $folder $hyphae har/bour" "read kestrel $folder $hyphae harbour more"; do
	ended=0
	read -ra parted <<<"$words"
	bash "$counts" "${parted[@]}" </dev/null >"$work/said" 2>/dev/null || ended=$?
	[[ $ended == 64 && ! -s $work/said ]] || fail "asked as '$words' it ended $ended"
done
bash "$counts" --help | grep -q '^USAGE$' || fail "its help names no usage"

# A fault of its own is said as one, never as a watch that is starting.
ended=0
echo 'no line of JSON' |
	bash "$counts" read kestrel "$folder" "$hyphae" harbour >"$work/said" 2>"$work/why" ||
	ended=$?
[[ $ended == 70 && ! -s $work/said ]] || fail "handed no JSON it ended $ended"
grep -q 'a fault of its own' "$work/why" || fail "a fault of its own was said as nothing"
