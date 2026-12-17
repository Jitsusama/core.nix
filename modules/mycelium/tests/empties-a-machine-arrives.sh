#!/usr/bin/env bash
# Holds empties/a-machine.sh to what it makes of an arrival's file
# that says the arrival is under way, which the landing machine writes
# as an arrival starts: no word of how it ended. A session whose file
# says so is waited for an hour from its asking, one whose file then
# says it didn't come whole is waited for no longer, and a session
# that stands where it went is held to the file its arrival ends
# with; and one moved that is on no machine's list as the run closes
# is said so. How a session is moved is held in empties-a-machine.sh,
# and what a carry brought in empties-a-machine-brings.sh.
#
# Usage: tests/empties-a-machine-arrives.sh EMPTIES [NODE [KIT]]
#
# NODE and KIT are as empties-a-machine-asks.sh takes them.
set -euo pipefail

# The kit may be handed in by its store path; shellcheck reads it from here.
# shellcheck source=SCRIPTDIR/empties-a-machine-kit.sh
. "${3:-$(dirname "$0")/empties-a-machine-kit.sh}" "$1" \
	"${2:-$(dirname "$0")/a-node-an-emptying-asks.sh}"

tab=$'\t'
under="its arrival's file still says it is under way since"

# Skiff alone on kestrel, its carry taken and its arrival under way.
slow() {
	fresh
	one=$(session skiff kestrel Q-ONE)
	other=$(session tern kestrel Q-TWO)
	listing "$one" "$other"
	touch "$WORK/carry-slow.Q-ONE"
}

# At the wait a mark counts, what the arrival does then (`does`, as
# `lands` or `fails` laid it) is run.
at_wait() {
	cat >"$WORK/on-sleep" <<EOF
waits=\$(wc -l <"\$WORK/sleeps")
if ((waits < $1)); then
	cp "\$WORK/on-sleep.ran" "\$WORK/on-sleep"
else
	bash "\$WORK/does"
fi
EOF
}

# What an arrival does as it ends whole: its file says so and its
# session stands on osprey.
lands() {
	cat >"$WORK/does" <<'EOF'
at=$(date -u +%Y-%m-%dT%H:%M:%S.000Z)
jq -nc --arg at "$at" '{at: $at, whole: true, scratch: {laid: true, files: 1, bytes: 1}}' \
	>"$WORK/arrivals/Q-ONE/outbox.from-osprey/id-skiff.arrival.json"
jq -c '.Ok.Sessions |= map(if .address == "skiff" then .machine = "osprey" else . end)' \
	"$WORK/sessions" >"$WORK/sessions.next"
mv "$WORK/sessions.next" "$WORK/sessions"
EOF
}

# What one does as it ends not whole: its file says so, and no
# session starts.
fails() {
	cat >"$WORK/does" <<'EOF'
at=$(date -u +%Y-%m-%dT%H:%M:%S.000Z)
jq -nc --arg at "$at" '{at: $at, whole: false}' \
	>"$WORK/arrivals/Q-ONE/outbox.from-osprey/id-skiff.arrival.json"
EOF
}

waited() {
	local waits
	waits=$(wc -l <"$WORK/sleeps")
	((waits == $1)) || fail "$2: it waited $waits times, not $1"
}

# An arrival under way is waited for past the bound the run was
# given: the session stands on the landing machine only once its
# arrival ended, and is moved then, with the next asked after it.
case="an arrival under way past the bound"
slow
lands
at_wait 6
run --all --within 10
ends 0 "$case"
says "waits for skiff an hour from its asking at the most: $under 2" "$case"
says "moved skiff to osprey in" "$case"
ordered "share Q-ONE carry Q-ONE share Q-TWO carry Q-TWO" "$case"
said=$(grep -c "waits for skiff" "$WORK/out")
((said == 1)) || fail "$case: it said it waits $said times, not once"

# One that never ends is waited for an hour from its asking and no
# longer, looked for each second for two minutes and each five
# seconds after: the run stops at 1 there, says it is still arriving,
# and keeps its scratch as one that may be needed, all of it.
case="an arrival under way for the hour"
slow
run --only skiff --within 10
ends 1 "$case"
waited 816 "$case"
ones=$(grep -cx 1 "$WORK/sleeps") || ones=0
((ones == 120)) || fail "$case: it waited a second $ones times, not for two minutes"
says "STOPS: skiff is still arriving on osprey after" "$case"
says "s: $under 2" "$case"
closes "; the list has it on kestrel" "$case"
says "left: skiff (Q-ONE): asked at" "$case"
closes "Z, still arriving on osprey" "$case"
closes "still arriving on osprey)" "$case"
ordered "share Q-ONE carry Q-ONE" "$case"
rows=$(cut -f2-5 "$WORK/state/stayed-needed.tsv")
[[ "$rows" == "kestrel${tab}skiff${tab}Q-ONE${tab}all of it" ]] ||
	fail "$case: its file of what stayed holds «$rows»"

# A bound longer than the hour is the bound.
case="an arrival under way and a bound past the hour"
slow
run --only skiff --within 3610
ends 1 "$case"
waited 818 "$case"
if grep -qF "waits for skiff" "$WORK/out"; then
	fail "$case: it said it waits an hour, under a bound that is longer"
fi

