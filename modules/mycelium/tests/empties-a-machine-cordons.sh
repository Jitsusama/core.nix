#!/usr/bin/env bash
# Holds empties/a-machine.sh to how it cordons the machine left: given
# the placing node's file of taints, it asks the machine's own act
# `cordon` and lays that machine's line in the file before a share or
# a carry is asked, so nothing is started or landed on a machine being
# emptied, and asks no act of a machine whose own declaration holds
# the taint already; it asks nothing where either fails, saying which
# and the way on; a dry run and a run with no file named mark nothing; and
# called off, it asks the act `uncordon` and takes its own line away,
# no other's. How a session is moved is held in empties-a-machine.sh.
#
# Usage: tests/empties-a-machine-cordons.sh EMPTIES [NODE [KIT]]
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
own="kestrel cordoned being emptied onto osprey"
others="osprey passed-over work disk at 63% or over"
# How each line of a cordon made, refused or lifted opens.
laid="cordons kestrel before anything is asked: its own"
not="kestrel can't be cordoned, so nothing is asked:"
lifts="lifts kestrel's cordon: its own act uncordon ran"

# The file of taints a case starts from: another machine's line alone.
taints() {
	file="$WORK/taints"
	printf '%s\n' "$others" "$@" >"$file"
}
# The file holds these lines and no others, in this order.
holds() {
	local of=$1 got want
	shift
	got=$(tr '\n' '|' <"$file")
	want=$(printf '%s|' "$@")
	[[ "$got" == "$want" ]] || fail "$of: the file of taints holds «$got»"
}
# The asks of the node were these words, in this order, before any other.
first_asked() {
	local first
	first=$(head -n 1 "$WORK/calls")
	[[ "$first" == "$1" ]] || fail "$2: it first asked «$first», not «$1»"
}

# The machine left is cordoned before anything else is asked of the
# node but the two machines' fitness and, once, whether the machine
# left answers of its own sessions, which reads none it is judged
# by: its own act, then its line.
case="a machine cordoned first"
fresh
listing "$one"
taints
run --all --cordons "$file"
ends 0 "$case"
asked "act cordon --on kestrel" "$case"
says "$laid act cordon ran, and $file names it" "$case"
before "cordons kestrel before anything is asked" "moved 1" "$case"
holds "$case" "$others" "$own"
ordered "share Q-ONE carry Q-ONE" "$case"
if ! awk '/^act cordon /{a = NR} /^sessions --on /{there++}
	/^(share|carry|sessions -o)/ || (/^sessions --on / && there > 1) {if (!b) b = NR}
	END {exit !(a && b && a < b && there > 1)}' "$WORK/calls"; then
	fail "$case: the act was not asked before the sessions judged by, a share or a carry"
fi

# A line another laid for the machine stands as it is, and none is
# laid beside it.
case="a machine another cordoned already"
fresh
listing "$one"
taints "kestrel cordoned by a hand"
run --all --cordons "$file"
ends 0 "$case"
holds "$case" "$others" "kestrel cordoned by a hand"

# A machine the list says declares the taint already is asked no act,
# and its line is laid all the same.
case="a machine whose own declaration says it already"
fresh
declares=$(machine kestrel '{"declared":{"taints":[{"key":"cordoned","effect":"never"}]}}')
made "$declares" "$osprey"
listing "$one"
taints
run --all --cordons "$file"
ends 0 "$case"
says "$laid declaration says it already, and $file names it" "$case"
holds "$case" "$others" "$own"
if grep -q '^act ' "$WORK/calls"; then
	fail "$case: an act was asked"
fi

# A dry run marks nothing and says what it would.
case="a dry run with the file named"
fresh
listing "$one"
taints
run --all --dry --cordons "$file"
ends 0 "$case"
says "would cordon kestrel by its own act cordon and a line in $file" "$case"
holds "$case" "$others"
if grep -q '^act ' "$WORK/calls"; then
	fail "$case: an act was asked"
fi

# A landing machine that isn't fit ends the run before any mark.
case="a landing machine that takes no arrival"
fresh
stopped=$(machine osprey '{"state":"stopped"}')
made "$kestrel" "$stopped"
listing "$one"
taints
run --all --cordons "$file"
ends 77 "$case"
holds "$case" "$others"
if grep -q '^act ' "$WORK/calls"; then
	fail "$case: an act was asked"
fi

# The machine's own act failing, nothing is asked and no line laid;
# what the act said is passed through, with no escape in it.
case="an act that fails"
fresh
listing "$one"
taints
printf '3\nkestrel declares no act \033[31mcordon\n' >"$WORK/act-ends.cordon"
run --all --cordons "$file"
ends 69 "$case"
says "kestrel declares no act [31mcordon" "$case"
closes "$not its own act cordon ended 3; what it said is above" "$case"
before "kestrel declares no act" "kestrel can't be cordoned" "$case"
asked_nothing "$case"
holds "$case" "$others"
never_says "--calls-off lifts it" "$case"
if grep -q $'\x1b' "$WORK/out"; then
	fail "$case: the escape is said as it came"
