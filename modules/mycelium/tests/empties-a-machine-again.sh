#!/usr/bin/env bash
# Holds empties/a-machine.sh to how it goes round its sessions again:
# while one is left that a minute may free (one in a turn, one with a
# command out, one that refused its carry, one whose carry the node
# refused for a turn it keeps or a gift the machine left hadn't heard
# of), it judges every session anew a minute after it last began to
# and asks those fit, thirty minutes unless said and thirty times at
# the most; a why is said once; a session passed over for the whole
# run is waited for by nobody; and a turn the node still keeps the
# last time round ends the run 75. How a session is moved is held in
# empties-a-machine.sh.
#
# Usage: tests/empties-a-machine-again.sh EMPTIES [NODE [KIT]]
#
# NODE and KIT are as empties-a-machine-asks.sh takes them.
set -euo pipefail

# The kit may be handed in by its store path; shellcheck reads it from here.
# shellcheck source=SCRIPTDIR/empties-a-machine-kit.sh
. "${3:-$(dirname "$0")/empties-a-machine-kit.sh}" "$1" \
	"${2:-$(dirname "$0")/a-node-an-emptying-asks.sh}"

# A clock a case may put ahead: asked the second, it answers that of
# the true clock and as many more as `ahead` holds; asked anything
# else it is the true clock.
clock=$(command -v date)
printf '#!%s\n' "$BASH" >"$WORK/bin/date"
cat >>"$WORK/bin/date" <<EOF
if [[ "\$*" == "-u +%s" && -s "\$WORK/ahead" ]]; then
	now=\$("$clock" -u +%s)
	ahead=\$(cat "\$WORK/ahead")
	echo \$((now + ahead))
else
	exec "$clock" "\$@"
fi
EOF
chmod +x "$WORK/bin/date"

none="0 refused it themselves, the node refused it of 0"
again="goes round again a minute after it last began to"
in_turn='{"state": "busy", "presence": {"busy": true}}'
rested='{"state": "idle", "presence": {"busy": false}}'
busy=$(session skiff kestrel Q-ONE "$in_turn")
one=$(session skiff kestrel Q-ONE)
other=$(session tern kestrel Q-TWO)

# During the first wait the list lays LAYS over skiff.
then_skiff() {
	later skiff "$1" >"$WORK/lays"
	cat >"$WORK/on-sleep" <<'EOF'
jq -c -f "$WORK/lays" "$WORK/sessions" >"$WORK/sessions.next"
mv "$WORK/sessions.next" "$WORK/sessions"
EOF
}

# It waited five seconds this many times, the waits between the times
# it went round.
fives() {
	local waits
	waits=$(grep -cx 5 "$WORK/sleeps") || waits=0
	((waits == $1)) || fail "$2: it waited five seconds $waits times, not $1"
}

# It said these words this many times.
said_times() {
	local said
	said=$(grep -cF -- "$1" "$WORK/out") || said=0
	((said == $2)) || fail "$3: it said «$1» $said times, not $2"
}

# The carries asked, counted.
carries() {
	local asked
	asked=$(grep -cE '(^| )carry ' "$WORK/calls") || asked=0
	((asked == $1)) || fail "$2: it asked $asked carries, not $1"
}

# Asked wrongly, it ends 64 and asks the node nothing.
fresh
run --all --again soon
ends 64 "a time to go round that is no number"
grep -qxF "empties-a-machine: --again wants whole seconds, 1800 at the most, and soon is none" \
	"$WORK/err" || fail "a time to go round that is no number: it isn't told so"
run --all --again 1801
ends 64 "a time to go round past its most"
grep -qxF "empties-a-machine: --again wants whole seconds, 1800 at the most, and 1801 is none" \
	"$WORK/err" || fail "a time to go round past its most: it isn't told so"
[[ ! -e "$WORK/calls" ]] || fail "a time to go round asked wrongly: the node was asked"
bash "$empties" --help >"$WORK/out" || fail "its help: it ended $?"
says "  --again SECONDS    how long the sessions a minute may" "its help"

