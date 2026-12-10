# shellcheck shell=bash # The check runs it with bash.
# Runs own-subvolumes.sh, the script named first, with --kept on folders in
# a scratch folder, and holds it to what it removes and says: a copy its
# move stamped three days ago or more goes, a younger one and a name no
# move gave stay, a link is passed by, a folder that's gone still has its
# copies removed, one that can't be removed ends the run 1 after the
# rest have gone, and a run removes no more files and folders than it's
# told, oldest copy and deepest first, a later run taking the rest. It
# needs no Btrfs, since removing one needs none; that a
# move keeps a copy under such a name is the VM test's to show
# (tests/vm/disks/subvolumes.nix).
set -euo pipefail

script=$1
# Its real path, as the script names what it removes by.
work=$(mktemp -d)
work=$(realpath -- "$work")
cd "$work"

fail() {
  echo "✕ $1" >&2
  exit 1
}

# A copy's name as a move gives it, stamped so many hours ago.
stamped() {
  local stamp
  stamp=$(date -d "$2 hours ago" +%Y%m%d%H%M%S)
  echo "$1.before-subvolume-$stamp-000000001"
}

# Runs the script, keeping what it said and how it ended. It may remove
# `most` files and folders, more than any case but the paced one holds.
most=1000
kept() {
  status=0
  said=$(bash "$script" --kept "$most" "$@" 2>&1) || status=$?
}

# Three days is the line: an hour past it goes, an hour short of it stays.
mkdir -p moved
past=$(stamped moved 73)
short=$(stamped moved 71)
mkdir -p "$past/deep" "$short" moved.before-subvolume-mine moved.before-subvolume-2026 \
  other.before-subvolume-20200101000000-1
echo kept >"$past/deep/file"
kept "$work/moved"
[ "$status" = 0 ] || fail "a run with nothing in its way ended $status: $said"
[ ! -e "$past" ] || fail "a copy stamped 73 hours ago stands"
[ -d "$short" ] || fail "a copy stamped 71 hours ago went"
[ -d moved.before-subvolume-mine ] || fail "a name no move gave went"
[ -d moved.before-subvolume-2026 ] || fail "a name with part of a stamp went"
[ -d other.before-subvolume-20200101000000-1 ] || fail "another folder's copy went"
[ -d moved ] || fail "the folder itself went"
[[ $said == *"removed $work/$past, kept three days since the move"* ]] ||
  fail "it didn't say what it removed: $said"

# A move takes no link, so nothing beside one, or beside what it points
# at, is this run's to remove.
mkdir -p real
ln -s real linked
aside=$(stamped linked 100)
target=$(stamped real 100)
mkdir "$aside" "$target"
kept "$work/linked"
[ "$status" = 0 ] || fail "a link ended the run $status: $said"
[ -d "$aside" ] || fail "what stood beside a link went"
[ -d "$target" ] || fail "what stood beside a link's folder went"
[[ $said == *"is a link"* ]] || fail "it didn't say the folder is a link: $said"

# A folder removed since its move still has its copy removed, and a name
# with a space is one folder.
gone=$(stamped gone 100)
spaced=$(stamped 'two words' 100)
mkdir "$gone" 'two words' "$spaced"
kept "$work/gone" "$work/two words"
[ "$status" = 0 ] || fail "a folder that's gone ended the run $status: $said"
[ ! -e "$gone" ] || fail "the copy of a folder that's gone stands"
[ ! -e "$spaced" ] || fail "the copy of a folder with a space in its name stands"

# One that can't be removed fails the run, said by name, after the others
# have gone, so the day's unit is red while it stands.
stuck=$(stamped stuck 100)
after=$(stamped zed 100)
mkdir -p stuck zed "$stuck/held" "$after"
touch "$stuck/held/file"
chmod 500 "$stuck/held"
kept "$work/stuck" "$work/zed"
chmod 700 "$stuck/held"
[ "$status" = 1 ] || fail "a copy that couldn't be removed ended the run $status: $said"
[[ $said == *"couldn't remove $work/$stuck"* ]] || fail "it didn't name the copy left: $said"
[ ! -e "$after" ] || fail "the copies after one that couldn't be removed stand"

# A run removes no more than it's told: four of the older copy's six go,
# deepest first, the younger copy waits, and the next run takes the rest
# of the one and all of the other.
older=$(stamped paced 200)
younger=$(stamped paced 100)
mkdir -p paced "$older/a/b" "$younger"
touch "$older/a/b/1" "$older/a/b/2" "$older/a/3" "$younger/4"
most=4
kept "$work/paced"
[ "$status" = 0 ] || fail "a run that removed a part ended $status: $said"
[ -d "$older/a" ] || fail "a run told four removed a fifth of the older copy"
[ ! -e "$older/a/b" ] || fail "a run told four left the deepest folder standing"
[ ! -e "$older/a/3" ] || fail "a run told four left a file it could remove"
[ -e "$younger/4" ] || fail "a run that had removed all it may went on to the next copy"
[[ $said == *"removed a part of $work/$older"* ]] || fail "it didn't say a part went: $said"
[[ $said == *"$work/$younger, kept three days since the move, waits"* ]] ||
  fail "it didn't say the younger copy waits: $said"
kept "$work/paced"
[ "$status" = 0 ] || fail "the run that took the rest ended $status: $said"
[ ! -e "$older" ] || fail "the rest of the older copy stands"
[ ! -e "$younger" ] || fail "the younger copy stands after a run with room for it"
[[ $said == *"removed $work/$older, kept"*"removed $work/$younger, kept"* ]] ||
  fail "it didn't say both went, the older first: $said"
most=1000

# Asked with no folder, or with no most to remove, it removes nothing and
# says how it's asked.
kept
[ "$status" = 64 ] || fail "asked with no folder, it ended $status: $said"
most=0
kept "$work/moved"
[ "$status" = 64 ] || fail "told to remove none, it ended $status: $said"
most=$work/moved
kept "$work/moved"
[ "$status" = 64 ] || fail "asked with a folder where the most goes, it ended $status: $said"
[ -d "$short" ] || fail "a run asked wrongly removed something"
