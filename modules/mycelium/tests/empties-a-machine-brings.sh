#!/usr/bin/env bash
# Holds empties/a-machine.sh to what it says a carry brought of a
# session's scratch, read from the arrival's file: the files and bytes
# that came, each path that stayed on the machine left with its why,
# and a move that is not whole where the scratch was brought and not
# laid, or is said in a way that doesn't read. How a session is moved
# is held in empties-a-machine.sh, and whom it asks in
# empties-a-machine-asks.sh.
#
# Usage: tests/empties-a-machine-brings.sh EMPTIES [NODE [KIT]]
#
# NODE and KIT are as empties-a-machine-asks.sh takes them.
set -euo pipefail

# The kit may be handed in by its store path; shellcheck reads it from here.
# shellcheck source=SCRIPTDIR/empties-a-machine-kit.sh
. "${3:-$(dirname "$0")/empties-a-machine-kit.sh}" "$1" \
	"${2:-$(dirname "$0")/a-node-an-emptying-asks.sh}"

# No line it said holds these words.
never_says() {
	if grep -qF -- "$1" "$WORK/out"; then
		fail "$2: it said «$1»"
	fi
}

# Two sessions on kestrel, the first's arrival saying SCRATCH of its
# quest's scratch, moved one after the other.
brings() {
	fresh
	one=$(session skiff kestrel Q-ONE)
	other=$(session tern kestrel Q-TWO)
	listing "$one" "$other"
	printf '%s\n' "$1" >"$WORK/scratch.Q-ONE"
	run --all
}

# The run's end counts the scratch that came with CAME sessions apart
# from the UNSAID whose arrival's file said nothing of one, and says
# how many paths STAYED on the machine left.
counted() {
	local stayed="and $3 stayed on kestrel"
	local came="of their scratch: that of $1 came"
	closes "$came, of $2 its arrival's file says nothing, $stayed" "$case"
}

# What came is said under the move, and what stayed is named with its
# why: a move with paths that stayed is whole, and the next is asked.
case="a scratch that came"
brings '{"laid": true, "files": 3, "bytes": 2048, "more": 2, "stayed": [
	{"path": "notes/.env", "why": "it is hidden"}, {"path": "target"}]}'
ends 0 "$case"
says "moved skiff to osprey in" "$case"
closes "s; its arrival's file: whole" "$case"
closes "of skiff's scratch 3 files, 2048 bytes came to osprey" "$case"
closes "of skiff's scratch, stayed on kestrel: notes/.env (it is hidden)" "$case"
closes "of skiff's scratch, stayed on kestrel: target (it says no why)" "$case"
closes "of skiff's scratch, stayed on kestrel and not named: 2 more" "$case"
closes "of tern's scratch its arrival's file says nothing" "$case"
closes "moved 2, 2 read back whole by an arrival's file and 0 by the list alone; passed over 0" \
	"$case"
# The end counts apart what came and what no file said, and the paths
# that stayed, since a reader of the end alone stops the machine left.
counted 1 1 "4 paths"
ordered "share Q-ONE carry Q-ONE share Q-TWO carry Q-TWO" "$case"

# One file and one byte are said as one.
case="a scratch of one file"
brings '{"laid": true, "files": 1, "bytes": 1}'
ends 0 "$case"
closes "of skiff's scratch 1 file, 1 byte came to osprey" "$case"
never_says "stayed on kestrel:" "$case"
counted 1 1 "0 paths"

# A scratch with nothing in it came, and is said so.
case="a scratch of no file"
brings '{"laid": true, "files": 0, "bytes": 0, "stayed": []}'
ends 0 "$case"
closes "of skiff's scratch 0 files, 0 bytes came to osprey" "$case"

# Sixteen paths that stayed are named; the rest are counted with those
# the arrival itself left unnamed.
case="a scratch that left many"
many=$(jq -nc '{laid: true, files: 2, bytes: 9, more: 3,
	stayed: [range(1; 19) | {path: "p\(.)", why: "w"}]}')
