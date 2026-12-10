# shellcheck shell=bash # The check runs it with bash.
# Runs swap-file-sized.sh, the script named first, on a swap file in a
# scratch folder, and holds it to what it does and says in each case: it
# grows a smaller file, cuts a bigger one down where it stands and leaves
# every other alone, touching nothing.
#
# btrfs, mkswap and df are stand-ins, each as strict as its own: btrfs
# makes the file at the size it's told and refuses a path that's there, as
# mkswapfile does; mkswap refuses a size past the file's; df says the room
# it's given. Each writes what it was asked to a list, so a case that must
# touch nothing is held to an empty one. Whether a real Btrfs swaps to a
# file cut down this way only a machine shows (tests/vm/disks/swap-file.nix).
set -euo pipefail

sizes=$1
work=$(mktemp -d)
mkdir "$work/bin"
GIB=$((1024 * 1024 * 1024))

# Told to fail, it fails for a size given with a unit, not for one in
# bytes, leaving half a file behind as a make cut short would.
cat >"$work/bin/btrfs" <<EOF
#!$BASH
echo "btrfs \$*" >>"$work/asked"
if [ -e "\$5" ]; then
  echo "btrfs: \$5 is there already" >&2
  exit 1
fi
if [ -e "$work/fails" ] && [[ \$4 == *[A-Za-z] ]]; then
  truncate -s 4096 "\$5"
  exit 1
fi
truncate -s "\$(numfmt --from=iec "\$4")" "\$5"
EOF
# Writes the size its header would carry beside the file.
cat >"$work/bin/mkswap" <<EOF
#!$BASH
echo "mkswap \$*" >>"$work/asked"
if [ -e "$work/fails" ] || [ \$((\$3 * 1024)) -gt "\$(stat -c %s "\$2")" ]; then
  exit 1
fi
echo \$((\$3 * 1024)) >"$work/header"
EOF
cat >"$work/bin/df" <<EOF
#!$BASH
printf 'Avail\n%s\n' "\$FREE"
EOF
chmod +x "$work/bin/btrfs" "$work/bin/mkswap" "$work/bin/df"

# A swap file of 1 GiB on a machine of 512 MiB, not in use, with nothing
# hibernated to it and nothing yet asked of any stand-in.
fresh() {
  rm -rf "$work/fails" "$work/efivars" "$work/asked" "$work/header" "$work/swapfile"
  mkdir "$work/efivars"
  : >"$work/swaps"
  : >"$work/asked"
  echo "MemTotal:         524288 kB" >"$work/meminfo"
  truncate -s 1G "$work/swapfile"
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

# The header was written for these bytes, before the end was cut.
headed() {
  local header want asked
  header=$(cat "$work/header" 2>/dev/null || true)
  want=$(numfmt --from=iec "$2")
  if [ "$header" != "$want" ]; then
    asked=$(cat "$work/asked" 2>/dev/null || true)
    echo "$1, but its header wasn't written for $2: $asked"
    exit 1
  fi
}

fresh
size 2G
expect "a smaller swap file grows" 2G 0 "grew from $GIB bytes to 2G"

fresh
size 1G
expect "one already the size it's asked for stays" 1G 0 ""
untouched "one already the size it's asked for stays"

fresh
size 768M
expect "a bigger swap file is cut down" 768M 0 "was cut down from $GIB bytes to 768M"
headed "a bigger swap file is cut down" 768M
if grep -q '^btrfs' "$work/asked"; then
  echo "a bigger swap file is cut down where it stands, but it was made again"
  exit 1
fi

# Too little room to grow by a byte, which cutting one down doesn't ask for.
fresh
FREE=0 size 768M
expect "a bigger one is cut down however full the disk is" 768M 0 "was cut down"

fresh
size 256M
expect "one asked to be smaller than the memory stays" 1G 0 "less than the memory's 536870912 bytes"
untouched "one asked to be smaller than the memory stays"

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
echo "$work/swapfile file 1048572 0 -2" >"$work/swaps"
size 2G
expect "a smaller one in use stays as it is" 1G 0 "when it grows to 2G"
untouched "a smaller one in use stays as it is"

fresh
touch "$work/efivars/HibernateLocation-8cf3337e-9f1a-4a1b-8c3a-2f9a5d1e8c11"
size 2G
expect "a smaller one that may hold a hibernation stays as it is" 1G 0 "may hold a hibernation"
untouched "a smaller one that may hold a hibernation stays as it is"

fresh
FREE=$((10 * GIB)) size 2G
expect "one the disk hasn't room to grow stays as it is" 1G 0 "too few to grow"
untouched "one the disk hasn't room to grow stays as it is"

fresh
touch "$work/fails"
size 2G
expect "one that couldn't grow is made again at the size it was" 1G 1 "made again at $GIB bytes"

fresh
rm "$work/swapfile"
size 2G
expect "one that isn't there is made" 2G 0 "grew from 0 bytes to 2G"

fresh
rm "$work/swapfile"
touch "$work/fails"
size 2G
expect "one that isn't there and can't be made says so" 0 1 "there was none before"
