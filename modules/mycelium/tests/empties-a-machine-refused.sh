#!/usr/bin/env bash
# Holds empties/a-machine.sh to what it says of a carry that failed at
# a step: a carry says each step as a line of JSON and ends on a line
# that says only which step failed «as it said», so the session is
# passed over with that line and the failed step's own words after
# it, and a refusal that ends on its own reason is said as it came.
# And to what it keeps of a session that stayed since the machine
# left sent the landing machine its most on its own word: that
# machine's node refuses the carry of one hypha more, and the session
# stays until the machine is emptied to another landing machine. The
# run keeps each such session as a row of `another-landing.tsv` under
# its state folder, written whole as it closes, so whatever asked the
# run reads which sessions to ask onto another landing machine: one
# whose last asking ended so and no other, no more of the refusal
# than a refusal may hold, and no row of an earlier run. The words
# the node refuses by are read from its own source, so this file
# fails where either side is reworded alone.
# How a session is moved, and what else a refusal does to a run, is
# held in empties-a-machine.sh.
#
# Usage: tests/empties-a-machine-refused.sh EMPTIES [NODE [KIT [GUARD]]]
#
# NODE is the stand-in mycelium, a-node-an-emptying-asks.sh beside this
# unless said, KIT what the cases stand on, empties-a-machine-kit.sh
# beside this unless said, and GUARD the node's source that says the
# refusal of one hypha more, mycelium/src/node/weighed.rs of this
# repository unless said.
set -euo pipefail

# The kit may be handed in by its store path; shellcheck reads it from here.
# shellcheck source=SCRIPTDIR/empties-a-machine-kit.sh
. "${3:-$(dirname "$0")/empties-a-machine-kit.sh}" "$1" \
	"${2:-$(dirname "$0")/a-node-an-emptying-asks.sh}"
guard=${4:-$(dirname "$0")/../../../mycelium/src/node/weighed.rs}

one=$(session skiff kestrel Q-ONE)
refused="its carry was refused, and nothing moved"
ends_on="mycelium: Q-ONE wasn't carried to osprey: its Find failed, as it said"

# A carry whose find failed says «its Find failed, as it said», and
# what it said is the reason, one of five, that kept the session: the
# line passing over the session holds it whole.
case="a carry whose find failed"
fresh
listing "$one"
{
	echo '{"step":"find","state":"begun","said":"finding what to carry"}'
	echo '{"step":"find","state":"failed","said":"osprey takes no carry now","ms":12}'
	echo "$ends_on"
} >"$WORK/carry-refused.Q-ONE"
run --all
ends 0 "$case"
closes "passes over skiff: $refused: $ends_on: osprey takes no carry now" "$case"

# Of two steps that failed the later is the one the carry ended on.
case="a carry that said two steps failed"
fresh
listing "$one"
{
	echo '{"step":"find","state":"failed","said":"an earlier try found none"}'
	echo '{"step":"find","state":"done","said":"found"}'
	echo '{"step":"push","state":"failed","said":"a tree would not push"}'
	echo "mycelium: Q-ONE wasn't carried to osprey: its Push failed, as it said"
} >"$WORK/carry-refused.Q-ONE"
run --all
closes "its Push failed, as it said: a tree would not push" "$case"
never_says "an earlier try found none" "$case"

# A failed step's words reach no terminal with an escape in them.
case="a failed step whose words hold an escape"
fresh
listing "$one"
{
	printf '{"step":"find","state":"failed","said":"it said \\u001b[31mno\\u0007 so"}\n'
	echo "$ends_on"
} >"$WORK/carry-refused.Q-ONE"
run --all
closes "$ends_on: it said  [31mno  so" "$case"
if grep -q $'[\x1b\x07]' "$WORK/out"; then
	fail "$case: the escape is said as it came"
fi

# A carry that ends so with no step said failed, or with lines that
# are no step's, is said by its last line alone.
case="a carry that names a failed step and said none"
fresh
listing "$one"
{
	echo '{"step":"find","state":"begun","said":"finding what to carry"}'
	echo '["state","failed"]'
	echo '{"state":"failed","said":7}'
	echo 'state failed said nothing'
	echo "$ends_on"
} >"$WORK/carry-refused.Q-ONE"
run --all
closes "passes over skiff: $refused: $ends_on" "$case"

# A refusal that ends on its own reason is said as it came, whatever
# a line before it said failed.
case="a refusal that ends on its reason"
fresh
listing "$one"
{
	echo '{"step":"find","state":"failed","said":"not the reason"}'
	echo "its session holds a lease, so it stays"
} >"$WORK/carry-refused.Q-ONE"
run --all
closes "passes over skiff: $refused: its session holds a lease, so it stays" "$case"
never_says "not the reason" "$case"

