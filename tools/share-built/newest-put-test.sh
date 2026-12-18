# shellcheck shell=bash
# newest-put's test: over made carries of two machines' rows it says the
# newest main put as the newest whose every last row says a second, never
# one whose build still waits or that another machine waits for, counts
# the hour's mains from each machine's newest carry alone and none merged
# before the hour, reads past a torn line, and says a main put once its row is written again with a
# second; with --sweep removes only the carries a newer one replaced,
# leaving a young one, a folder that holds more and a fuller one a carry
# cut short would replace, and without it removes nothing; and says a
# wide rebuild put with its second and what stood, or not put yet where a
# main whose merge made one merged after, counting such rows with no
# main and none of over six hours ago. A carry whose folder's name holds
# a tab is neither read nor swept. A last row that begins «does not
# sign» owes no second: its main is put by the machines that sign, or by
# nobody, and its machine is named with the hour's mains it was counted
# out of.
#
#   bash newest-put-test.sh NEWEST-PUT
set -euo pipefail
script=$(readlink -f "$1")

work=$(mktemp -d "${TMPDIR:-/tmp}/newest-put-test.XXXXXX")
trap 'rm -rf "$work"' EXIT
cd "$work"
mkdir carries
now=1797590000
said=''

fail() {
  printf '%s\n' "$1" "newest-put said:" "  $said" >&2
  exit 1
}
# Runs newest-put with the words given, as of the test's second.
run() {
  said=$(NEWEST_PUT_NOW=$now bash "$script" "$@" "$work/carries" 2>&1)
}
# A main's name of forty of one letter.
main_of() {
  local run
  printf -v run '%40s' ''
  printf '%s' "${run// /$1}"
}
# A row: its ten fields, between tabs.
row() {
  printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\n' "$@"
}
# The file a carry of the machine $1 lands as at the stamp $2, which
# leads its folder's name after the machine's.
carry() {
  local landed=$work/carries/$1-$2-77/rows
  mkdir -p "$landed"
  printf '%s\n' "$landed/puts-$1.tsv"
}
# Makes the files named $1 seconds old as of the test's second: two
# hours for one a sweep may take, a minute for a young one.
aged() {
  local seconds=$1
  shift
  touch -d "@$((now - seconds))" "$@"
}

run
[[ $said == "newest-put: no row of a main has reached $work/carries" ]] ||
  fail "with no rows it didn't say that none has reached the folder"

# a: had and built both stood; b: handed on, not yet stood; c: its had
# stood, written after its build's row, which didn't; d: only had, stood
# thirty minutes after; and one merged two hours ago, which stood.
a=$(main_of a)
b=$(main_of b)
c=$(main_of c)
d=$(main_of d)
e=$(main_of e)
f=$(main_of f)
long_ago=$(main_of 1)
one=$(carry north 20261218T100000Z)
two=$(carry south 20261218T100000Z)
{
  # a's had row twice, as a main handed on for again has: the last one
  # speaks, whatever second the one before it says.
  row "$a" $((now - 3000)) 0 0 $((now - 1600)) 12 north had x x
  row "$a" $((now - 3000)) 0 0 $((now - 2300)) 12 north had x x
  row "$a" $((now - 3000)) 0 0 $((now - 1900)) 3 north built x x
  row "$b" $((now - 1500)) 0 0 0 40 north had x x
} > "$one"
{
  row "$c" $((now - 1000)) 0 0 0 2 south built x x
  row "$c" $((now - 1000)) 0 0 $((now - 500)) 5 south had x x
  row "$d" $((now - 3500)) 0 0 $((now - 1700)) 5 south had x x
  row "$long_ago" $((now - 7200)) 0 0 $((now - 7000)) 5 south had x x
  # Two torn lines: one cut short, and one whose main is no commit's name.
  echo "a torn line"
  row torn $((now - 100)) 0 0 $((now - 50)) 1 south had x x
  # b again, from a machine that had nothing new of it: its second puts
  # no main the first machine waits for.
  row "$b" $((now - 1500)) 0 0 $((now - 1000)) 0 south had x x
} > "$two"
# An older carry of the first machine says a main the newer doesn't.
stale=$(carry north 20261218T095000Z)
row "$e" $((now - 100)) 0 0 $((now - 50)) 1 north had x x > "$stale"
# A folder that holds more than the rows is nobody's to sweep.
other=$(carry south 20261218T094000Z)
: > "$other"
: > "${other%/rows/*}/another-file"
# A folder's name that holds a tab would be cut at it, and name another
# folder: such a carry is none.
odd=$work/carries/$'north\t20261218T110000Z-77'/rows/puts-north.tsv
mkdir -p "${odd%/*}"
nine=$(main_of 9)
row "$nine" $((now - 100)) 0 0 $((now - 50)) 1 north had x x > "$odd"
aged 7200 "$one" "$two" "$stale" "$other" "$odd"

