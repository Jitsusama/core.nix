#!/usr/bin/env bash
# Holds empties/a-machine.sh to what it says a carry brought of a
# session's scratch, read from the arrival's file: the files and bytes
# that came, each path that stayed on the machine left with its why,
# as one that may be needed or one that stays by design, the rows it
# keeps of those that may be needed and what it says of letting the
# machine go, and a move that is not whole where the scratch was
# brought and not laid, or is said in a way that doesn't read, but
# for a session that came on ahead of its scratch's archive. How a
# session is moved is held in empties-a-machine.sh, and whom it asks
# in empties-a-machine-asks.sh.
#
# Usage: tests/empties-a-machine-brings.sh EMPTIES [NODE [KIT]]
#
# NODE and KIT are as empties-a-machine-asks.sh takes them.
set -euo pipefail

# The kit may be handed in by its store path; shellcheck reads it from here.
# shellcheck source=SCRIPTDIR/empties-a-machine-kit.sh
. "${3:-$(dirname "$0")/empties-a-machine-kit.sh}" "$1" \
	"${2:-$(dirname "$0")/a-node-an-emptying-asks.sh}"

tab=$'\t'
kept="$WORK/state/stayed-needed.tsv"
bars="kestrel is not to be released:"
goes="kestrel goes once a later row of stayed-needed.tsv says each was laid elsewhere or \
isn't needed"

# A row it is to have kept of what stayed, less when, a call a row:
# skiff or tern, on kestrel, the PATH, then WHY.
want=""
row() {
	local quest=Q-ONE
	[[ "$1" == skiff ]] || quest=Q-TWO
	want+="${want:+$'\n'}kestrel$tab$1$tab$quest$tab$2$tab$3"
}

# The rows it kept of what stayed are those said since the last look
# (`row`), and no other. A row whose why opens «laid: » or «not
# needed: » ends a row, so each why it kept opens with a word of its
# own, whatever a session's arrival said.
keeps() {
	local rows
	rows=$(cut -f2- "$kept" 2>/dev/null) || rows=""
	[[ "$rows" == "$want" ]] || fail "$1: it kept «$rows» of what stayed, not «$want»"
	if cut -f6 "$kept" 2>/dev/null | grep -qvE "^(stayed|not told): "; then
		fail "$1: a why it kept opens with no word of its own"
	fi
	want=""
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
may="stayed on kestrel and may be needed"
closes "of skiff's scratch, $may: notes/.env (it is hidden)" "$case"
closes "of skiff's scratch, $may: target (it says no why)" "$case"
closes "of skiff's scratch, stayed on kestrel and not named: 2 more" "$case"
closes "of tern's scratch its arrival's file says nothing" "$case"
# A scratch no file says came may be needed, all of it: what stayed
# of it is not told, and its row says so.
nothing="not told: its arrival's file says nothing of it"
closes "of tern's scratch, $may: all of it ($nothing)" "$case"
# An arrival that says no count of its own has every path it doesn't
# name counted as one that may be needed, and each is kept as a row:
# when, the machine left, the session, its quest, the path and why.
row skiff notes/.env "stayed: it is hidden"
row skiff target "stayed: it says no why"
row skiff "2 not named" "stayed: its arrival's file names no more"
row tern "all of it" "$nothing"
keeps "$case"
if grep -qvE "^[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{2}:[0-9]{2}:[0-9]{2}Z$tab" "$kept"; then
	fail "$case: a row it kept doesn't begin with an instant"
fi
# A whole scratch is no path: each is counted apart, and under them
# is said what lets the machine go.
closes "$bars 4 paths that may be needed and all of 1 session's scratch stayed there, of \
skiff, tern" "$case"
closes "$goes" "$case"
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
never_says "of skiff's scratch, stayed on kestrel" "$case"
counted 1 1 "0 paths"
row tern "all of it" "$nothing"
keeps "$case"
# A count of none is left out.
closes "$bars all of 1 session's scratch stayed there, of tern" "$case"
closes "$goes" "$case"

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
closes "of skiff's scratch, $may: p16 (w)" "$case"
never_says "p17 (w)" "$case"
closes "of skiff's scratch, stayed on kestrel and not named: 5 more" "$case"
counted 1 1 "21 paths"
# A path that isn't said is kept all the same.
rows=$(cut -f5 "$kept" | tr '\n' ' ')
[[ "$rows" == *" p17 p18 3 not named all of it " ]] ||
	fail "$case: of the paths not said it kept «$rows»"
closes "$bars 21 paths that may be needed and all of 1 session's scratch stayed there, of \
skiff, tern" "$case"

# A path and a why are a session's words: no control character of
# theirs is said, and each is cut at 200 characters.
case="a path that is no plain words"
long=$(printf 'x%.0s' {1..300})
odd=$(jq -nc --arg long "$long" '{laid: true, files: 1, bytes: 2,
	stayed: [{path: "a\u001b[2Jb\nc", why: $long}]}')
brings "$odd"
ends 0 "$case"
closes "of skiff's scratch, $may: a [2Jb c (${long:0:200})" "$case"
counted 1 1 "1 path"
# And none reaches the file, where a tab or a line's end of the
# session's would make a row of its own.
row skiff "a [2Jb c" "stayed: ${long:0:200}"
row tern "all of it" "$nothing"
keeps "$case"
if grep -q $'\e' "$WORK/out"; then
	fail "$case: a control character of the session's reached the run's lines"
fi

# A why is a session's words too. A later row whose why opens
# «laid: » or «not needed: » ends a row, so one a session wrote that
# way is kept behind this program's own word and ends none.
case="a why that opens as a row's end does"
brings '{"laid": true, "files": 1, "bytes": 2, "stayed": [
	{"path": "a", "why": "laid: by a hand"},
	{"path": "b", "why": "not needed: its session says so"}]}'
