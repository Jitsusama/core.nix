# shellcheck shell=bash # writeShellApplication gives it bash.
# Gives Btrfs back room it can put metadata in, and gives the disk back
# the room metadata holds empty. Btrfs hands the disk out in chunks, each
# for data or for metadata, and a data chunk emptied by deletes stays a
# data chunk. Once every byte is in some chunk, metadata can't grow, and
# writes fail as the disk being full with many gigabytes free inside data
# chunks, after stalling as Btrfs hunts for room. So, while less than a
# tenth of the disk (at most 50 GiB) is in no chunk, this balances the
# emptiest data chunks, a step fuller each time, until enough is free or
# the chunks left are half full.
#
# A metadata chunk emptied by deletes stays a metadata chunk too, and the
# room it holds empty is counted as used, by df as by anything that asks
# the disk how full it is: on 9 December a laptop that had held builds of
# millions of files kept 48 GiB of metadata chunks for 21.7 GiB of
# metadata, twice over as Btrfs keeps two copies, so 52 GiB of a 953 GiB
# disk read as used and held nothing. The kernel packs them only once
# under 10 GiB is in no chunk. So, on a night with enough in no chunk,
# while metadata chunks hold empty more than half of what's in them, and
# more than 8 GiB, this balances the emptiest of them, a step fuller each
# time, until a quarter of what's in them, 4 GiB at least, is empty or
# the chunks left are 70% full. Only with enough in no chunk, since the
# packed chunks are written there first, and since metadata packed tight
# grows into that room. A night short of it balances data alone.
#
#   chunks-given-back MOUNT   MOUNT a Btrfs file system's mount point
#
# It balances only from 01:00 to 06:00, since a laptop asleep at night
# fires its timer as it wakes and a switch can fire it at any hour: it
# starts no step outside those hours, and a step still running at 06:00
# is ended: btrfs balance start sets no handler for timeout's signals,
# so they kill it, and the kernel cancels a balance whose process is
# dying. A step that fails, or is killed by something else before 06:00,
# is said and the next is tried, since a fuller step can find room an
# emptier one didn't. A night left short only because the data chunks
# are full, as the half-full step finishing or failing for want of room
# shows, or because 06:00 came, says so and ends well: each is a state
# it was built to meet, which deleting files or the next night answers,
# and failing for it marked the unit failed every such night for nothing
# it could mend. Metadata chunks packed as far as their last step goes
# end well the same way. Its help and failures take the shape every
# command of ours does (docs/commands.md), by hand.
set -euo pipefail

case "${1:-}" in
-h | --help)
  cat << 'EOF'
chunks-given-back  give Btrfs room for its metadata

  Balances the emptiest data chunks until a tenth of
  the disk, at most 50 GiB, is in no chunk, or the
  chunks left are half full. With that much in no
  chunk, packs metadata chunks that hold empty more
  than half of what's in them, and more than 8 GiB,
  until a quarter of it, 4 GiB at least, is empty or
  the chunks left are 70% full. Only from 01:00 to
  06:00.

EXAMPLES
  chunks-given-back /

EXIT
  0   enough room, outside the night's hours, 06:00
      came, short only for full data chunks, or
      metadata packed as far as it goes
  1   no step finished, or the last one was killed
      or failed for anything but room, before 06:00
  65  btrfs's usage couldn't be read
  64  asked wrongly
EOF
  exit 0
  ;;
*) ;;
esac

if [ "$#" -ne 1 ]; then
  printf '%s\n' "chunks-given-back takes the mount point" \
    "  try  chunks-given-back /" >&2
  exit 64
fi

mount=$1

