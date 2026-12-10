# shellcheck shell=bash # The check runs it with bash.
# Runs swap-file-sized.sh, the script named first, on a swap file in a
# scratch folder, and holds it to what it does and says in each case: it
# grows a smaller file by one made beside it, cuts a bigger one down where
# it stands, writes again a header that says another size than the file's
# length, and leaves every other alone, touching nothing.
#
# btrfs, mkswap, truncate and df are stand-ins, each as strict as its own:
# btrfs makes the file at the size it's told and refuses a path that's
# there, as mkswapfile does, and syncs at no cost; mkswap refuses a size
# past the file's and then writes the header its own does, for this
# machine's pages, which the script reads; truncate
# cuts as its own does unless told to fail; df says the room it's given.
# Each writes what it was asked to a list, so a case that must touch
# nothing is held to an empty one. Whether a real Btrfs swaps to a file
# cut down this way only a machine shows (tests/vm/disks/swap-file.nix).
set -euo pipefail

sizes=$1
work=$(mktemp -d)
mkdir "$work/bin"
GIB=$((1024 * 1024 * 1024))
# This machine's page, which the real mkswap writes a header for.
PAGE=$(getconf PAGESIZE)
# The real ones, which the stand-ins for them and for btrfs cut and write
# a header with.
cuts=$(command -v truncate)
heads=$(command -v mkswap)

# Told to fail, it leaves half a file behind, as a make cut short would.
cat >"$work/bin/btrfs" <<EOF
#!$BASH
echo "btrfs \$*" >>"$work/asked"
if [ "\$2" = sync ]; then
  exit 0
fi
if [ -e "\$5" ]; then
  echo "btrfs: \$5 is there already" >&2
  exit 1
fi
if [ -e "$work/fails" ]; then
  "$cuts" -s 4096 "\$5"
  exit 1
fi
"$cuts" -s "\$(numfmt --from=iec "\$4")" "\$5"
"$heads" --quiet "\$5" 2>/dev/null
EOF
# Told the end can't be cut, it leaves the file whole.
cat >"$work/bin/truncate" <<EOF
#!$BASH
echo "truncate \$*" >>"$work/asked"
if [ -e "$work/uncut" ]; then
  exit 1
fi
exec "$cuts" "\$@"
EOF
cat >"$work/bin/mkswap" <<EOF
#!$BASH
echo "mkswap \$*" >>"$work/asked"
if [ -e "$work/fails" ] || [ \$((\$3 * 1024)) -gt "\$(stat -c %s "\$2")" ]; then
  exit 1
fi
exec "$heads" "\$@" 2>/dev/null
EOF
cat >"$work/bin/df" <<EOF
#!$BASH
printf 'Avail\n%s\n' "\$FREE"
EOF
chmod +x "$work/bin/btrfs" "$work/bin/mkswap" "$work/bin/truncate" "$work/bin/df"

# A swap file of 1 GiB, its header saying so, on a machine of 512 MiB, not
# in use, with nothing hibernated to it and nothing yet asked of any
# stand-in.
fresh() {
  rm -rf "$work/fails" "$work/uncut" "$work/efivars" "$work/asked" "$work/swaps" \
    "$work/swapfile" "$work/swapfile.new"
  mkdir "$work/efivars"
  : >"$work/swaps"
  : >"$work/asked"
  echo "MemTotal:         524288 kB" >"$work/meminfo"
  "$cuts" -s 1G "$work/swapfile"
  "$heads" --quiet "$work/swapfile" 2>/dev/null
}

# Runs it for a size, keeping what it said and how it ended.
size() {
  ended=0
  SWAPS=$work/swaps EFIVARS=$work/efivars MEMINFO=$work/meminfo PATH="$work/bin:$PATH" \
    FREE=${FREE:-$((100 * GIB))} bash "$sizes" "$work/swapfile" "$1" >"$work/said" 2>&1 ||
    ended=$?
}