run
put="newest-put: newest main put aaaaaaaaaaaa, merged 09:43:20Z, its outputs stood 10:01:40Z"
[[ $said == "$put (1100 s after its merge), 31 min ago;"* ]] ||
  fail "the newest main put isn't the newest whose build's outputs stood"
[[ $said != *cccccccccccc* ]] || fail "a main whose build hasn't stood was put by its had row"
[[ $said != *bbbbbbbbbbbb* ]] ||
  fail "a main one machine still waits for was put by another's row"
hour="of 4 mains merged in the last hour that a row names, 2 put, 1 inside twenty minutes"
[[ $said == *"$hour, the middle lag 1100 s" ]] ||
  fail "the hour doesn't count the mains of each machine's newest carry"
[[ $said != *eeeeeeeeeeee* ]] || fail "a carry a newer one replaced was read"
[[ $said != *999999999999* ]] || fail "a carry whose folder's name holds a tab was read"
if [ ! -e "$stale" ] || [ ! -e "$other" ]; then fail "without --sweep a carry was removed"; fi

# The first machine carries again: b's row once more, with its second.
three=$(carry north 20261218T101000Z)
{
  cat "$one"
  row "$b" $((now - 1500)) 0 0 $((now - 600)) 40 north had x x
} > "$three"
aged 60 "$three"
run --sweep
put="newest-put: newest main put bbbbbbbbbbbb, merged 10:08:20Z, its outputs stood 10:23:20Z"
hour="of 4 mains merged in the last hour that a row names, 3 put, 2 inside twenty minutes"
went="; swept 2 replaced carries, 0 stayed (the newest of their machine is smaller)"
[[ $said == "$put (900 s after its merge), 10 min ago; $hour, the middle lag 1100 s$went" ]] ||
  fail "a row written once more with its second didn't make its main put"
if [ -e "${stale%/rows/*}" ] || [ -e "${one%/rows/*}" ]; then
  fail "--sweep left a carry a newer one replaced"
fi
if [ ! -e "$three" ] || [ ! -e "$two" ] || [ ! -e "$other" ]; then
  fail "--sweep took a machine's newest carry or a folder that holds more than the rows"
fi

# A carry replaced while it is under two minutes old stays; and a newest
# carry cut short, smaller than the one it replaced, removes nothing of
# its machine.
full=$(carry north 20261218T101200Z)
cp "$three" "$full"
run --sweep
[ -e "$three" ] || fail "--sweep took a replaced carry of under two minutes ago"
rm -rf "${three%/rows/*}"
cut=$(carry north 20261218T101500Z)
head -c 100 "$full" > "$cut"
aged 7200 "$full" "$cut"
run --sweep
stays="; swept 0 replaced carries, 1 stayed (the newest of their machine is smaller)"
if [ ! -e "$full" ] || [[ $said != *"$stays" ]]; then
  fail "a carry cut short replaced a fuller one, or the line doesn't say one stayed"
fi
rm -rf "${cut%/rows/*}"
run
before=$said

# An old hand-on of kernels stood before the wide main merged; then the
# main's row; then a hand-on after it.
four=$(carry south 20261218T102000Z)
{
  cat "$two"
  row "$a" $((now - 3000)) 0 0 $((now - 2500)) 3 south wide - \
    "wide rebuild: handed on 3 outputs this store built: 3 linux-6.1"
} > "$four"
run
[[ $said == "$before; wide rebuild put 09:51:40Z (3 outputs: 3 linux-6.1)" ]] ||
  fail "kernels a machine built that stand aren't said with their second"
row "$f" $((now - 2000)) 0 $((now - 1900)) 0 0 south wide - \
  "wide rebuild: the merge moved modules/kernel/package.nix" >> "$four"