# The words the machine left's node refuses one hypha more by, as its
# source says them: the string of the refusal it makes of a landing
# that is full, its lines joined as Rust joins them, with the machine
# left, the landing machine, the count and the session's address laid
# in the places it leaves for them.
refusal() {
	local said
	said=$(awk '
		/Err\(lands::Full\(_\)\) => Err\(format!\($/ { taking = 1; next }
		taking && /^[[:space:]]*sent\.to\(to\)$/ { exit }
		taking { sub(/^[[:space:]]*/, ""); sub(/\\$/, ""); printf "%s", $0 }
	' "$guard")
	said=${said#\"} said=${said%\",}
	said=${said//\{here\}/kestrel} said=${said//\{to\}/osprey}
	said=${said//\{address\}/$1} said=${said//\{\}/32}
	printf '%s\n' "$said"
}
full=$(refusal skiff)
if [[ -z "$full" || "$full" == *[{}\"\\]* ]]; then
	fail "the refusal of one hypha more can't be read from $guard («$full»): mend how this \
file reads it, with the words empties/gives.sh tells that refusal by"
fi

kept="$WORK/state/another-landing.tsv"
# The file holds as many rows.
rows() {
	local many=0
	[[ ! -e "$kept" ]] || many=$(wc -l <"$kept")
	((many == $1)) || fail "$2: $kept holds $many rows, not $1"
}
# A row of the file says kestrel was left, osprey was landed on, and
# then this address and this hypha.
row_of() {
	awk -F '\t' -v at="$1" -v quest="$2" '
		NF == 6 && $2 == "kestrel" && $3 == "osprey" && $4 == at && $5 == quest { found = 1 }
		END { exit !found }' "$kept" 2>/dev/null ||
		fail "$3: no row of $kept says $1 of $2 stayed on kestrel for osprey"
}

other=$(session tern kestrel Q-TWO)
beside=$(session gull kestrel Q-ONE)
stays="kestrel carries no more to osprey on its own word: 1 session stays, each a row of"
stays+=" $kept, until kestrel is emptied to another landing machine"

# The node of the machine left refuses one hypha more than a machine
# takes on one machine's word, in its own words: the session stays,
# the run ends 0 as for any carry the node refused, and the file
# names that session to whatever asked the run.
case="a carry refused for what the machine left sent the landing machine"
fresh
listing "$one" "$other"
touch "$WORK/share-ended.Q-ONE"
echo "$full" >"$WORK/carry-refused.Q-ONE"
run --all
ends 0 "$case"
closes "passes over skiff: $refused: $full" "$case"
says "moved tern to osprey" "$case"
closes "asked a carry of 2 of 2: 0 refused it themselves, the node refused it of 1; not asked 0" \
	"$case"
rows 1 "$case"
row_of skiff Q-ONE "$case"
why=$(cut -f 6 "$kept")
[[ "$why" == "$full" ]] || fail "$case: the row doesn't end on the refusal's words"
closes "$stays" "$case"

# The sessions of one hypha are refused together, and each is a row.
case="two sessions of one hypha refused so"
fresh
listing "$one" "$beside"
touch "$WORK/share-ended.Q-ONE"
echo "$full" >"$WORK/carry-refused.Q-ONE"
run --all
ends 0 "$case"
rows 2 "$case"
row_of skiff Q-ONE "$case"
row_of gull Q-ONE "$case"
closes "${stays/1 session stays/2 sessions stay}" "$case"

# Any other refusal of the node's is no word that another landing
# machine would take the session: no file is kept of it.
case="a carry the node refuses for a lease"
fresh
listing "$one" "$other"
touch "$WORK/carry-refused.Q-ONE"
run --all
ends 0 "$case"
says "passes over skiff: $refused: its session holds a lease" "$case"
rows 0 "$case"
[[ ! -e "$kept" ]] || fail "$case: a file was kept of a refusal another landing wouldn't mend"
never_says "carries no more to osprey on its own word" "$case"

# The file is one run's word: a run that leaves no such session takes
# an earlier run's file away, and a dry run leaves it as it is.
case="a file an earlier run kept"
fresh
listing "$one"
mkdir -p "$WORK/state"
printf 'then\tkestrel\tosprey\tgull\tQ-OLD\tan earlier refusal\n' >"$kept"
run --all --dry
ends 0 "$case, dry"
rows 1 "$case, dry"
run --all
ends 0 "$case"
says "moved skiff to osprey" "$case"
[[ ! -e "$kept" ]] || fail "$case: an earlier run's file stands after a run that left none"

# A session is a row by how its last asking ended: one refused so the
# first time round and for another reason the next is none.
case="a carry refused so, then for a lease"
fresh
listing "$one" "$other"
touch "$WORK/share-ended.Q-ONE" "$WORK/carry-refuses.Q-TWO"
echo "$full" >"$WORK/carry-refused.Q-ONE"
cat >"$WORK/on-sleep" <<'EOF'
: >"$WORK/carry-refused.Q-ONE"
EOF
run --all --again 120
ends 0 "$case"
closes "passes over skiff: $refused: $full" "$case"
says "passes over skiff: $refused: its session holds a lease" "$case"
rows 0 "$case"

# A refusal's words are a far node's: a row holds 240 characters of
# them at the most, and no tab or line of theirs parts a row.
case="a refusal longer than a refusal may be"
fresh
listing "$one"
touch "$WORK/share-ended.Q-ONE"
long=$(printf 'no %.0s' {1..200})
printf '%s\twith a tab: %s\n' "$long" "$full" >"$WORK/carry-refused.Q-ONE"
run --all
ends 0 "$case"
rows 1 "$case"
row_of skiff Q-ONE "$case"
why=$(cut -f 6 "$kept")
((${#why} == 240)) || fail "$case: the row holds ${#why} characters of the refusal, not 240"

echo "empties-a-machine-refused: every case held"