# The case's words, then what must be so: the file's size, how the run
# ended, and a part of what it said, or that it said nothing.
expect() {
  local case=$1 bytes=$2 end=$3 words=$4 size want said
  # One left removed reads as nothing, so the case is said with its words.
  size=$(stat -c %s "$work/swapfile" 2>/dev/null || echo 0)
  want=$(numfmt --from=iec "$bytes")
  said=$(cat "$work/said")
  if [ "$size" != "$want" ]; then
    echo "$case, but the swap file is $size bytes, not $bytes"
    exit 1
  fi
  if [ "$ended" != "$end" ]; then
    echo "$case, but it ended $ended, not $end, saying: $said"
    exit 1
  fi
  if [ -z "$words" ] && [ -s "$work/said" ]; then
    echo "$case, saying nothing, but it said: $said"
    exit 1
  fi
  if [ -n "$words" ] && ! grep -qF -- "$words" "$work/said"; then
    echo "$case, but it said nothing of '$words': $said"
    exit 1
  fi
}

# Nothing was asked of btrfs or mkswap, so the file is the one it was.
untouched() {
  local asked
  if [ -s "$work/asked" ]; then
    asked=$(cat "$work/asked")
    echo "$1, but the file was touched: $asked"
    exit 1
  fi
}

# The file's header says these bytes, read as the kernel reads it: the
# last page's number, 1028 bytes in, in this machine's pages.
headed() {
  local last want asked
  last=$(od -An -tu4 -j1028 -N4 "$work/swapfile")
  want=$(numfmt --from=iec "$2")
  if [ $(((last + 1) * PAGE)) != "$want" ]; then
    asked=$(cat "$work/asked" 2>/dev/null || true)
    echo "$1, but its header says $(((last + 1) * PAGE)) bytes, not $2: $asked"
    exit 1
  fi
}

# Writes a mark's ten bytes, a shorter one ended as the kernel ends it,
# where the header's first page ends, or, told before, where the kernel
# keeps the mark its own replaced.
marked() {
  local at=$((PAGE - 10))
  if [ "${2:-}" = before ]; then
    at=$((PAGE - 20))
  fi
  printf '%s\0' "$1" | head -c 10 | dd of="$work/swapfile" bs=1 seek="$at" conv=notrunc 2>/dev/null
}

# Nothing of a bigger file made beside it is left.
cleared() {
  if [ -e "$work/swapfile.new" ]; then
    echo "$1, but what was made beside it is still there"
    exit 1
  fi
}

fresh
size 2G
expect "a smaller swap file grows" 2G 0 "grew from $GIB bytes to 2G"
headed "a smaller swap file grows" 2G
cleared "a smaller swap file grows"
if ! grep -q "^btrfs filesystem mkswapfile --size 2G $work/swapfile.new\$" "$work/asked"; then
  echo "a smaller swap file grows by one made beside it, but it was made where the old one was"
  exit 1
fi

# What a start cut short while it made the bigger one left is cleared.
fresh
"$cuts" -s 4096 "$work/swapfile.new"
size 2G
expect "a smaller one grows past what a start cut short left" 2G 0 "grew from"
cleared "a smaller one grows past what a start cut short left"
# Btrfs gives the room back as it commits, which the read of it waits on.
if ! grep -q "^btrfs filesystem sync $work\$" "$work/asked"; then
  echo "a smaller one grows past what a start cut short left, but the disk wasn't synced first"
  exit 1
fi

fresh
size 1G
expect "one already the size it's asked for stays" 1G 0 ""
untouched "one already the size it's asked for stays"

# The kernel swaps to what the header says, so a file as long as asked
# whose header says less, as a cut stopped and then undone leaves it, is
# not yet the size asked.
fresh
"$heads" --quiet "$work/swapfile" $((768 * 1024)) 2>/dev/null
size 1G
expect "one as long as asked whose header says less" 1G 0 \
  "its header said $((768 * 1024 * 1024)) bytes, so it was written again for 1G"
headed "one as long as asked whose header says less" 1G