# A session in a turn is passed over, and asked once its turn ended:
# the one fit is moved first, the run goes round again a minute after
# it began to, twelve waits of five seconds, and judges skiff anew.
case="one in a turn whose turn ends"
fresh
listing "$busy" "$other"
then_skiff "$rested"
run --all --again 1800
ends 0 "$case"
closes "passes over skiff: it is in a turn" "$case"
closes "$again: 1 session may yet move" "$case"
ordered "share Q-TWO carry Q-TWO share Q-ONE carry Q-ONE" "$case"
fives 12 "$case"
says "moved skiff to osprey in" "$case"
closes "moved 2, 2 read back whole by an arrival's file and 0 by the list alone; passed over 0" \
	"$case"
closes "asked a carry of 2 of 2: $none; not asked 0" "$case"
closes "went round 2 times, a minute apart, and asked 2 carries" "$case"
never_says "left: skiff" "$case"
never_says "goes round no more" "$case"

# So is one with a command out its harness doesn't lay again.
case="one with a command out that comes back"
fresh
out=$(session skiff kestrel Q-ONE '{"presence": {"waits": [{"label": "cargo test"}]}}')
listing "$out"
then_skiff '{"presence": {"waits": []}}'
run --all --again 1800
ends 0 "$case"
closes "passes over skiff: it has a command out: cargo test" "$case"
ordered "share Q-ONE carry Q-ONE" "$case"
closes "went round 2 times, a minute apart, and asked 1 carry" "$case"

# A landing machine at work on over half its cores is landed on no
# more that time round, and is read again as the run next goes round:
# at work on a half or less by then, its sessions are asked.
case="a landing machine at work that rests"
fresh
working=$(machine osprey '{"cpu":{"cores":16,"busy":0.9}}')
made "$kestrel" "$working"
listing "$one"
cat >"$WORK/on-sleep" <<'EOF'
jq -c '.Ok.Machines |= map(.cpu = {cores: 16, busy: 0.5})' "$WORK/machines" >"$WORK/machines.next"
mv "$WORK/machines.next" "$WORK/machines"
EOF
run --all --again 1800
ends 0 "$case"
closes "passes over skiff: osprey is at work on 0.9 of its cores, and nothing lands past a half" \
	"$case"
closes "$again: 1 session may yet move" "$case"
ordered "share Q-ONE carry Q-ONE" "$case"
says "moved skiff to osprey in" "$case"
closes "went round 2 times, a minute apart, and asked 1 carry" "$case"
never_says "stopped short" "$case"

# One asked after the others is said so once, however often it is
# asked.
case="one the person spoke to that refuses each time"
fresh
lately=$("$clock" -u -d '1 hour ago' +%Y-%m-%dT%H:%M:%S.123Z)
spoken=$(session skiff kestrel Q-ONE "{\"presence\":{\"spoken_at\":\"$lately\"}}")
listing "$spoken"
touch "$WORK/carry-refuses.Q-ONE"
run --all --again 120
ends 0 "$case"
carries 2 "$case"
said_times "asks skiff after the others: the person spoke to it inside a day" 1 "$case"

# A session that refuses its carry is asked again each time round,
# and no oftener: three times in three minutes, each refusal said,
# the session said left once and counted once at the end.
case="one that refuses each time"
fresh
listing "$one"
touch "$WORK/carry-refuses.Q-ONE"
run --all --again 180
ends 0 "$case"
ordered "share Q-ONE carry Q-ONE share Q-ONE carry Q-ONE share Q-ONE carry Q-ONE" "$case"
said_times "passes over skiff: it refused its carry to osprey, and nothing moved: it is in a turn" \
	3 "$case"
said_times "$again: 1 session may yet move" 2 "$case"
closes "went round 3 times and goes round no more: 1 session may yet move" "$case"
fives 24 "$case"
closes "moved 0, 0 read back whole by an arrival's file and 0 by the list alone; passed over 1" \
	"$case"
closes "asked a carry of 1 of 1: 1 refused it themselves, the node refused it of 0; not asked 0" \
	"$case"
closes "went round 3 times, a minute apart, and asked 3 carries" "$case"
said_times "left: skiff (Q-ONE): it refused its carry to osprey" 1 "$case"
never_says "STOPS" "$case"
kept=$(wc -l <"$WORK/state/asked.tsv")
((kept == 3)) || fail "$case: it kept $kept askings, not three"

