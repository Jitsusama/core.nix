#!/usr/bin/env bash
# Holds empties/a-machine.sh to how it gives a quest before it asks
# its carry: the giving is asked with a second's wait; a quest the
# landing machine doesn't hold by then is waited for beside the
# others, so the next quest is given and its carry asked meanwhile,
# and the first one's carry is asked as its own gift is held; no more
# sessions are given or out at once than may be out; a gift the
# landing machine holds more of at the end of a wait is waited for
# once more, and one it holds no more of is passed over in the words
# a giving that failed always had; and a gift still waited for as the
# asking stops is told to end, its session said left; and a gift
# whose wait ended and left no answer is passed over, the run going
# on to the next. What a gift waited for answers is kept under the
# login's runtime folder, where it has one, and nothing of it is
# left there. How a session is moved is held in
# empties-a-machine.sh.
#
# Usage: tests/empties-a-machine-gives.sh EMPTIES [NODE [KIT]]
#
# NODE and KIT are as empties-a-machine-asks.sh takes them.
set -euo pipefail

# The kit may be handed in by its store path; shellcheck reads it from here.
# shellcheck source=SCRIPTDIR/empties-a-machine-kit.sh
. "${3:-$(dirname "$0")/empties-a-machine-kit.sh}" "$1" \
	"${2:-$(dirname "$0")/a-node-an-emptying-asks.sh}"

one=$(session skiff kestrel Q-ONE)
other=$(session tern kestrel Q-TWO)
lacks="files at kestrel's versions after"
ungiven_to="passes over skiff: its quest wasn't given to osprey"
ungiven="$ungiven_to: osprey holds"

# The first asking that opens with some words came before the first
# that opens with others.
asked_before() {
	awk -v first="$1" -v second="$2" '
		!a && index($0, first) == 1 { a = NR }
		!b && index($0, second) == 1 { b = NR }
		END { exit !(a && b && a < b) }' "$WORK/calls" ||
		fail "$3: it didn't ask «$1» before it asked «$2»"
}

# No carry was asked, whatever was given.
carried_none() {
	if grep -qE '(^| )carry ' "$WORK/calls"; then
		fail "$1: a carry was asked"
	fi
}

# A quest the landing machine doesn't hold after a second is waited
# for beside the others: the next quest is given and carried while it
# waits, and its own carry is asked once its gift is held. The
# stand-in holds Q-ONE only once Q-TWO's carry was asked.
case="a gift not yet held, and another quest"
fresh
listing "$one" "$other"
echo Q-TWO >"$WORK/share-slow.Q-ONE"
run --all --at-once 2
ends 0 "$case"
says "waits for osprey to hold Q-ONE, and asks others meanwhile: osprey holds 0 of Q-ONE's 3 \
$lacks 1 s; it lacks record/a.md and 2 more" "$case"
asked_before "carry Q-TWO " "carry Q-ONE " "$case"
asked "share Q-ONE --to osprey --for-a-session --wait --within 1" "$case"
asked "share Q-ONE --to osprey --for-a-session --wait --within 120" "$case"
says "moved tern to osprey" "$case"
says "moved skiff to osprey" "$case"
never_says "passes over" "$case"

# No more sessions are given or out at once than may be out: asked
# one at a time, the next quest is given only once the first one's
# wait ended. The stand-in holds no more of Q-ONE at that wait's end.
case="a gift not yet held, asked one at a time"
fresh
listing "$one" "$other"
echo 0 >"$WORK/share-rises.Q-ONE"
run --all
ends 0 "$case"
ordered "share Q-ONE share Q-ONE share Q-TWO carry Q-TWO" "$case"
closes "$ungiven 0 of Q-ONE's 3 $lacks 120 s; it lacks record/a.md and 2 more" "$case"
says "moved tern to osprey" "$case"

# A gift the landing machine holds more of as a wait ends is waited
# for once more, each time it does.
case="a gift the landing machine holds more of at each wait"
fresh
listing "$one"
printf '1\n2\n' >"$WORK/share-rises.Q-ONE"
run --all
ends 0 "$case"
ordered "share Q-ONE share Q-ONE share Q-ONE share Q-ONE carry Q-ONE" "$case"
again="waits once more for osprey to hold Q-ONE: it holds"
says "$again 1 of its files, and held 0 at the wait before" "$case"
says "$again 2 of its files, and held 1 at the wait before" "$case"
says "moved skiff to osprey" "$case"

# One it holds no more of than at the wait before is passed over, in
# the words of a giving that failed.
case="a gift the landing machine holds no more of"
fresh
listing "$one"
printf '1\n1\n' >"$WORK/share-rises.Q-ONE"
run --all
ends 0 "$case"
ordered "share Q-ONE share Q-ONE share Q-ONE" "$case"
closes "$ungiven 1 of Q-ONE's 3 $lacks 120 s; it lacks record/a.md and 1 more" "$case"
carried_none "$case"

# A gift still waited for as the asking stops is told to end, and its
# session is said left: the node carried one this run asked no carry
# of with Q-TWO, which stops the asking while Q-ONE is waited for.
case="a gift waited for as the asking stops"
fresh
listing "$one" "$other"
echo Q-NONE >"$WORK/share-slow.Q-ONE"
echo wren >"$WORK/carry-handed.Q-TWO"
run --all --at-once 2
ends 1 "$case"
says "STOPS: the node carried wren with tern" "$case"
closes "left: skiff (Q-ONE): not asked, the asking stopped before osprey said it holds its quest" \
	"$case"
never_says "moved skiff" "$case"

# A gift whose wait was ended from outside, so that it left no
# answer, is passed over as a quest that wasn't given, and the run
# goes on to the next quest: it waits for no answer that can't come.
case="a gift whose wait ended and left no answer"
fresh
listing "$one" "$other"
: >"$WORK/share-dies.Q-ONE"
run --all
ends 0 "$case"
ordered "share Q-ONE share Q-ONE share Q-TWO carry Q-TWO" "$case"
says "$ungiven_to: the gift's wait ended and left no answer" "$case"
says "moved tern to osprey" "$case"

# What a gift waited for answers is kept, while the run lasts, under
# the login's runtime folder, which the harness's fence lays empty, and
# not beside what the run keeps for a later one; nothing of it is
# left as the run ends.
case="a gift waited for, in a login with a runtime folder"
fresh
listing "$one"
echo 0 >"$WORK/share-rises.Q-ONE"
: >"$WORK/share-kept"
mkdir "$WORK/runtime" "$WORK/state"
# Each as the stand-in reads it of an open file: with no link in it.
runtime=$(realpath "$WORK/runtime")
state=$(realpath "$WORK/state")
XDG_RUNTIME_DIR="$WORK/runtime" run --all
ends 0 "$case"
ordered "share Q-ONE share Q-ONE" "$case"
grep -qF -- "$runtime/" "$WORK/share-kept" ||
	fail "$case: its wait's answer wasn't kept under the runtime folder"
if grep -qF -- "$state/" "$WORK/share-kept"; then
	fail "$case: its wait's answer was kept under the state folder"
fi
left_there=$(ls -A "$WORK/runtime")
[[ -z "$left_there" ]] || fail "$case: it left $left_there under the runtime folder"

echo "empties-a-machine-gives: every case held"