# An arrival that ends not whole starts no session: the file that
# says so is waited on no longer, at whichever look reads it.
case="an arrival that ends not whole"
slow
fails
at_wait 3
run --all --within 600
ends 1 "$case"
waited 3 "$case"
says "STOPS: skiff didn't come whole to osprey after" "$case"
closes "s: its arrival's file says it didn't come whole; the list has it on kestrel" "$case"
closes "Z, its arrival's file says it didn't come whole" "$case"
ordered "share Q-ONE carry Q-ONE" "$case"

# With no folder of arrivals named no file is read, so the bound the
# run was given stands.
case="an arrival under way and no folder of arrivals"
slow
ended=0
bash "$empties" --from kestrel --to osprey --state "$WORK/state" --only skiff --within 10 \
	>"$WORK/out" 2>"$WORK/err" || ended=$?
ends 1 "$case"
waited 10 "$case"
says "STOPS: skiff isn't read on osprey alone after" "$case"

# A session that stands where it went, its file still the one its
# arrival started with, is not one that didn't come whole: the file
# its arrival ended with may not have crossed, and is waited for.
case="a last file that crosses late"
fresh
one=$(session skiff kestrel Q-ONE)
listing "$one"
echo arriving >"$WORK/arrival.Q-ONE"
lands
at_wait 3
run --all
ends 0 "$case"
waited 3 "$case"
closes "s; its arrival's file: whole" "$case"

# One that never crosses stops the run at 1 after a minute, said as
# still under way and not as an arrival that failed.
case="a last file that never crosses"
fresh
one=$(session skiff kestrel Q-ONE)
listing "$one"
echo arriving >"$WORK/arrival.Q-ONE"
run --all
ends 1 "$case"
waited 13 "$case"
says "STOPS: skiff stands on osprey after" "$case"
says "s, and $under 2" "$case"
if grep -qF "didn't come whole" "$WORK/out"; then
	fail "$case: an arrival under way was said not to have come whole"
fi
# What came of its scratch was never said, so it is kept as one that
# may be needed, all of it, with where the session stands as its why.
rows=$(cut -f2-5 "$WORK/state/stayed-needed.tsv" 2>/dev/null) || rows=""
[[ "$rows" == "kestrel${tab}skiff${tab}Q-ONE${tab}all of it" ]] ||
	fail "$case: its file of what stayed holds «$rows»"
rows=$(cut -f6 "$WORK/state/stayed-needed.tsv")
[[ "$rows" == "stayed: on osprey, $under 2"* ]] ||
	fail "$case: the why it kept is «$rows»"
closes "kestrel is not to be released: all of 1 session's scratch stayed there, of skiff" "$case"

# Under a move comes when its arrival's file says the arrival ended,
# so what passed between that and the move's own line, said as the
# list had the session on the landing machine alone, is read off the
# two.
case="a move says when its arrival ended"
fresh
one=$(session skiff kestrel Q-ONE)
listing "$one"
run --all
ends 0 "$case"
ended=$(jq -r .at "$WORK/arrivals/Q-ONE/outbox.from-osprey/id-skiff.arrival.json")
[[ -n "$ended" && "$ended" != null ]] || fail "$case: the arrival's file says no time"
closes "skiff's arrival ended $ended by its file" "$case"
before "moved skiff to osprey in" "skiff's arrival ended" "$case"

# A session that landed and is on no machine's list as the run closes
# is said so at the close, with what read it there; one that stands
# where it landed is not.
case="one moved that left the list since"
fresh
one=$(session skiff kestrel Q-ONE)
other=$(session tern kestrel Q-TWO)
listing "$one" "$other"
echo '.Ok.Sessions |= map(select(.id != "id-skiff"))' >"$WORK/after-carry.Q-TWO"
run --all
ends 0 "$case"
closes "moved 2, 2 read back whole by an arrival's file and 0 by the list alone; passed over 0" \
	"$case"
closes "of those moved, the list now holds skiff on no machine: it was read on osprey as it \
landed, so it ended since or the list dropped it; osprey's own record of the session says which" \
	"$case"
before "moved tern to osprey in" "of those moved, the list now holds" "$case"
# Two are said with «and» and each; of more than four, four by their
# addresses in order and how many more.
case="two moved that left the list since"
fresh
third=$(session wren kestrel Q-THREE)
listing "$one" "$other" "$third"
echo '.Ok.Sessions |= map(select(.id == "id-wren"))' >"$WORK/after-carry.Q-THREE"
run --all
ends 0 "$case"
says "of those moved, the list now holds skiff and tern on no machine: each was read on osprey \
as it landed, so it ended since" "$case"
case="five moved that left the list since"
fresh
six=()
for name in auk bittern crane dunlin egret fulmar; do
	six+=("$(session "$name" kestrel "Q-$name")")
done
listing "${six[@]}"
echo '.Ok.Sessions |= map(select(.id == "id-fulmar"))' >"$WORK/after-carry.Q-fulmar"
run --all
ends 0 "$case"
says "of those moved, the list now holds auk, bittern, crane, dunlin and 1 more on no machine: \
each was read on osprey" "$case"
case="each moved still on the list"
fresh
listing "$one" "$other"
run --all
ends 0 "$case"
never_says "of those moved, the list now holds" "$case"

echo "empties-a-machine-arrives: every case held"
