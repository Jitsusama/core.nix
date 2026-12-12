# shellcheck shell=bash # writeShellApplication gives it bash.
# Runs the machine's nightly unit, on the machine, as a night that
# packs metadata chunks, and prints what its journal took from it.
# What the device under / was written is read where a night reads it:
# the kernel's own mount table and its count of the device's sectors,
# which the script's checks hand it stand-ins for, by the unit's own
# environment, arguments, account and slice. Only btrfs and the clock
# are stand-ins here, put before the machine's own on the script's
# path: a disk with room in no chunk whose metadata chunks hold more
# empty than packing leaves, a step that packs them and writes 256 MiB
# to the disk as it does, and a clock that reads 03:00. The unit is
# given them by a setting of this run's, under /run, that starts a
# copy of its script in the script's place, and is as it was after.
unit=chunks-given-back.service

started=$(systemctl show -P ExecStart "$unit")
script=${started#*path=}
script=${script%% ;*}
given=${started#*argv\[\]=}
given=${given%% ;*}
if [ ! -x "$script" ] || [ "${given%% *}" != "$script" ]; then
  echo "$unit starts no script that could be found in: $started"
  exit 1
fi
given=${given#"$script"}

night=$(mktemp -d /run/packed-night.XXXXXX)
setting=/run/systemd/system/$unit.d
trap 'systemctl stop "$unit" || true
  rm -rf "$night" /var/packed-night "$setting/packed-night.conf"
  rmdir "$setting" 2>/dev/null || true
  systemctl daemon-reload || true' EXIT
gib=$((1024 * 1024 * 1024))
clock=$(command -v date)
copies=$(command -v dd)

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
  "$copies" if=/dev/urandom of=/var/packed-night bs=1M count=256 conv=fsync status=none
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

# The night is the unit's, begun by hand and given five minutes, since
# a clock held at 03:00 never brings the 06:00 that ends a night that
# waits. It is said to have ended as systemctl says the start did, 124
# where the five minutes ran out, after everything the journal took
# from the unit since.
mkdir -p "$setting"
printf '[Service]\nExecStart=\nExecStart=%s %s%s\n' "$BASH" "$night/script" "$given" \
  >"$setting/packed-night.conf"
systemctl daemon-reload
journalctl --sync
journalctl -n 0 --show-cursor >"$night/cursor"
since=$(sed -n 's/^-- cursor: //p' "$night/cursor")
status=0
timeout 300 systemctl start "$unit" 2>&1 || status=$?
journalctl --sync
journalctl -o cat -u "$unit" --after-cursor="$since"
echo "the night ended $status"
