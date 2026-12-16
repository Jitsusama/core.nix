#!/usr/bin/env bash
# Holds empties/a-machine.sh to what it says of a carry that failed at
# a step: a carry says each step as a line of JSON and ends on a line
# that says only which step failed «as it said», so the session is
# passed over with that line and the failed step's own words after
# it, and a refusal that ends on its own reason is said as it came.
# How a session is moved, and what else a refusal does to a run, is
# held in empties-a-machine.sh.
#
# Usage: tests/empties-a-machine-refused.sh EMPTIES [NODE [KIT]]
#
# NODE is the stand-in mycelium, a-node-an-emptying-asks.sh beside this
# unless said, and KIT what the cases stand on, empties-a-machine-kit.sh
# beside this unless said.
set -euo pipefail

# The kit may be handed in by its store path; shellcheck reads it from here.
# shellcheck source=SCRIPTDIR/empties-a-machine-kit.sh
. "${3:-$(dirname "$0")/empties-a-machine-kit.sh}" "$1" \
	"${2:-$(dirname "$0")/a-node-an-emptying-asks.sh}"

one=$(session skiff kestrel Q-ONE)
refused="its carry was refused, and nothing moved"
ends_on="mycelium: Q-ONE wasn't carried to osprey: its Find failed, as it said"

# PUR3W9, 16 December 2026: a carry whose find failed was said only
# as «its Find failed, as it said», and what it said was dropped, so
# nobody could tell which of five reasons kept the session.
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

echo "empties-a-machine-refused: every case held"
