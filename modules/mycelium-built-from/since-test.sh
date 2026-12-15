#!/usr/bin/env bash
# Holds since.sh, built as the command named first, to each case: what
# it writes when it first meets a commit, that it leaves that line alone
# afterwards, that it never leaves less than a whole line, and that a
# clock before the commit's own moment writes nothing and leaves a line
# kept as it is, that a folder not the line's own is left alone, and
# that a first word that is no commit is refused. Named a second file,
# the step a machine's activation runs, it holds that step to ending
# well where the line can't be kept.
set -euo pipefail
since=$1
step=${2:-}
here=$(mktemp -d)
one=0123456789abcdef0123456789abcdef01234567
other=fedcba9876543210fedcba9876543210fedcba98
file=$here/state/since

fail() {
  echo "since: $1" >&2
  exit 1
}

# Fail by the words named unless the file holds one line and no more.
one_line() {
  local count
  count=$(wc -l < "$file")
  [ "$count" = 1 ] || fail "$1"
}

# Fail by the words named second unless the file named third, or the
# line's own, is the line named first and a line end, and no more.
holds() {
  printf '%s\n' "$1" | cmp -s - "${3:-$file}" || fail "$2"
}

# Fail unless what is named first has the mode named second.
of_mode() {
  local mode
  mode=$(stat -c %a "$1")
  [ "$mode" = "$2" ] || fail "$1 has the mode $mode, not $2"
}

# Fail by the words named second unless the folder named first holds as
# many things as named third.
holding() {
  local left
  left=$(find "$1" -mindepth 1 | wc -l)
  [ "$left" = "$3" ] || fail "$2: $left things stand in $1, not $3"
}

# The first run makes the folder and writes one line, the commit and the
# seconds of now, for anyone to read, whatever the run's own mask.
umask 077
before=$(date +%s)
"$since" "$one" "$file"
after=$(date +%s)
[ -f "$file" ] || fail "the first run wrote no file"
one_line "the first run wrote other than one line"
read -r commit seconds < "$file"
[ "$commit" = "$one" ] || fail "the first run wrote the commit as $commit"
[ "$seconds" -ge "$before" ] || fail "the first run wrote $seconds, before $before"
[ "$seconds" -le "$after" ] || fail "the first run wrote $seconds, after $after"
holds "$one $seconds" "the line isn't the commit, one blank, the seconds and a line end"
of_mode "$file" 644
of_mode "$here/state" 755

# A run that finds its own commit's line leaves the file as it is, the
# very file: the moment is the first activation's. A line and a folder
# shut to other accounts are opened again, since the node is one.
printf '%s 1700000000\n' "$one" > "$file"
chmod 600 "$file"
chmod 700 "$here/state"
kept=$(stat -c %i "$file")
"$since" "$one" "$file" 1700000000
holds "$one 1700000000" "a later run of one commit moved its moment"
now=$(stat -c %i "$file")
[ "$now" = "$kept" ] || fail "a later run of one commit wrote the file again"
of_mode "$file" 644
of_mode "$here/state" 755

# Another commit is a new moment, written by a rename: the old file goes
# on holding the old line, whole, for whoever had it open. A file a run
# cut short left beside the line goes with it.
ln "$file" "$here/old"
: > "$here/state/.since.cut"
"$since" "$other" "$file"
read -r commit seconds < "$file"
[ "$commit" = "$other" ] || fail "another commit left the line of $commit"
[ "$seconds" -ge "$after" ] || fail "another commit wrote $seconds, before $after"
holds "$one 1700000000" "the old line was written over in place" "$here/old"
of_mode "$file" 644
holding "$here/state" "a run left more than the line" 1

# A line of this commit that isn't whole is written again: no seconds,
# seconds that aren't digits, more words, none or more than the node
# counts, a moment before the commit was made, no line end, a second
# line.
for torn in "$other" "$other soon" "$other 17 more" "$other 1700000000x" \
  "$other 0" "$other 000" "$other 99999999999999999999999"; do
  printf '%s\n' "$torn" > "$file"
  "$since" "$other" "$file"
  read -r commit seconds rest < "$file"
  [ "$commit $rest" = "$other " ] || fail "the line «$torn» was left as it was"
  [ "$seconds" -ge "$after" ] || fail "the line «$torn» kept its seconds, $seconds"
  [ "$seconds" -le "$((after + 600))" ] || fail "the line «$torn» kept its seconds, $seconds"
done
printf '%s 1600000000\n' "$other" > "$file"
"$since" "$other" "$file" 1700000000
read -r commit seconds < "$file"
[ "$seconds" -ge "$after" ] || fail "a moment before the commit was made was left, $seconds"
printf '%s 1700000000' "$other" > "$file"
"$since" "$other" "$file"
one_line "a line with no end was left as it was"
printf '%s 1700000000\n%s 1\n' "$other" "$other" > "$file"
"$since" "$other" "$file"
one_line "two lines were left as they were"
holding "$here/state" "a run left more than the line" 1

# A clock that reads before the commit was made is wrong, so the run
# fails and writes nothing: the next run tries again.
ahead=$((after + 100000))
if "$since" "$one" "$here/early/since" "$ahead" 2> "$here/said"; then
  fail "a clock before the commit's moment passed"
fi
grep -q "before $ahead" "$here/said" || fail "an early clock wasn't said with its floor"
[ ! -e "$here/early" ] || fail "an early clock made the folder"