# Unless said it goes round for thirty minutes, thirty times, and a
# run after it by the same state folder asks that session no more:
# thirty askings inside thirty minutes are its most.
case="one that refuses, with no time said"
fresh
listing "$one"
touch "$WORK/carry-refuses.Q-ONE"
ended=0
bash "$empties" --from kestrel --to osprey --state "$WORK/state" \
	--arrivals "$WORK/arrivals" --all >"$WORK/out" 2>"$WORK/err" || ended=$?
ends 0 "$case"
carries 30 "$case"
fives 348 "$case"
closes "went round 30 times and goes round no more: 1 session may yet move" "$case"
closes "went round 30 times, a minute apart, and asked 30 carries" "$case"
run --all
ends 0 "$case, asked again"
closes "passes over skiff: this program asked it 30 times inside thirty minutes" \
	"$case, asked again"
carries 30 "$case, asked again"

# A why is said as a session is first passed over and not again while
# it stays the same, however often the run goes round.
case="one in a turn the whole run"
fresh
listing "$busy"
run --all --again 180
ends 0 "$case"
said_times "passes over skiff: it is in a turn" 1 "$case"
said_times "left: skiff (Q-ONE): it is in a turn" 1 "$case"
asked_nothing "$case"
closes "went round 3 times and goes round no more: 1 session may yet move" "$case"
closes "asked a carry of 0 of 1: $none; not asked 1" "$case"
closes "went round 3 times, a minute apart, and asked 0 carries" "$case"

# One whose why changed is said again.
case="one whose why changes"
fresh
listing "$busy"
then_skiff '{"state": "idle", "presence": {"busy": false, "waits": [{"label": "make"}]}}'
run --all --again 120
ends 0 "$case"
closes "passes over skiff: it is in a turn" "$case"
closes "passes over skiff: it has a command out: make" "$case"
said_times "left: skiff" 1 "$case"
closes "left: skiff (Q-ONE): it has a command out: make" "$case"

# A session passed over for the whole run is waited for by nobody:
# with only such a one left the run ends as it did, at once.
case="one a terminal is joined to"
fresh
joined=$(session gull kestrel Q-DRIVEN '{"window": 7}')
listing "$joined"
ended=0
bash "$empties" --from kestrel --to osprey --state "$WORK/state" \
	--arrivals "$WORK/arrivals" --all >"$WORK/out" 2>"$WORK/err" || ended=$?
ends 0 "$case"
closes "passes over gull: a terminal is joined to it" "$case"
[[ ! -s "$WORK/sleeps" ]] || fail "$case: it waited"
never_says "goes round" "$case"
never_says "went round" "$case"

# Nor does a dry run go round: it asks nothing and waits for nothing.
case="a dry run with one in a turn"
fresh
listing "$busy"
run --all --dry --again 1800
ends 0 "$case"
closes "passes over skiff: it is in a turn" "$case"
[[ ! -s "$WORK/sleeps" ]] || fail "$case: it waited"
never_says "goes round" "$case"

# A carry the node refuses for a turn it keeps asks no other that
# time round, and is asked again the next: once the node lets the
# turn go both sessions move, and the run ends 0.
turn="Q-NINE holds the turn of kestrel and osprey since 2026-01-02T03:04:05Z, an hour at \
most: ask again once its carry ends or the hour has gone"
case="a turn the node lets go"
fresh
listing "$one" "$other"
echo "$turn" >"$WORK/carry-refused.Q-ONE"
cat >"$WORK/on-sleep" <<'EOF'
rm "$WORK/carry-refused.Q-ONE"
EOF
run --all --again 1800
ends 0 "$case"
said_times "stops asking: the node keeps the turn of kestrel and osprey for another carry" \
	1 "$case"
closes "$again: 2 sessions may yet move" "$case"
ordered "share Q-ONE carry Q-ONE share Q-ONE carry Q-ONE share Q-TWO carry Q-TWO" "$case"
never_says "stopped short" "$case"
never_says "left: " "$case"
closes "asked a carry of 2 of 2: $none; not asked 0" "$case"
closes "went round 2 times, a minute apart, and asked 3 carries" "$case"