run
not_put="main ffffffffffff, merged 10:00:00Z, 33 min ago, moved modules/kernel/package.nix"
[[ $said == "$before; wide rebuild NOT PUT YET ($not_put)" ]] ||
  fail "a wide main merged after the last such put isn't said not put"
[[ $said == *"of 4 mains merged in the last hour that a row names, 3 put, 2 inside"* ]] ||
  fail "a wide row was counted as a main's hand-on"
row "$b" $((now - 1500)) 0 $((now - 400)) $((now - 300)) 2 south wide - \
  "wide rebuild: handed on 2 outputs this store built: linux-7.3.6 linux-7.3.6-modules" >> "$four"
run
stood="wide rebuild put 10:28:20Z (2 outputs: linux-7.3.6 linux-7.3.6-modules)"
[[ $said == "$before; $stood" ]] ||
  fail "a wide rebuild put isn't said with its second and what stood"
row "$d" $((now - 200)) 0 $((now - 100)) 0 1 south wide - \
  "wide rebuild: handed on 1 outputs this store built: linux-7.3.6-dev" >> "$four"
run
[[ $said == "$before; $stood" ]] ||
  fail "a hand-on of kernels still waited for was read as a wide main not put"
row "$c" $((now - 30000)) 0 0 $((now - 25000)) 1 south wide - \
  "wide rebuild: handed on 1 outputs this store built: qtbase-6.12.0" > "$four"
run
[[ $said != *"wide rebuild"* ]] || fail "a wide rebuild of over six hours ago was said"

[ -e "$odd" ] || fail "--sweep took a carry whose folder's name holds a tab"

# A machine whose key went: its rows of a, had and built, of b, of e and
# of a main merged before the hour begin «does not sign», and d it
# handed on whole and waits for. Once a key was named again it handed on
# for b, whose later row says a second and speaks for it. Another
# machine's row of a stood, and its row of c, which only holds those
# words further on, is waited for as any is. So a is put by the machine
# that signs, b by the one whose key came back, and e by nobody.
rm -rf "$work/carries"
mkdir "$work/carries"
five=$(carry east 20261218T100000Z)
six=$(carry west 20261218T100000Z)
gone="does not sign: this machine's nix signs nothing it builds; share-built: handed on 0"
{
  row "$a" $((now - 900)) 0 $((now - 700)) 0 0 east had x "$gone"
  row "$a" $((now - 900)) 0 $((now - 650)) 0 0 east built x "$gone"
  row "$b" $((now - 800)) 0 $((now - 600)) 0 0 east had x "$gone"
  row "$long_ago" $((now - 5000)) 0 $((now - 4000)) 0 0 east had x "$gone"
  row "$d" $((now - 700)) 0 $((now - 500)) 0 2 east had x x
  row "$e" $((now - 750)) 0 $((now - 550)) 0 0 east had x "$gone"
  row "$b" $((now - 800)) 0 $((now - 400)) $((now - 300)) 2 east had x x
} > "$five"
{
  row "$a" $((now - 900)) 0 $((now - 700)) $((now - 600)) 3 west had x x
  row "$c" $((now - 600)) 0 $((now - 500)) 0 1 west had x "the push said: does not sign"
} > "$six"
run
put="newest-put: newest main put bbbbbbbbbbbb, merged 10:20:00Z, its outputs stood 10:28:20Z"
hour="of 5 mains merged in the last hour that a row names, 2 put, 2 inside twenty minutes"
out="; east does not sign what it builds: counted out of 2 of the hour's mains"
[[ $said == "$put (500 s after its merge), 5 min ago; $hour, the middle lag 300 s$out" ]] ||
  fail "a row that begins «does not sign» was waited for, a main only such a machine handed on" \
    "for was put, one it handed on for since wasn't, or the machine isn't named once with the" \
    "hour's mains it was counted out of"

# Asked wrongly it ends 64.
status=0
bash "$script" > /dev/null 2>&1 || status=$?
[ "$status" = 64 ] || fail "with no folder it ended $status, not 64"
status=0
bash "$script" "$work/none" > /dev/null 2>&1 || status=$?
[ "$status" = 64 ] || fail "with a folder that doesn't stand it ended $status, not 64"