# A line kept outlives such a clock, as every later boot of a machine
# with no clock of its own meets one: the run ends well and the line
# and its file stay. Another commit's run fails there and leaves the
# line whole.
printf '%s %s\n' "$one" "$((ahead + 5))" > "$file"
kept=$(stat -c %i "$file")
"$since" "$one" "$file" "$ahead" || fail "a kept line failed a run whose clock reads early"
holds "$one $((ahead + 5))" "an early clock moved a kept line"
now=$(stat -c %i "$file")
[ "$now" = "$kept" ] || fail "an early clock wrote a kept line's file again"
if "$since" "$other" "$file" "$ahead" 2> /dev/null; then
  fail "a clock before another commit's moment passed over a kept line"
fi
holds "$one $((ahead + 5))" "an early clock wrote over another commit's line"

# A moment or a floor of more digits than the node counts is none: the
# line is written again, and the floor is refused.
printf '%s 1000000000000000000\n' "$one" > "$file"
"$since" "$one" "$file"
read -r commit seconds < "$file"
[ "$seconds" -le "$((after + 600))" ] || fail "a moment of nineteen digits was left, $seconds"
status=0
"$since" "$one" "$file" 1000000000000000000 2> /dev/null || status=$?
[ "$status" = 64 ] || fail "a floor of nineteen digits ended $status, not 64"

# The line's folder is its own: one that is a link, another account's
# or one other accounts may write in, under a sticky mark or under
# none, is refused as it stands, its mode and what it holds left alone.
# Each refusal ends on what its asker does: a machine's keeper, who
# names no FILE, mends the folder, and a hand names another.
mend="or name a FILE in a folder this account made for it"
ln -s "$here/state" "$here/linked"
printf '%s 1700000000\n' "$one" > "$file"
if "$since" "$other" "$here/linked/since" 2> "$here/said"; then
  fail "a folder that is a link passed"
fi
grep -q "is a link" "$here/said" || fail "a folder that is a link wasn't said so"
grep -q ": mount what it leads to there in its place, $mend\$" "$here/said" ||
  fail "a folder that is a link didn't end on the mend"
holds "$one 1700000000" "a folder that is a link had its line written"
for mode in 1777 777 775 757 720 730 760 702 703 706; do
  mkdir "$here/shared"
  chmod "$mode" "$here/shared"
  : > "$here/shared/.since.theirs"
  if "$since" "$one" "$here/shared/since" 2> "$here/said"; then
    fail "a folder of the mode $mode, which other accounts write in, passed"
  fi
  grep -q "other accounts may write in" "$here/said" ||
    fail "a folder of the mode $mode wasn't said as one others write in"
  grep -q ": take their leave to write there away, $mend\$" "$here/said" ||
    fail "a folder of the mode $mode didn't end on the mend"
  of_mode "$here/shared" "$mode"
  holding "$here/shared" "a folder of the mode $mode was cleared or written in" 1
  rm -r "$here/shared"
done
if "$since" "$one" /nix/store/since 2> "$here/said"; then
  fail "another account's folder passed"
fi
grep -q "another account's" "$here/said" || fail "another account's folder wasn't said so"
grep -q ": give it to this account, $mend\$" "$here/said" ||
  fail "another account's folder didn't end on the mend"

# A line that is a link is refused as it stands, though what it leads
# to is this commit's line whole: where it leads is another's to move,
# and the mode the line is given would follow it there.
mkdir "$here/led"
printf '%s 1700000000\n' "$one" > "$here/aim"
chmod 600 "$here/aim"
ln -s "$here/aim" "$here/led/since"
if "$since" "$one" "$here/led/since" 1700000000 2> "$here/said"; then
  fail "a line that is a link passed"
fi
grep -q "is a link.*: remove the link\$" "$here/said" ||
  fail "a line that is a link wasn't said so, ending on the mend"
of_mode "$here/aim" 600
[ -L "$here/led/since" ] || fail "a line that is a link was written over"

# A folder standing where the line should fails the run and takes
# nothing in.
mkdir -p "$here/stood/since"
if "$since" "$one" "$here/stood/since" 2> /dev/null; then
  fail "a folder where the line should stand passed"
fi
holding "$here/stood" "a folder where the line should stand took something in" 1

# A folder that can't be made fails the run, so the step that calls it
# can say the line wasn't kept.
: > "$here/taken"
if "$since" "$other" "$here/taken/since" 2> /dev/null; then
  fail "a folder that can't be made passed"
fi

# Asked with fewer words than it takes, or a floor that is no count, it
# ends 64 and writes nothing.
status=0
"$since" "$one" 2> /dev/null || status=$?
[ "$status" = 64 ] || fail "one word ended $status, not 64"
status=0
"$since" "$one" "$here/worded/since" soon 2> /dev/null || status=$?
[ "$status" = 64 ] || fail "a floor that is no count ended $status, not 64"
[ ! -e "$here/worded" ] || fail "a floor that is no count made the folder"

# A first word that is no commit as git writes one, forty of 0-9 and
# a-f, ends 64 and writes nothing: the node takes no other. One in
# capitals is a commit to git and none here.
for word in "${one%?}" "${one}0" "${one%?}G" "${one%?} " "${one^^}" ""; do
  status=0
  "$since" "$word" "$here/worded/since" 2> /dev/null || status=$?
  [ "$status" = 64 ] || fail "the commit «$word» ended $status, not 64"
  [ ! -e "$here/worded" ] || fail "the commit «$word» made the folder"
done

# The step itself, its line's place named where no folder can be made,
# ends well and says the line wasn't kept.
if [ -n "$step" ]; then
  place=/var/lib/mycelium-system/since
  named=$(grep -c " $place " "$step") || true
  [ "$named" = 1 ] || fail "the step names $place on $named lines, not one"
  sed "s| $place | $here/taken/since |" "$step" > "$here/step"
  bash -eu "$here/step" 2> "$here/said" || fail "the step failed where the line can't be kept"
  grep -q "couldn't be kept" "$here/said" || fail "the step didn't say the line wasn't kept"
fi