# One it still keeps the last time round ends the run 75, the session
# behind it never asked.
case="a turn the node keeps the last time round"
fresh
listing "$one" "$other"
echo "$turn" >"$WORK/carry-refused.Q-ONE"
run --all --again 120
ends 75 "$case"
ordered "share Q-ONE carry Q-ONE share Q-ONE carry Q-ONE" "$case"
says "stopped short for a turn the node keeps: ask again" "$case"
closes "left: tern (Q-TWO): not asked, the node keeps the turn of kestrel and osprey" "$case"
closes "asked a carry of 1 of 2: 0 refused it themselves, the node refused it of 1; not asked 1" \
	"$case"

# A gift the machine left still hadn't heard of after sixteen seconds
# is asked again the next time round, and the carry made then.
case="a gift heard of a minute late"
fresh
listing "$one"
echo 9 >"$WORK/carry-unheard.Q-ONE"
run --all --again 1800
ends 0 "$case"
carries 10 "$case"
closes "$again: 1 session may yet move" "$case"
says "moved skiff to osprey in" "$case"
closes "asked a carry of 1 of 1: $none; not asked 0" "$case"
closes "went round 2 times, a minute apart, and asked 2 carries" "$case"

# Any other refusal of the node's is its word for the whole run: the
# session is asked once and waited for by nobody.
case="a carry the node refuses for a lease"
fresh
listing "$one"
touch "$WORK/carry-refused.Q-ONE"
ended=0
bash "$empties" --from kestrel --to osprey --state "$WORK/state" \
	--arrivals "$WORK/arrivals" --all >"$WORK/out" 2>"$WORK/err" || ended=$?
ends 0 "$case"
carries 1 "$case"
fives 0 "$case"
never_says "goes round" "$case"
closes "asked a carry of 1 of 1: 0 refused it themselves, the node refused it of 1; not asked 0" \
	"$case"

# The minute and the thirty minutes are the clock's: a run whose
# clock is thirty minutes on after its first wait waits no longer for
# its minute, goes round once more and no further.
case="thirty minutes by the clock"
fresh
listing "$busy"
cat >"$WORK/on-sleep" <<'EOF'
echo 1800 >"$WORK/ahead"
EOF
run --all --again 1800
ends 0 "$case"
fives 1 "$case"
closes "went round 2 times and goes round no more: 1 session may yet move" "$case"
closes "went round 2 times, a minute apart, and asked 0 carries" "$case"

# A list that can't be read as the run goes round ends it at 69, with
# what stood before it said.
case="a list not read the second time round"
fresh
listing "$busy"
echo 2 >"$WORK/no-sessions-at"
run --all --again 1800
ends 69 "$case"
grep -qF "the node's list of sessions can't be read, so nothing more is asked" "$WORK/err" ||
	fail "$case: it never said the list can't be read"
closes "left: skiff (Q-ONE): it is in a turn" "$case"
fives 12 "$case"

# A session that left the machine while the run waited ends it: no
# session stands there, and none is said left.
case="one that left as the run waited"
fresh
listing "$busy"
then_skiff '{"machine": "heron"}'
run --all --again 1800
ends 0 "$case"
closes "no session stands on kestrel by the list" "$case"
closes "still on kestrel by the list: none" "$case"
never_says "left: skiff" "$case"
closes "passed over 0" "$case"

# A session that began a turn since the run's list was read is passed
# over at the read before its asking, and asked once that turn ended.
case="a turn begun since the run began"
fresh
listing "$one"
later skiff "$in_turn" >"$WORK/after-first-list"
then_skiff "$rested"
run --all --again 1800
ends 0 "$case"
closes "passes over skiff: it is in a turn, read again before its asking" "$case"
closes "$again: 1 session may yet move" "$case"
says "moved skiff to osprey in" "$case"
closes "went round 2 times, a minute apart, and asked 1 carry" "$case"

# So is one that began it while its quest was given: the quest is
# given again the next time round, and the carry asked then.
case="a turn begun during the giving"
fresh
listing "$one"
later skiff "$in_turn" >"$WORK/after-share.Q-ONE"
cat >"$WORK/on-sleep" <<'EOF'
rm "$WORK/after-share.Q-ONE"
jq -c '.Ok.Sessions |= map(. * {state: "idle", presence: {busy: false}})' \
	"$WORK/sessions" >"$WORK/sessions.next"