ends 0 "$case"
closes "of skiff's scratch, $may: a (laid: by a hand)" "$case"
row skiff a "stayed: laid: by a hand"
row skiff b "stayed: not needed: its session says so"
row tern "all of it" "$nothing"
keeps "$case"
closes "$bars 2 paths that may be needed and all of 1 session's scratch stayed there, of \
skiff, tern" "$case"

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
# What the arrival names as left is kept, and the machine left is not
# to be let go.
closes "of skiff's scratch, $may: big.bin (w)" "$case"
row skiff big.bin "stayed: w"
keeps "$case"
closes "$bars 1 path that may be needed stayed there, of skiff" "$case"
closes "$goes" "$case"

# One that names nothing left is kept whole.
case="a scratch not laid that names nothing"
brings '{"laid": false, "files": 0, "bytes": 0}'
ends 1 "$case"
row skiff "all of it" "stayed: its scratch wasn't laid on osprey"
keeps "$case"
closes "$bars all of 1 session's scratch stayed there, of skiff" "$case"

# A session comes on ahead of its scratch's archive where that is
# all it lacks, and its own pi lays the archive once it lands. Its
# arrival names that archive, by the session's own id, among what
# stayed and may be needed: such a session moved, the next is asked,
# and the row kept of the archive bars the machine left until a run
# reads it laid (empties-a-machine-laid-late.sh).
absent="the archive isn't here, 428.4 MiB by its done file"
ahead() {
	jq -nc --arg path "$1" --arg why "$absent" --argjson more "${2:-[]}" '
		{laid: false, files: 0, bytes: 0,
			stayed: ([{path: $path, why: $why}] + $more)}'
}
case="a scratch whose archive is still to land"
own=$(ahead id-skiff.scratch.tar '[{"path": "big.bin", "why": "w"}]')
brings "$own"
ends 0 "$case"
never_says "STOPS" "$case"
says "moved skiff to osprey in" "$case"
closes "of skiff's scratch the archive is still to land on osprey (0 files, 0 bytes laid \
there): the session's pi lays it as a turn of the session next begins there, and a later run \
here ends the row kept of it" "$case"
closes "of skiff's scratch, $may: id-skiff.scratch.tar ($absent)" "$case"
closes "of skiff's scratch, $may: big.bin (w)" "$case"
row skiff id-skiff.scratch.tar "stayed: $absent"
row skiff big.bin "stayed: w"
row tern "all of it" "$nothing"
keeps "$case"
closes "$bars 2 paths that may be needed and all of 1 session's scratch stayed there, of \
skiff, tern" "$case"
closes "$goes" "$case"
closes "moved 2, 2 read back whole by an arrival's file and 0 by the list alone; passed over 0" \
	"$case"