# The bytes Btrfs says of the line named, from its usage in bytes. awk
# reads to the end, so btrfs never writes into a closed pipe.
usage() {
  local bytes
  bytes=$(btrfs filesystem usage -b "$mount" | awk -v line="$1:" '
    { sub(/^[ \t]+/, "") }
    !found && index($0, line) == 1 { sub(line, ""); print $1; found = 1 }
  ')
  if ! [[ $bytes =~ ^[0-9]+$ ]]; then
    echo "btrfs filesystem usage -b $mount gave no $1 in bytes," \
      "so nothing is balanced" >&2
    exit 65
  fi
  echo "$bytes"
}

# Reads into held and filled the bytes the metadata chunks take and the
# bytes of metadata in them, one copy's, from the line of Btrfs's usage
# that opens with their profile, as "Metadata,DUP: Size:1, Used:1 (..)".
read_metadata() {
  local said
  said=$(btrfs filesystem usage -b "$mount" | awk '
    { sub(/^[ \t]+/, "") }
    !found && index($0, "Metadata,") == 1 {
      size = $0; sub(/.*Size:/, "", size); sub(/,.*/, "", size)
      used = $0; sub(/.*Used:/, "", used); sub(/ .*/, "", used)
      print size, used; found = 1
    }
  ')
  read -r held filled <<<"$said" || true
  if ! [[ ${held:-} =~ ^[0-9]+$ && ${filled:-} =~ ^[0-9]+$ ]]; then
    echo "btrfs filesystem usage -b $mount gave no metadata chunks' size and" \
      "use in bytes, so they aren't packed" >&2
    exit 65
  fi
}

# Reads into left the seconds until 06:00, or 0 outside 01:00 to 06:00,
# so the night's hours can be checked without a function in a condition,
# where set -e is off. The seconds are counted to 06:00 by the epoch, so
# a night the clocks go forward still ends its step at 06:00.
read_clock() {
  local now epoch six hours minutes seconds since
  now=$(date '+%H:%M:%S %s')
  read -r now epoch <<<"$now"
  IFS=: read -r hours minutes seconds <<<"$now"
  since=$((10#$hours * 3600 + 10#$minutes * 60 + 10#$seconds))
  left=0
  if [ "$since" -ge 3600 ] && [ "$since" -lt 21600 ]; then
    six=$(date -d 06:00 +%s)
    if [ "$six" -gt "$epoch" ]; then
      left=$((six - epoch))
    fi
  fi
}

# Balances the chunks of KIND, data or metadata, up to FULL% full, for
# the seconds read into left at the longest, and reads into went how it
# went: finished, ended at 06:00, killed by something else, room for a
# failure for want of it, or failed. ONWARD is said after a step that
# didn't finish and that another follows.
balance_step() {
  local kind=$1 full=$2 onward=$3 filter=-dusage said status=0
  if [ "$kind" = metadata ]; then
    filter=-musage
  fi
  # What btrfs says is kept to tell a step that failed for want of room,
  # the one failure that shows the chunks are full, and said after it. In
  # the C locale, so the error reads the same whatever the machine's.
  said=$(LC_ALL=C timeout --kill-after=60 "$left" btrfs balance start "$filter=$full" \
    "$mount" 2>&1) || status=$?
  if [ -n "$said" ]; then
    printf '%s\n' "$said"
  fi
  if [ "$status" -eq 0 ]; then
    went=finished
  elif [ "$status" -eq 124 ]; then
    went=ended
    echo "balancing $kind chunks up to $full% full was ended at 06:00"
  elif [ "$status" -eq 137 ]; then
    # Any SIGKILL gives 137: timeout's a minute after TERM, or the
    # kernel's OOM killer's at any hour, so only the clock says which.
    # A TERM from anything but timeout gives 143, said as a failure.
    read_clock
    if [ "$left" -eq 0 ]; then
      went=ended
      echo "balancing $kind chunks up to $full% full was killed after 06:00"
    else
      went=killed
      echo "balancing $kind chunks up to $full% full was killed$onward"
    fi
  elif [[ $said == *"No space left on device"* ]]; then
    went=room
    echo "balancing $kind chunks up to $full% full failed for want of room$onward"
  else
    went=failed
    echo "balancing $kind chunks up to $full% full failed$onward"
  fi
}

gib=$((1024 * 1024 * 1024))

# Packs the metadata chunks while they hold empty more than half of what's
# in them, and more than 8 GiB, and ends the night: well once a quarter
# of it, 4 GiB at least, is empty, the chunks left are 70% full or 06:00
# came, and failed when no step finished or the last didn't.
pack_metadata() {
  local empty spare keep full onward ran=0 last=finished
  read_metadata
  empty=$((held - filled))
  spare=$((filled / 2))
  if [ "$spare" -lt $((8 * gib)) ]; then
    spare=$((8 * gib))
  fi
  if [ "$empty" -le "$spare" ]; then
    exit 0
  fi
  keep=$((filled / 4))
  if [ "$keep" -lt $((4 * gib)) ]; then
    keep=$((4 * gib))
  fi
  echo "metadata chunks hold $((empty / gib)) GiB empty beside $((filled / gib)) GiB" \
    "of metadata, so they are packed"
  for full in 10 25 40 55 70; do
    read_clock
    if [ "$left" -eq 0 ]; then
      echo "it's past 06:00 with $((empty / gib)) GiB empty in metadata chunks," \
        "so the rest waits for the next night"
      exit 0
    fi
    onward=", so the next step is tried"
    if [ "$full" -eq 70 ]; then
      onward=""
    fi
    balance_step metadata "$full" "$onward"
    last=$went
    if [ "$went" = finished ]; then
      ran=$((ran + 1))
    fi
    read_metadata
    empty=$((held - filled))
    if [ "$empty" -le "$keep" ]; then
      echo "$((empty / gib)) GiB is empty in metadata chunks now, after chunks up to" \
        "$full% full"
      exit 0
    fi
    if [ "$went" = ended ]; then
      echo "it's past 06:00 with $((empty / gib)) GiB empty in metadata chunks," \
        "so the rest waits for the next night"
      exit 0
    fi
  done
  if [ "$ran" -eq 0 ]; then
    echo "no balance step finished, so metadata chunks still hold" \
      "$((empty / gib)) GiB empty" >&2
    exit 1
  elif [ "$last" != finished ]; then
    echo "balancing metadata chunks up to 70% full didn't finish, so they" \
      "still hold $((empty / gib)) GiB empty" >&2
    exit 1
  fi
  # The chunks left are at least 70% full, and packing fuller ones moves
  # most of the metadata to free little.
  echo "$((empty / gib)) GiB is empty in metadata chunks after chunks up to 70% full," \
    "which is as far as they're packed"
  exit 0
}

read_clock
if [ "$left" -eq 0 ]; then
  echo "it's outside 01:00 to 06:00, so nothing is balanced until the night"
  exit 0
fi

size=$(usage "Device size")
cap=$((50 * gib))
want=$((size / 10))
if [ "$want" -gt "$cap" ]; then
  want=$cap
fi

free=$(usage "Device unallocated")
if [ "$free" -ge "$want" ]; then
  pack_metadata
fi
echo "$((free / gib)) GiB of $mount is in no chunk, short of $((want / gib))," \
  "so data chunks are balanced"
ran=0
killed=0
failed=0
for full in 0 5 10 20 30 40 50; do
  read_clock
  if [ "$left" -eq 0 ]; then
    echo "it's past 06:00 with $((free / gib)) GiB in no chunk," \
      "so the rest waits for the next night"
    exit 0
  fi
  killed=0
  failed=0
  onward=", so the next step is tried"
  if [ "$full" -eq 50 ]; then
    onward=""
  fi
  balance_step data "$full" "$onward"
  case "$went" in
  finished) ran=$((ran + 1)) ;;
  killed) killed=1 ;;
  failed) failed=1 ;;
  *) ;;
  esac
  free=$(usage "Device unallocated")
  if [ "$free" -ge "$want" ]; then
    echo "$((free / gib)) GiB is in no chunk now, after chunks up to $full% full"
    exit 0
  fi
  if [ "$went" = ended ]; then
    echo "it's past 06:00 with $((free / gib)) GiB in no chunk," \
      "so the rest waits for the next night"
    exit 0
  fi
done
if [ "$ran" -eq 0 ]; then
  echo "no balance step finished, so $((free / gib)) GiB is still in no chunk" >&2
  exit 1
elif [ "$killed" -eq 1 ]; then
  # Files gone would be guessing: the half-full step that would have
  # said so was killed part way. One that failed, as for want of room,
  # did say so.
  echo "balancing chunks up to half full didn't finish, so $((free / gib)) GiB" \
    "is still in no chunk" >&2
  exit 1
elif [ "$failed" -eq 1 ]; then
  # Only a failure for want of room says the chunks are full; any other
  # leaves it unknown, and may be a fault worth seeing.
  echo "balancing chunks up to half full failed, so $((free / gib)) GiB" \
    "is still in no chunk" >&2
  exit 1
fi
# The chunks left are at least half full, so only deletes free more: the
# disk guard's work, which a failed unit here would only hide behind.
echo "$((free / gib)) GiB is in no chunk after chunks up to half full," \
  "so what's left needs files gone"
exit 0