mv "$WORK/sessions.next" "$WORK/sessions"
EOF
run --all --again 1800
ends 0 "$case"
closes "passes over skiff: it is in a turn, read again once its quest was given" "$case"
closes "$again: 1 session may yet move" "$case"
ordered "share Q-ONE share Q-ONE carry Q-ONE" "$case"
says "moved skiff to osprey in" "$case"

# An address named that no session has is counted once, however often
# the run goes round, said once, and waited for by nobody.
case="one named that isn't there, beside one in a turn"
fresh
listing "$busy"
then_skiff "$rested"
run --only skiff --only wren --again 1800
ends 0 "$case"
said_times "passes over wren: no session of that address stands on kestrel by the list" \
	1 "$case"
closes "moved 1, 1 read back whole by an arrival's file and 0 by the list alone; passed over 1" \
	"$case"
closes "asked a carry of 1 of 2: $none; not asked 1" "$case"
closes "went round 2 times, a minute apart, and asked 1 carry" "$case"

# A run that stopped goes round no more, though a session it asked
# before refused and a minute might free it: a carry not read back, a
# list not read, a file of what stayed with no place for a session's
# rows, and a landing machine that takes no more.
case="a carry not read back behind one that refused"
fresh
listing "$one" "$other"
touch "$WORK/carry-refuses.Q-ONE" "$WORK/carry-lost.Q-TWO"
run --all --again 1800 --within 10
ends 1 "$case"
says "STOPS: tern isn't read on osprey alone after" "$case"
never_says "goes round" "$case"
carries 2 "$case"

case="a list not read behind one that refused"
fresh
listing "$one" "$other"
touch "$WORK/carry-refuses.Q-ONE"
echo 5 >"$WORK/no-sessions-at"
run --all --again 1800
ends 69 "$case"
closes "left: tern (Q-TWO): not asked, the list of sessions wasn't read" "$case"
never_says "goes round" "$case"
carries 1 "$case"

case="a file of what stayed that filled behind one that refused"
fresh
listing "$one" "$other"
touch "$WORK/carry-refuses.Q-ONE"
mkdir -p "$WORK/state"
cat >"$WORK/on-sleep" <<'EOF'
jq -nr 'range(4032) | "2026-01-02T03:04:05Z\tkestrel\told\tQ\tp\(.)\tw"' \
	>"$WORK/state/stayed-needed.tsv"
EOF
run --all --again 1800
ends 69 "$case"
says "stops asking: $WORK/state/stayed-needed.tsv holds 4032 rows" "$case"
never_says "goes round" "$case"
carries 1 "$case"

case="a landing machine that takes no more behind one that refused"
fresh
listing "$one" "$other"
touch "$WORK/carry-refuses.Q-ONE"
starting=$(machine osprey '{"state": "starting"}')
printf '%s\n' "$kestrel" "$starting" | jq -sc '{Ok: {Machines: .}}' >"$WORK/machines.next"
cat >"$WORK/on-sleep" <<'EOF'
mv "$WORK/machines.next" "$WORK/machines"
EOF
run --all --again 1800
ends 0 "$case"
says "stops asking: osprey takes no arrival now: it is starting, not ready" "$case"
closes "left: tern (Q-TWO): not asked, osprey took no more" "$case"
never_says "goes round" "$case"
carries 1 "$case"

# A minute given goes round once and says so; under a minute each
# session is asked once and nothing is said of going round.
case="one in a turn, a minute given"
fresh
listing "$busy"
run --all --again 60
ends 0 "$case"
closes "went round once and goes round no more: 1 session may yet move" "$case"
never_says "goes round again" "$case"
never_says "a minute apart" "$case"
fives 0 "$case"
case="one in a turn, under a minute given"
fresh
listing "$busy"
run --all --again 59
ends 0 "$case"
closes "passes over skiff: it is in a turn" "$case"
never_says "goes round" "$case"
never_says "went round" "$case"

echo "empties-a-machine-again: every case held"
