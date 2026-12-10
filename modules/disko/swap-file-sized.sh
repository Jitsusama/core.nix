# shellcheck shell=bash # writeShellApplication gives it bash.
# Makes the swap file the size the machine asks for, as it starts and
# before anything swaps to it: disko makes the file only when it installs,
# so a machine whose swap size changed since kept the old one. It never
# touches one in use or holding a hibernation not yet read back.
#
# A smaller file grows: a bigger one is made beside it, where the disk
# has room for both, and takes its place whole, so a start cut short
# anywhere leaves the machine the file it had, and one that can't be
# made, or has no room, leaves it too and fails. The room is for both
# files and 20 GiB beside. Too little fails a run that finds the file in
# use as well, since no start grows it then, and what a start cut short
# left beside the file is cleared by the next run, whatever that one is
# asked.
#
# A bigger file is made smaller where it stands, never removed: its header
# is written for the new size first, then its end is cut off, which gives
# that room back to the disk, less the part of an extent the new end lands
# in, 256 MiB at most. A start cut short between the two leaves a
# file that swaps at the new size with its end still there, and the next
# start cuts it. One asked to be smaller than the memory stays as it is
# and the run fails, saying so, since a hibernation needs at least that:
# a size mistyped can't take hibernating away, and a size the machine
# won't make doesn't pass for one it made.
#
# The kernel swaps to what the file's header says, not to its length, and
# a cut stopped between the two, then undone, leaves a file as long as
# asked whose header says less. So one is the size asked only where both
# say so, and a header that says otherwise is written again. A header
# counts whole pages, so the size asked is taken down to a whole number
# of them first. The header is read where the kernel reads it, at the
# end of its first page, by the running kernel's page size: a kernel
# that wrote a hibernation to the file keeps the mark it replaced ten
# bytes before its own, for good, so the first mark in the page isn't it.
#
#   swap-file-sized FILE SIZE   SIZE as disko takes it, such as 128G
#
# SWAPS, EFIVARS and MEMINFO name where the kernel lists what it swaps to,
# where the firmware's variables are and where the kernel says its memory,
# for its check to stand in for. Its help and failures take the shape every
# command of ours does (docs/commands.md), by hand.
set -euo pipefail

case "${1:-}" in
-h | --help)
  cat << 'EOF'
swap-file-sized  make the swap file the size asked

  Run as the machine starts, before anything swaps. It
  grows a smaller one, made beside it where the disk
  has room for both, and cuts a bigger one down. A size
  under the memory's cuts nothing and fails. One in use
  or holding a hibernation stays as it is. SIZE is as
  disko takes it.

EXAMPLES
  swap-file-sized /swap/swapfile 128G

EXIT
  0   made the size asked, or left as it is
  1   it couldn't be made the size asked
  64  asked wrongly
  78  asked to cut it to less than the memory's size
  else what failed: numfmt, getconf, df, stat, dd or od
EOF
  exit 0
  ;;
*) ;;
esac

if [ "$#" -ne 2 ]; then
  printf '%s\n' "swap-file-sized takes the file and its size" \
    "  try  swap-file-sized /swap/swapfile 128G" >&2
  exit 64
fi

swaps=${SWAPS:-/proc/swaps}
efivars=${EFIVARS:-/sys/firmware/efi/efivars}
meminfo=${MEMINFO:-/proc/meminfo}

file=$1
size=$2
page=$(getconf PAGESIZE)
# A header counts whole pages, so a size that ends inside one is the
# pages under it: a file as long as asked would never match its header.
want=$(numfmt --from=iec "$size")
want=$((want / page * page))
folder=$(dirname "$file")
# A link is no swap file of ours: its length is the link's own while its
# header and its cut are the file's it names, and one that names nothing
# would read as no file and be made over.
if [ -L "$file" ]; then
  echo "$file is a link, which is never sized, so it stays as it is"
  exit 1
fi
have=0
if [ -e "$file" ]; then
  have=$(stat -c %s "$file")
fi
# Room left on the disk beside a bigger file, so the disk guard's line
# still holds once it's made.
spare=$((20 * 1024 * 1024 * 1024))

# What a start cut short left of a bigger file made beside this one: it
# was never swapped to, and it's cleared by whatever run comes next, or
# a size since put back would leave it for good. Btrfs gives its room
# back as it next commits, which the room read below must come after.
if [ -e "$file.new" ] || [ -L "$file.new" ]; then
  rm -f -- "$file.new"
  btrfs filesystem sync "$folder" || true
fi

