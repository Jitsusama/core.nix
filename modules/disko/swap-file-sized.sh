# shellcheck shell=bash # writeShellApplication gives it bash.
# Makes the swap file the size the machine asks for, as it starts and
# before anything swaps to it: disko makes the file only when it installs,
# so a machine whose swap size changed since kept the old one. It never
# touches one in use or holding a hibernation not yet read back.
#
# A smaller file grows: a bigger one is made beside it, where the disk
# has room for both, and takes its place whole, so a start cut short
# anywhere leaves the machine the file it had, and one that can't be
# made, or has no room, leaves it too and fails.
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
# say so, and a header that says otherwise is written again.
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
  else what failed: numfmt, df, stat or od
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
want=$(numfmt --from=iec "$size")
# One that's there and can't be read ends the run: taken as none, it
# would be made again over the one there.
have=0
if [ -e "$file" ]; then
  have=$(stat -c %s "$file")
fi
# Room left on the disk beside a bigger file, so the disk guard's line
# still holds once it's made.
spare=$((20 * 1024 * 1024 * 1024))

# Says the bytes FILE's header has the kernel swap to, its own page among
# them, 0 where it has none, or -1 where the kernel put a hibernation's
# mark in its place. The mark ends the header's first page, which says
# the page's size, and the last page's number follows the header's
# version, 1028 bytes in.
headed() {
  local found mark page last
  found=$(dd if="$1" bs=65536 count=1 2>/dev/null |
    LC_ALL=C grep -aboE 'SWAPSPACE2|S1SUSPEND' || true)
  found=${found%%$'\n'*}
  mark=${found%%:*}
  case $mark in
  4086 | 8182 | 16374 | 65526) ;;
  *)
    echo 0
    return 0
    ;;
  esac
  if [ "${found#*:}" = S1SUSPEND ]; then
    echo -1
    return 0
  fi
  page=$((mark + 10))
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
# A list that can't be read doesn't say the file is free to touch.
listed=0
grep -q "^$file " "$swaps" || listed=$?
if [ "$listed" -gt 1 ]; then
  echo "$swaps can't be read for what's swapped to, so $file stays at $have bytes"
  exit 1
fi
if [ "$listed" -eq 0 ]; then
  echo "$file is in use, so it stays at $have bytes until the next start, when it $next"
  exit 0
fi
# The kernel marks the header of a file it wrote an image to, and swapon
# puts the header back. Written again here, the image would be lost.
if [ "$swaps_at" -lt 0 ]; then
  echo "$file holds a hibernation not yet read back, so it stays at $have bytes"
  exit 0
fi
# systemd says where an image it wrote went in this variable, and clears
# it once the image is read back or thrown away.
for variable in "$efivars"/HibernateLocation-*; do
  if [ -e "$variable" ]; then
    echo "$file may hold a hibernation not yet read back, so it stays at $have bytes"
    exit 0
  fi
done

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
# one is made leaves the old one, and what was left of the new is
# cleared here by the next.
rm -f -- "$file.new"
free=$(df --output=avail -B1 "$(dirname "$file")" | tail -n 1)
if [ "$free" -lt $((want + spare)) ]; then
  echo "the disk has $free bytes free, too few to make $file at $size beside the one there," \
    "so it stays at $have bytes"
  exit 1
fi
if btrfs filesystem mkswapfile --size "$size" "$file.new" && mv -f -- "$file.new" "$file"; then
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
