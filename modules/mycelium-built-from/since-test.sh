#!/usr/bin/env bash
# Holds since.sh, built as the command named first, to each case: what
# it writes when it first meets a commit, that it leaves that line alone
# afterwards, and that it never leaves less than a whole line.
set -euo pipefail
since=$1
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

# The first run makes the folder and writes one line, the commit and the
# seconds of now, for anyone to read.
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
# very file: the moment is the first activation's.
printf '%s 1700000000\n' "$one" > "$file"
kept=$(stat -c %i "$file")
"$since" "$one" "$file"
holds "$one 1700000000" "a later run of one commit moved its moment"
now=$(stat -c %i "$file")
[ "$now" = "$kept" ] || fail "a later run of one commit wrote the file again"

# Another commit is a new moment, written by a rename: the old file goes
# on holding the old line, whole, for whoever had it open.
ln "$file" "$here/old"
"$since" "$other" "$file"
read -r commit seconds < "$file"
[ "$commit" = "$other" ] || fail "another commit left the line of $commit"
[ "$seconds" -ge "$after" ] || fail "another commit wrote $seconds, before $after"
holds "$one 1700000000" "the old line was written over in place" "$here/old"
of_mode "$file" 644

# A line of this commit that isn't whole is written again: no seconds,
# seconds that aren't digits, more words, no line end, a second line.
for torn in "$other" "$other soon" "$other 17 more" "$other 1700000000x"; do
  printf '%s\n' "$torn" > "$file"
  "$since" "$other" "$file"
  read -r commit seconds rest < "$file"
  [ "$commit $rest" = "$other " ] || fail "the line «$torn» was left as it was"
  [ "$seconds" -ge "$after" ] || fail "the line «$torn» kept its seconds, $seconds"
done
printf '%s 1700000000' "$other" > "$file"
"$since" "$other" "$file"
one_line "a line with no end was left as it was"
printf '%s 1700000000\n%s 1\n' "$other" "$other" > "$file"
"$since" "$other" "$file"
one_line "two lines were left as they were"

# No run leaves a file of its own making beside the line.
left=$(find "$here/state" -mindepth 1 | wc -l)
[ "$left" = 1 ] || fail "$left things stand in the folder, where the line alone should"

# A folder that can't be made fails the run, so the step that calls it
# can say the line wasn't kept.
: > "$here/taken"
if "$since" "$other" "$here/taken/since" 2> /dev/null; then
  fail "a folder that can't be made passed"
fi
