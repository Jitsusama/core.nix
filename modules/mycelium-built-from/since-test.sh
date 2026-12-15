#!/usr/bin/env bash
# Holds since.sh, built as the command named first, to each case: what
# it writes when it first meets a commit, that it leaves that line alone
# afterwards, that it never leaves less than a whole line, and that a
# clock before the commit's own moment writes nothing. Named a second
# file, the step a machine's activation runs, it holds that step to
# ending well where the line can't be kept.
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
# fails and writes nothing: the next activation tries again.
ahead=$((after + 100000))
if "$since" "$one" "$here/early/since" "$ahead" 2> "$here/said"; then
  fail "a clock before the commit's moment passed"
fi
grep -q "before $ahead" "$here/said" || fail "an early clock wasn't said with its floor"
[ ! -e "$here/early" ] || fail "an early clock made the folder"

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

# The step itself, run where the machine's own folder can't be made,
# ends well and says the line wasn't kept.
if [ -n "$step" ]; then
  bash -eu "$step" 2> "$here/said" || fail "the step failed where the line can't be kept"
  grep -q "couldn't be kept" "$here/said" || fail "the step didn't say the line wasn't kept"
fi