fresh
"$heads" --quiet "$work/swapfile" $((768 * 1024)) 2>/dev/null
echo "$work/swapfile file 786428 0 -2" >"$work/swaps"
size 1G
expect "one in use whose header says less stays" 1G 0 "when it is given a header for 1G"
untouched "one in use whose header says less stays"

fresh
"$cuts" -s 0 "$work/swapfile"
"$cuts" -s 1G "$work/swapfile"
size 1G
expect "one as long as asked with no header" 1G 0 "its header said 0 bytes"
headed "one as long as asked with no header" 1G

fresh
size 768M
expect "a bigger swap file is cut down" 768M 0 "was cut down from $GIB bytes to 768M"
headed "a bigger swap file is cut down" 768M
if grep -q '^btrfs' "$work/asked"; then
  echo "a bigger swap file is cut down where it stands, but it was made again"
  exit 1
fi

# As the kernel writes an image it puts this mark where the header's was
# and keeps the header's own ten bytes before it.
fresh
marked SWAPSPACE2 before
marked S1SUSPEND
size 1G
expect "one the kernel marked as holding a hibernation stays" 1G 0 "holds a hibernation"
untouched "one the kernel marked as holding a hibernation stays"
size 768M
expect "one marked as holding a hibernation isn't cut down" 1G 0 "holds a hibernation"
untouched "one marked as holding a hibernation isn't cut down"

# Reading the image back puts the header's mark where it was and leaves
# the one kept before it, for good: the first mark in the page isn't it.
fresh
marked SWAPSPACE2 before
size 1G
expect "one a hibernation was read back from is the size it was" 1G 0 ""
untouched "one a hibernation was read back from is the size it was"

# A header counts whole pages, so a size short of one is met by the pages
# under it, and a second run finds it done.
fresh
size 1000001K
expect "one cut to a size that ends inside a page" 1000001K 0 "was cut down"
: >"$work/asked"
size 1000001K
expect "one cut to a size that ends inside a page is then done" 1000001K 0 ""
untouched "one cut to a size that ends inside a page is then done"

# What a start cut short left beside it goes whatever the next run is
# asked: the size put back, or a smaller one.
fresh
"$cuts" -s 4096 "$work/swapfile.new"
size 1G
expect "one already its size, with a bigger one's leavings beside it" 1G 0 ""
cleared "one already its size, with a bigger one's leavings beside it"
fresh
"$cuts" -s 4096 "$work/swapfile.new"
size 768M
expect "one cut down, with a bigger one's leavings beside it" 768M 0 "was cut down"
cleared "one cut down, with a bigger one's leavings beside it"

# One its folder lists that can't be read isn't taken for none.
fresh
rm "$work/swapfile"
ln -s "$work/nothing" "$work/swapfile"
size 2G
if [ "$ended" != 1 ] || ! grep -qF "is there and can't be read" "$work/said"; then
  said=$(cat "$work/said")
  echo "a link to nothing where the file goes, but it ended $ended, saying: $said"
  exit 1
fi
untouched "a link to nothing where the file goes"
if [ ! -L "$work/swapfile" ]; then
  echo "a link to nothing where the file goes, but it was made over"
  exit 1
fi

# Too little room to grow by a byte, which cutting one down doesn't ask for.
fresh
FREE=0 size 768M
expect "a bigger one is cut down however full the disk is" 768M 0 "was cut down"

fresh
size 256M
expect "one asked to be smaller than the memory stays" 1G 78 "less than the memory's 536870912 bytes"
untouched "one asked to be smaller than the memory stays"

fresh
size 512M
expect "one asked to be the memory's size is cut down to it" 512M 0 "was cut down"

fresh
echo "MemTotal:        4194304 kB" >"$work/meminfo"
size 2G
expect "a smaller one grows to a size still under the memory" 2G 0 "grew from"

fresh
: >"$work/meminfo"
size 768M
expect "one stays where the memory's size can't be read" 1G 1 "doesn't say the memory's size"
untouched "one stays where the memory's size can't be read"