fi

# A file that is none is refused before the act is asked.
case="a file of taints that is none"
fresh
listing "$one"
file="$WORK/no-such-file"
run --all --cordons "$file"
ends 69 "$case"
closes "$not $file is no file that can be written; name the placing node's file of taints" \
	"$case"
asked_nothing "$case"
[[ ! -e "$file" ]] || fail "$case: the file was made"
if grep -q '^act ' "$WORK/calls"; then
	fail "$case: an act was asked"
fi

# A file another holds locked past the wait: the act ran, so the run
# says so and how it is lifted, and asks nothing.
case="a file of taints that stays locked"
fresh
listing "$one"
taints
printf '#!%s\nexit 1\n' "$BASH" >"$WORK/bin/flock"
chmod +x "$WORK/bin/flock"
run --all --cordons "$file"
rm "$WORK/bin/flock"
ends 69 "$case"
closes "$not $file stayed locked 30 seconds; run it again" "$case"
says "kestrel's own act cordon ran before that; --calls-off lifts it" "$case"
asked_nothing "$case"
holds "$case" "$others"

# The file written beside is made new by mktemp, at a name nobody
# could lay ahead of it as a link, and none is left once it is renamed.
case="a file beside that is made new"
fresh
listing "$one"
taints
makes=$(command -v mktemp)
printf '#!%s\nprintf "%%s\\n" "$*" >>"%s"\nexec "%s" "$@"\n' \
	"$BASH" "$WORK/made-beside" "$makes" >"$WORK/bin/mktemp"
chmod +x "$WORK/bin/mktemp"
run --all --cordons "$file"
rm "$WORK/bin/mktemp"
ends 0 "$case"
holds "$case" "$others" "$own"
if ! grep -qxF "$file.XXXXXXXX" "$WORK/made-beside" 2>/dev/null; then
	fail "$case: the file beside was not made new by mktemp"
fi
left=$(find "$WORK" -maxdepth 1 -name 'taints.*' ! -name taints.lock | wc -l)
((left == 0)) || fail "$case: $left files were left beside the file of taints"

# A lock laid as a link to another file is opened, never emptied.
case="a lock that is a link"
fresh
listing "$one"
taints
echo kept >"$WORK/another"
ln -s "$WORK/another" "$file.lock"
run --all --cordons "$file"
rm "$file.lock"
ends 0 "$case"
kept=$(cat "$WORK/another")
[[ "$kept" == kept ]] || fail "$case: the file the lock pointed at holds «$kept»"

# Called off, it asks the act that lifts and takes its own line away,
# no other machine's and no other's of this machine, and asks nothing
# else of the node but its list of sessions, for the orders it takes
# back (empties-a-machine-stands.sh).
case="an emptying called off"
fresh
taints "$own" "osprey cordoned being emptied onto kestrel"
ended=0
bash "$empties" --from kestrel --cordons "$file" --calls-off \
	>"$WORK/out" 2>"$WORK/err" || ended=$?
ends 0 "$case"
first_asked "act uncordon --on kestrel" "$case"
asks=$(tr '\n' '|' <"$WORK/calls")
[[ "$asks" == "act uncordon --on kestrel|sessions -o json|" ]] ||
	fail "$case: the node was asked «$asks», not the act and then its list"
closes "$lifts, and $file names it no more" "$case"
holds "$case" "$others" "osprey cordoned being emptied onto kestrel"

# A line another laid for the machine is not this program's to lift.
case="an emptying called off beside another's line"
fresh
taints "kestrel cordoned by a hand" "$own"
ended=0
bash "$empties" --from kestrel --cordons "$file" --calls-off \
	>"$WORK/out" 2>"$WORK/err" || ended=$?
ends 0 "$case"
closes "$lifts; a line another laid in $file names it still" "$case"
holds "$case" "$others" "kestrel cordoned by a hand"

# The act that lifts failing, the line stays.
case="an emptying called off whose act fails"
fresh
taints "$own"
printf '4\nno\n' >"$WORK/act-ends.uncordon"
ended=0
bash "$empties" --from kestrel --cordons "$file" --calls-off \
	>"$WORK/out" 2>"$WORK/err" || ended=$?
ends 69 "$case"
closes "kestrel's cordon can't be lifted: its own act uncordon ended 4; what it said is above" \
	"$case"
holds "$case" "$others" "$own"

# Called off with no file named, it is asked wrongly and asks nothing.
case="called off with no file"
fresh
ended=0
bash "$empties" --from kestrel --calls-off >"$WORK/out" 2>"$WORK/err" || ended=$?
ends 64 "$case"
grep -qF -- "--calls-off wants --from MACHINE and --cordons FILE, whose cordon it lifts" \
	"$WORK/err" || fail "$case: it never said what it wants"
[[ ! -e "$WORK/calls" ]] || fail "$case: the node was asked"

echo "empties-a-machine-cordons: every case held"