# Says the bytes FILE's header has the kernel swap to, its own page among
# them, 0 where it has none, or -1 where a hibernation's mark stands in
# the header's place. The header's mark is the last ten bytes of its
# first page, and the last page's number follows the header's version,
# 1028 bytes in. A page that can't be read ends the run.
headed() {
  local mark last
  mark=$(dd if="$1" bs=1 skip=$((page - 10)) count=10 status=none | tr -d '\0') || return
  case $mark in
  SWAPSPACE2) ;;
  *SUSPEND | LINHIB0001)
    echo -1
    return 0
    ;;
  *)
    echo 0
    return 0
    ;;
  esac
  last=$(od -An -tu4 -j1028 -N4 "$1") || return
  echo $(((last + 1) * page))
}
swaps_at=0
if [ "$have" -gt 0 ]; then
  swaps_at=$(headed "$file")
fi

if [ "$have" -eq "$want" ] && [ "$swaps_at" -eq "$want" ]; then
  exit 0
fi
if [ "$have" -lt "$want" ]; then
  next="grows to $size"
elif [ "$have" -eq "$want" ]; then
  next="is given a header for $size"
else
  next="is cut down to $size"
  memory=0
  while read -r name kib _; do
    if [ "$name" = MemTotal: ]; then
      memory=$((kib * 1024))
    fi
  done < "$meminfo"
  # Read as none, the memory would let any size through.
  if [ "$memory" -eq 0 ]; then
    echo "$meminfo doesn't say the memory's size, so $file stays at $have bytes"
    exit 1
  fi
  # Said whether or not the file is in use: no start cuts it to this.
  if [ "$want" -lt "$memory" ]; then
    echo "$size is less than the memory's $memory bytes, which a hibernation needs," \
      "so $file stays at $have bytes, whatever swapSize asks for"
    exit 78
  fi
fi
# Said whether or not the file is in use: no start grows it while the
# disk is this full, and a run that found it in use and ended well would
# pass for one that will.
if [ "$have" -lt "$want" ]; then
  free=$(df --output=avail -B1 "$folder" | tail -n 1)
  if [ "$free" -lt $((want + spare)) ]; then
    echo "the disk has $free bytes free, too few to make a $size file beside what's there" \
      "and leave 20 GiB, so $file stays at $have bytes"
    exit 1
  fi
fi
# A list that can't be read doesn't say the file is free to touch.
used=0
grep -q "^$file " "$swaps" || used=$?
if [ "$used" -gt 1 ]; then
  echo "$swaps can't be read for what's swapped to, so $file stays at $have bytes"
  exit 1
fi
if [ "$used" -eq 0 ]; then
  echo "$file is in use, so it stays at $have bytes until the next start, when it $next"
  exit 0
fi
# The kernel marks the header of a file it wrote an image to. A start
# that finds the mark is one whose image wasn't read back, and swapon
# writes the header afresh as it takes the file, so leaving it loses
# nothing a start would keep; a run by hand mustn't be what throws an
# image away.
if [ "$swaps_at" -lt 0 ]; then
  echo "$file may hold a hibernation not yet read back, by its header's mark," \
    "so it stays at $have bytes"
  exit 0
fi
# systemd says where an image it wrote went in this variable, and clears
# it once the image is read back or thrown away. With no file there is
# no image, and a start that left the machine none would pass for done.
if [ "$have" -gt 0 ]; then
  for variable in "$efivars"/HibernateLocation-*; do
    if [ -e "$variable" ]; then
      echo "$file may hold a hibernation not yet read back, so it stays at $have bytes"
      exit 0
    fi
  done
fi

if [ "$have" -eq "$want" ]; then
  if ! mkswap --quiet "$file" $((want / 1024)); then
    echo "$file is $size long but its header says $swaps_at bytes, and couldn't be written again"
    exit 1
  fi
  echo "$file is $size long but its header said $swaps_at bytes, so it was written again for $size"
  exit 0
fi

if [ "$have" -gt "$want" ]; then
  # mkswap counts a size in blocks of 1024 bytes.
  if ! mkswap --quiet "$file" $((want / 1024)); then
    echo "$file couldn't be given a header for $size, so it stays at $have bytes"
    exit 1
  fi
  if ! truncate --size "$want" "$file"; then
    echo "$file swaps at $size, but its end couldn't be cut off, so it still takes $have bytes"
    exit 1
  fi
  echo "$file was cut down from $have bytes to $size"
  exit 0
fi

# Made beside the one there and put in its place whole, so the machine
# is never without the file it had: a start cut short while the bigger
# one is made leaves the old one.
if btrfs filesystem mkswapfile --size "$want" "$file.new" && mv -f -- "$file.new" "$file"; then
  echo "$file grew from $have bytes to $size"
  exit 0
fi
rm -f -- "$file.new"
if [ "$have" -gt 0 ]; then
  echo "$file couldn't grow to $size, so it stays at $have bytes"
else
  echo "$file couldn't be made at $size, and there was none before"
fi
exit 1