# The end counts it apart from a scratch that came.
closes "of their scratch: that of 0 came, of 1 its arrival's file says nothing, of 1 the \
archive is still to land, and 2 paths stayed on kestrel" "$case"
ordered "share Q-ONE carry Q-ONE share Q-TWO carry Q-TWO" "$case"

# Any other archive it names is no word that its own follows: another
# session's, one it says stays by design, and one named past the
# sixty-four paths that are read stop the run as a scratch not laid.
# So does its own where it landed and wasn't laid, which no pi reads
# again by itself; where only its packing's list names it, which is
# the done file's word and a fenced command's to write; and a scratch
# that went in parts, whose row no later run ends.
stops_at() {
	case="a scratch not laid that names $1"
	brings "$2"
	ends 1 "$case"
	closes "left: skiff (Q-ONE): on osprey, its scratch not laid there" "$case"
	never_says "moved skiff to osprey" "$case"
	never_says "still to land" "$case"
	ordered "share Q-ONE carry Q-ONE" "$case"
}
# Each word is made on a line of its own, so a jq that fails ends the run.
own=$(ahead id-skiff.scratch.tar)
word=$(ahead id-tern.scratch.tar)
stops_at "another session's archive" "$word"
word=$(ahead notes/id-skiff.scratch.tar)
stops_at "a file under a folder named as its archive is" "$word"
word=$(jq -c '.stayed[0].needed = false' <<<"$own")
stops_at "its archive as one that stays by design" "$word"
word=$(jq -c '.stayed[0].needed = false | .stayedNeeded = "many"' <<<"$own")
stops_at "its archive as one that stays by design, beside a count that doesn't read" "$word"
word=$(jq -c '.stayed[0].why = "the laying failed (ENOSPC: no space left on device)"' <<<"$own")
stops_at "its archive as one that landed and wasn't laid" "$word"
word=$(jq -nc --arg why "$absent" '
	{laid: false, files: 0, bytes: 0, stayed: [],
		packed: {stayed: [{path: "id-skiff.scratch.tar", why: $why}]}}')
stops_at "its archive only among what its packing left" "$word"
word=$(jq -nc '
	{laid: false, files: 0, bytes: 0, stayed: [{path: "bulk/kestrel/",
		why: "its parts aren\u0027t all here yet, 2 of them"}]}')
stops_at "its parts as still to come" "$word"
word=$(jq -nc --arg why "$absent" '
	{laid: false, files: 0, bytes: 0, stayed: ([range(1; 65) | {path: "p\(.)", why: "w"}]
		+ [{path: "id-skiff.scratch.tar", why: $why}])}')
stops_at "its archive past the paths that are read" "$word"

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
	row skiff "all of it" "stayed: what its arrival's file says of its scratch can't be read"
	keeps "$case"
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
unread '{"laid": true, "files": 1, "bytes": 1, "packed": "target"}'
unread '{"laid": true, "files": 1, "bytes": 1, "packed": {"stayed": ["target"]}}'
unread '{"laid": true, "files": 1, "bytes": 1, "packed": {"stayed": {"a": {"path": "p"}}}}'
unread '{"laid": true, "files": 1, "bytes": 1, "packed": {"more": -1}}'
# The largest whole number that reads is the last jq says digit for
# digit; the one after it doesn't read.
unread '{"laid": true, "files": 1, "bytes": 9007199254740992}'
case="a count at the bound"
brings '{"laid": true, "files": 1, "bytes": 9007199254740991}'
ends 0 "$case"
closes "of skiff's scratch 1 file, 9007199254740991 bytes came to osprey" "$case"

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
never_says "came to osprey" "$case"
# What came of it isn't read, so it may be needed, all of it.
unnamed="not told: no folder of arrivals was named, so what came of it isn't read"
closes "of skiff's scratch, $may: all of it ($unnamed)" "$case"
row skiff "all of it" "$unnamed"
keeps "$case"

echo "empties-a-machine-brings: every case held"
