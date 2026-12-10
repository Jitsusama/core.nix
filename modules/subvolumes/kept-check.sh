# shellcheck shell=bash # The check runs it with bash.
# Runs own-subvolumes.sh, the script named first, with --kept on folders in
# a scratch folder, and holds it to what it removes and says: a copy its
# move stamped three days ago or more goes, a younger one and a name no
# move gave stay, a link is passed by, a folder that's gone still has its
# copies removed, one that can't be removed ends the run 1 after the
# rest have gone, and a run spends the time it's told and no longer over
# every copy of every folder, each with a share and what another leaves
# of its own, a later run taking the rest, oldest first. It runs the
# script with errexit set, as its package does. It needs no Btrfs, since removing one needs none; that a
# move keeps a copy under such a name is the VM test's to show
# (tests/vm/disks/subvolumes.nix).
set -euo pipefail

script=$1
standin=$2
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

# Runs the script, keeping what it said and how it ended. It may spend
# `most` seconds, far longer than any case but the paced one takes, with
# the folder `ahead` names, if any, searched for its programs first.
most=60
ahead=''
kept() {
  status=0
  said=$(PATH="$ahead$PATH" bash -e "$script" --kept "$most" "$@" 2>&1) || status=$?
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
# have gone, so the hour's unit is red while it stands.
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

# A link bearing a copy's name is no folder a move kept: it stays, and
# so does what it points at.
mkdir -p named pointed
touch pointed/file
bearing=$(stamped named 100)
ln -s "$work/pointed" "$bearing"
kept "$work/named"
[ "$status" = 0 ] || fail "a link named as a copy ended the run $status: $said"
[ -L "$bearing" ] || fail "a link named as a copy went"
[ -e pointed/file ] || fail "what a link named as a copy points at went"

# The cases below run a stand-in for rm that never ends, so only the
# run's own bound ends it (never-ending-rm.sh, the script named second,
# which says what it writes and what it does by a copy's name).
mkdir -p slow
printf '%s\n' "#!$BASH" "exec '$BASH' '$standin' \"\$@\"" >slow/rm
chmod +x slow/rm
export KEPT_TURNS=$work/slow/turns KEPT_LINGERS=$work/slow/lingers
echo 0 >slow/lingers
# Runs the script on the folders given with the stand-in for rm, told to
# spend `most` seconds, and reads what the stand-in wrote: `spent`, the
# thousandths of a second from its first turn's start to its last's end.
paced() {
  : >slow/turns
  ahead="$work/slow:"
  kept "$@"
  ahead=''
  local first last
  first=$(awk '$1 == "began" { print $2; exit }' slow/turns)
  last=$(awk '$1 == "ended" { at = $2 } END { print at }' slow/turns)
  spent=$(((${last:-0} - ${first:-0}) / 1000))
}
# How many turns the stand-in began on the copy named.
turns() {
  awk -v copy="$work/$1" '$1 == "began" && $3 == copy { turns++ } END { print turns + 0 }' \
    slow/turns
}

# A run spends the time it's told and no longer, over every copy of
# every folder together, each with a share: four copies in two folders
# share two seconds. A second for each copy, or two for each folder,
# would be four; a tenth of the time would be a fifth of a second; and
# with no shares only the first would have a turn. The last turn may be
# lost to a busy builder, as it's the shortest, so three must be seen.
mkdir -p paced later
younger=$(stamped paced 100)
older=$(stamped paced 200)
first=$(stamped later 100)
last=$(stamped later 200)
mkdir "$younger" "$older" "$first" "$last"
most=2
paced "$work/paced" "$work/later"
[ "$status" = 0 ] || fail "a run that ran out of time ended $status: $said"
[ "$spent" -le 2750 ] || fail "a run told two seconds kept rm at it $spent ms over four copies"
[ "$spent" -ge 1500 ] || fail "a run told two seconds kept rm at it only $spent ms"
seen=0
for copy in "$older" "$younger" "$last" "$first"; do
  [ -d "$copy" ] || fail "$copy went, though its removal never ended"
  held=$(turns "$copy")
  if [ "$held" -gt 0 ]; then
    seen=$((seen + 1))
    [[ $said == *"of $work/$copy, kept three days since the move, this run had time for"* ]] ||
      fail "it didn't say $copy had its share and a later run goes on: $said"
  else
    [[ $said == *"$work/$copy, kept three days since the move, waits for a later run"* ]] ||
      fail "it didn't say $copy waits: $said"
  fi
done
[ "$seen" -ge 3 ] || fail "only $seen of four copies had a turn in a run with time for each"

# A removal that overruns its share leaves the next copy no turn: it's
# said to wait, and no rm is started with no time to run in.
echo 1.5 >slow/lingers
most=1
paced "$work/paced"
echo 0 >slow/lingers
[ "$status" = 0 ] || fail "a run whose first removal overran ended $status: $said"
held=$(turns "$younger")
[ "$held" = 0 ] || fail "a copy had a turn after the run's time was spent"
[[ $said == *"$work/$younger, kept three days since the move, waits for a later run"* ]] ||
  fail "it didn't say the copy left no time waits: $said"

# What one copy leaves of its share goes to the rest: the first has half
# of two seconds, the second fails at once, and the first has a second
# turn with what's left, so one that can't be removed doesn't halve what
# the hour removes of the one before it.
mkdir -p given fails
quick=$(stamped fails 100)
long=$(stamped given 100)
mkdir "$quick" "$long"
most=2
paced "$work/given" "$work/fails"
[ "$status" = 1 ] || fail "a run with a copy rm couldn't remove ended $status: $said"
[[ $said == *"rm: cannot remove '$work/$quick'"*"couldn't remove $work/$quick"* ]] ||
  fail "it didn't say what rm said of the copy left: $said"
held=$(turns "$long")
[ "$held" -ge 2 ] || fail "the time a failed copy left wasn't given to the other"
[ "$spent" -ge 1500 ] || fail "with one copy failed, rm was kept at the other only $spent ms"
[ "$spent" -le 2750 ] || fail "with one copy failed, a run told two seconds took $spent ms"

# A removal ended at its share after rm said it couldn't remove
# something has failed, however much else of the copy went.
mkdir -p partly
part=$(stamped partly 100)
mkdir "$part"
most=1
paced "$work/partly"
[ "$status" = 1 ] || fail "a run ended while rm couldn't remove ended $status: $said"
[[ $said == *"rm: cannot remove '$work/$part/held'"*"couldn't remove $work/$part"* ]] ||
  fail "it didn't say rm couldn't remove a part: $said"

# The next run, with time enough, removes them all, each folder's oldest
# first, though the younger was made first.
most=60
kept "$work/paced" "$work/later"
[ "$status" = 0 ] || fail "the run that took the rest ended $status: $said"
for copy in "$older" "$younger" "$last" "$first"; do
  [ ! -e "$copy" ] || fail "$copy stands after a run with time for it"
done
[[ $said == *"removed $work/$older, kept"*"removed $work/$younger, kept"* ]] ||
  fail "it didn't say both went, the older first: $said"

# Asked with no folder, or with no seconds to spend, it removes nothing
# and says how it's asked.
wrongly=$(stamped moved 100)
mkdir "$wrongly"
kept
[ "$status" = 64 ] || fail "asked with no folder, it ended $status: $said"
most=0
kept "$work/moved"
[ "$status" = 64 ] || fail "told to spend no time, it ended $status: $said"
most=$work/moved
kept "$work/moved"
[ "$status" = 64 ] || fail "asked with a folder where the seconds go, it ended $status: $said"
[ -d "$wrongly" ] || fail "a run asked wrongly removed a copy past its days"
