# shellcheck shell=bash # Its package runs it with bash.
# Says whether a timed unit that rests off the charger may start, as its
# ExecCondition: rests-on-battery UNIT SECONDS --let-go FILE | --ran FILE.
# It ends 0, so the unit starts, on the charger, and off it once FILE is
# SECONDS old or missing while the batteries are over half between them;
# otherwise 1, which systemd reads as a start skipped, not failed, and
# says why in a line. With --let-go the file is the look's own, touched
# at each start it lets go, so one let go off the charger rests SECONDS
# again; with --ran it is the unit's own mark of work done, never touched
# here, so every start past it goes until the unit writes it.
#
# On the charger is as systemd-ac-power says, which is what
# ConditionACPower reads for the units resting with no bound, so both
# kinds agree on where the machine is. A look that can't tell lets the
# start go, since a unit named with a bound is one that must not starve.
#
# POWER_SUPPLIES names the supplies in place of the kernel's, for the
# script's check.
set -E
trap 'echo "rests-on-battery: ${1:-a unit} starts, since its look failed at line $LINENO" >&2; exit 0' ERR
if (($# != 4)) || [[ ! $2 =~ ^[0-9]+$ || ! $3 =~ ^--(let-go|ran)$ ]]; then
  echo "rests-on-battery: ${1:-a unit} starts, since its look was asked wrongly: $*" >&2
  exit 0
fi

unit=$1
longest=$2
kind=$3
file=$4
supplies=${POWER_SUPPLIES:-/sys/class/power_supply}

go() {
  if [[ $kind == --let-go ]]; then
    mkdir -p -- "${file%/*}"
    touch -- "$file"
  fi
  exit 0
}

if systemd-ac-power; then
  go
fi

# How long ago the file was written. A unit with none has never been
# seen to run, so it has rested long enough.
bound="$((longest / 3600)) hours at most"
if [[ -e $file ]]; then
  rested=$(($(date +%s) - $(stat -c %Y -- "$file")))
  told="rested $((rested / 3600)) hours of $bound"
else
  rested=$longest
  told="never seen to run, of $bound"
fi

# The mean of the machine's batteries, a device's own, such as a mouse's,
# left out; none read is no charge at all.
total=0
count=0
for supply in "$supplies"/*; do
  [[ -r $supply/type && $(<"$supply/type") == Battery ]] || continue
  [[ -r $supply/scope && $(<"$supply/scope") == Device ]] && continue
  [[ -r $supply/capacity && $(<"$supply/capacity") =~ ^[0-9]+$ ]] || continue
  total=$((total + $(<"$supply/capacity")))
  count=$((count + 1))
done
charge=0
if ((count > 0)); then
  charge=$((total / count))
fi

if ((rested < longest)); then
  echo "rests-on-battery: $unit rests off the charger, $told" >&2
  exit 1
fi
if ((charge <= 50)); then
  echo "rests-on-battery: $unit waits for the charger, $told, since the battery is at $charge%, not over half" >&2
  exit 1
fi
echo "rests-on-battery: $unit starts off the charger, $told, the battery at $charge%" >&2
go
