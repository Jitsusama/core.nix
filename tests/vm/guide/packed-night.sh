# shellcheck shell=bash # writeShellApplication gives it bash.
# Runs the script the machine's nightly unit starts, on the machine,
# as a night that packs metadata chunks, and prints what it said. What
# the device under / was written is read where the unit reads it: the
# kernel's own mount table and its count of the device's sectors, which
# the script's checks hand it stand-ins for. Only btrfs and the clock
# are stand-ins here, put before the machine's own on the script's
# path: a disk with room in no chunk whose metadata chunks hold more
# empty than packing leaves, a step that packs them and writes 128 MiB
# to the disk as it does, and a clock that reads 03:00.
unit=chunks-given-back.service

# Neither place is the unit's to name, or the night would read them
# and not the kernel's.
named=$(systemctl show -P Environment "$unit")
case "$named" in
*CHUNKS_GIVEN_BACK_MOUNTS* | *CHUNKS_GIVEN_BACK_BLOCKS*)
  echo "$unit names where the mount's device or its sectors are read: $named"
  exit 1
  ;;
*) ;;
esac

started=$(systemctl show -P ExecStart "$unit")
script=${started#*path=}
script=${script%% ;*}
if [ ! -x "$script" ]; then
  echo "$unit starts no script that could be found in: $started"
  exit 1
fi

night=$(mktemp -d /run/packed-night.XXXXXX)
trap 'rm -rf "$night" /var/packed-night' EXIT
gib=$((1024 * 1024 * 1024))
clock=$(command -v date)

cat >"$night/btrfs" <<EOF
#!$BASH
set -euo pipefail
case "\$*" in
"filesystem usage -b /")
  held=$((48 * gib))
  if [ -e "$night/packed" ]; then
    held=$((26 * gib))
  fi
  printf 'Overall:\n    Device size:\t\t%s\n    Device unallocated:\t\t%s\n' \
    $((950 * gib)) $((50 * gib))
  printf '\nData,single: Size:1, Used:1 (100.00%%)\n'
  printf '\nMetadata,DUP: Size:%s, Used:%s (50.00%%)\n' "\$held" $((22 * gib))
  ;;
"balance start -musage="*" /")
  dd if=/dev/urandom of=/var/packed-night bs=1M count=128 conv=fsync status=none
  : >"$night/packed"
  echo "Done, had to relocate 1 out of 9 chunks"
  ;;
*)
  echo "the stand-in for btrfs was asked: \$*" >&2
  exit 99
  ;;
esac
EOF

# The hour is 03:00 of the day the machine is in, and every other
# question is the machine's own clock's, 06:00 among them.
cat >"$night/date" <<EOF
#!$BASH
case "\$*" in
"+%H:%M:%S %s") exec "$clock" -d "today 03:00" "\$@" ;;
*) exec "$clock" "\$@" ;;
esac
EOF
chmod +x "$night/btrfs" "$night/date"

# The unit's script puts what it runs before the path it is given, so
# the stand-ins go before those, in a copy that differs by that alone.
sed "s|^export PATH=\"|export PATH=\"$night:|" "$script" >"$night/script"
lines=$(grep -c "^export PATH=\"$night:" "$night/script") || true
if [ "$lines" != 1 ]; then
  echo "$script sets its path in no line, or in more than one, that the stand-ins could go before"
  exit 1
fi

status=0
"$BASH" "$night/script" / 2>&1 || status=$?
echo "the night ended $status"
