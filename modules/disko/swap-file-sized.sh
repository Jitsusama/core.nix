# shellcheck shell=bash # writeShellApplication gives it bash.
# Makes the swap file the size the machine asks for, as it starts and
# before anything swaps to it: disko makes the file only when it installs,
# so a machine whose swap size changed since kept the old one. It never
# touches one in use or holding a hibernation not yet read back.
#
# A smaller file grows: it's removed and a bigger one made, where the disk
# has room for it, and made again at the size it was when the bigger one
# can't be made.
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
  grows a smaller one where the disk has room and cuts
  a bigger one down. A size under the memory's cuts
  nothing and fails. One in use or holding a hibernation
  stays as it is. SIZE is as disko takes it.

EXAMPLES
  swap-file-sized /swap/swapfile 128G

EXIT
  0   made the size asked, or left as it is
  1   it couldn't be made the size asked
  64  asked wrongly
  78  asked to cut it to less than the memory's size
  else what failed: numfmt, df or stat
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
have=$(stat -c %s "$file" 2>/dev/null || echo 0)
# Room left on the disk beside a bigger file, so the disk guard's line
# still holds once it's made.
spare=$((20 * 1024 * 1024 * 1024))

if [ "$have" -eq "$want" ]; then
  exit 0
fi
if [ "$have" -lt "$want" ]; then
  next="grows to $size"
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
if grep -q "^$file " "$swaps"; then
  echo "$file is in use, so it stays at $have bytes until the next start, when it $next"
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

free=$(df --output=avail -B1 "$(dirname "$file")" | tail -n 1)
if [ $((free + have)) -lt $((want + spare)) ]; then
  echo "the disk has $free bytes free, too few to grow $file to $size, so it stays at $have bytes"
  exit 0
fi

rm -f "$file"
if btrfs filesystem mkswapfile --size "$size" "$file"; then
  echo "$file grew from $have bytes to $size"
  exit 0
fi
# Whatever the failed make left is in the way of making it again.
rm -f "$file"
if [ "$have" -gt 0 ]; then
  if btrfs filesystem mkswapfile --size "$have" "$file"; then
    echo "$file couldn't grow to $size, so it was made again at $have bytes"
  else
    rm -f "$file"
    echo "$file couldn't grow to $size or be made again at $have bytes, so there is none"
  fi
else
  echo "$file couldn't be made at $size, and there was none before"
fi
exit 1