# No start cuts it to this, so it isn't told that the next one does.
fresh
echo "$work/swapfile file 1048572 0 -2" >"$work/swaps"
size 256M
expect "one in use and asked to be smaller than the memory" 1G 78 "less than the memory's"
untouched "one in use and asked to be smaller than the memory"

fresh
echo "$work/swapfile file 1048572 0 -2" >"$work/swaps"
size 768M
expect "a bigger one in use stays as it is" 1G 0 "when it is cut down to 768M"
untouched "a bigger one in use stays as it is"

fresh
touch "$work/efivars/HibernateLocation-8cf3337e-9f1a-4a1b-8c3a-2f9a5d1e8c11"
size 768M
expect "a bigger one that may hold a hibernation stays as it is" 1G 0 "may hold a hibernation"
untouched "a bigger one that may hold a hibernation stays as it is"

fresh
touch "$work/fails"
size 768M
expect "one whose header can't be written stays whole" 1G 1 "couldn't be given a header"

fresh
touch "$work/uncut"
size 768M
expect "one whose end can't be cut off swaps at the new size" 1G 1 "its end couldn't be cut off"
headed "one whose end can't be cut off swaps at the new size" 768M
# The size put back as it was, the header is too.
rm "$work/uncut"
size 1G
expect "one whose cut is undone swaps at its length again" 1G 0 "so it was written again for 1G"
headed "one whose cut is undone swaps at its length again" 1G

# A list of what's swapped to that can't be read doesn't free the file.
fresh
rm "$work/swaps"
mkdir "$work/swaps"
size 768M
expect "one stays where what's swapped to can't be read" 1G 1 "can't be read"
untouched "one stays where what's swapped to can't be read"

fresh
echo "$work/swapfile file 1048572 0 -2" >"$work/swaps"
size 2G
expect "a smaller one in use stays as it is" 1G 0 "when it grows to 2G"
untouched "a smaller one in use stays as it is"

fresh
touch "$work/efivars/HibernateLocation-8cf3337e-9f1a-4a1b-8c3a-2f9a5d1e8c11"
size 2G
expect "a smaller one that may hold a hibernation stays as it is" 1G 0 "may hold a hibernation"
untouched "a smaller one that may hold a hibernation stays as it is"

# The bigger one is made beside the one there, so the disk must hold
# both: room for the new one less the old one's isn't enough.
fresh
FREE=$((21 * GIB)) size 2G
expect "one the disk hasn't room to grow beside stays, failing" 1G 1 "too few to make"
untouched "one the disk hasn't room to grow beside stays, failing"

# No start grows it while the disk is this full, so a run that finds it
# in use doesn't say the next one will.
fresh
echo "$work/swapfile file 1048572 0 -2" >"$work/swaps"
FREE=$((21 * GIB)) size 2G
expect "one in use the disk hasn't room to grow beside fails" 1G 1 "too few to make"
untouched "one in use the disk hasn't room to grow beside fails"

fresh
before=$(stat -c %i "$work/swapfile")
touch "$work/fails"
size 2G
expect "one that couldn't grow stays the file it was" 1G 1 "so it stays at $GIB bytes"
headed "one that couldn't grow stays the file it was" 1G
cleared "one that couldn't grow stays the file it was"
after=$(stat -c %i "$work/swapfile")
if [ "$before" != "$after" ]; then
  echo "one that couldn't grow stays the file it was, but it was made again"
  exit 1
fi

fresh
rm "$work/swapfile"
size 2G
expect "one that isn't there is made" 2G 0 "grew from 0 bytes to 2G"

fresh
rm "$work/swapfile"
touch "$work/fails"
size 2G
expect "one that isn't there and can't be made says so" 0 1 "there was none before"
cleared "one that isn't there and can't be made says so"

# With no file, too little room is a failure too: the machine has no swap.
fresh
rm "$work/swapfile"
FREE=$((10 * GIB)) size 2G
expect "one that isn't there and has no room fails" 0 1 "too few to make"