brings "$many"
ends 0 "$case"
closes "of skiff's scratch, stayed on kestrel: p16 (w)" "$case"
never_says "p17 (w)" "$case"
closes "of skiff's scratch, stayed on kestrel and not named: 5 more" "$case"
counted 1 1 "21 paths"

# A path and a why are a session's words: no control character of
# theirs is said, and each is cut at 200 characters.
case="a path that is no plain words"
long=$(printf 'x%.0s' {1..300})
odd=$(jq -nc --arg long "$long" '{laid: true, files: 1, bytes: 2,
	stayed: [{path: "a\u001b[2Jb\nc", why: $long}]}')
brings "$odd"
ends 0 "$case"
closes "of skiff's scratch, stayed on kestrel: a [2Jb c (${long:0:200})" "$case"
counted 1 1 "1 path"
if grep -q $'\e' "$WORK/out"; then
	fail "$case: a control character of the session's reached the run's lines"
fi

# A scratch brought and not laid where the session landed is a move
# not whole: the run stops at 1 there and asks no other.
case="a scratch not laid"
brings '{"laid": false, "files": 4, "bytes": 77, "stayed": [{"path": "big.bin", "why": "w"}]}'
ends 1 "$case"
says "STOPS: skiff stands on osprey after" "$case"
closes "s, and its arrival's file says its scratch wasn't laid there (4 files, 77 bytes)" \
	"$case"
closes "left: skiff (Q-ONE): on osprey, its scratch not laid there" "$case"
closes "moved 0, 0 read back whole by an arrival's file and 0 by the list alone; passed over 0" \
	"$case"
never_says "moved skiff to osprey" "$case"
never_says "of their scratch" "$case"
ordered "share Q-ONE carry Q-ONE" "$case"

# What doesn't read as a scratch is no word that it came: the run
# stops at 1 there too, whichever way it doesn't read.
unread() {
	case="a scratch said as $1"
	brings "$1"
	ends 1 "$case"
	says "STOPS: skiff stands on osprey after" "$case"
	closes "s, and what its arrival's file says of its scratch can't be read" "$case"
	closes "left: skiff (Q-ONE): on osprey, what came of its scratch not read" "$case"
	never_says "moved skiff to osprey" "$case"
	ordered "share Q-ONE carry Q-ONE" "$case"
}
unread '"laid"'
unread 'null'
unread '{"files": 1, "bytes": 1}'
unread '{"laid": "true", "files": 1, "bytes": 1}'
unread '{"laid": true, "files": -1, "bytes": 1}'
unread '{"laid": true, "files": 1.5, "bytes": 1}'
unread '{"laid": true, "files": 1, "bytes": "many"}'
unread '{"laid": true, "files": 1, "bytes": 1, "more": "some"}'
# A count past what the shell sums is no count: summed, it would end
# the run by the shell's own error after the session moved.
unread '{"laid": true, "files": 1, "bytes": 1, "more": 1e300}'
unread '{"laid": true, "files": 1, "bytes": 9223372036854775808}'
unread '{"laid": true, "files": 1, "bytes": 1, "stayed": "target"}'
unread '{"laid": true, "files": 1, "bytes": 1, "stayed": ["target"]}'
unread '{"laid": true, "files": 1, "bytes": 1, "stayed": [{"why": "w"}]}'
unread '{"laid": true, "files": 1, "bytes": 1, "stayed": {"a": {"path": "p"}}}'

# With no folder of arrivals named no arrival's file is read, so
# the session is moved and nothing is said of a scratch.
case="no folder of arrivals"
fresh
one=$(session skiff kestrel Q-ONE)
listing "$one"
echo '{"laid": false, "files": 1, "bytes": 1}' >"$WORK/scratch.Q-ONE"
ended=0
bash "$empties" --from kestrel --to osprey --state "$WORK/state" --all \
	>"$WORK/out" 2>"$WORK/err" || ended=$?
ends 0 "$case"
says "moved skiff to osprey in" "$case"
never_says "scratch" "$case"

echo "empties-a-machine-brings: every case held"
