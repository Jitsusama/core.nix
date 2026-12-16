# shellcheck shell=bash # Its package runs it with bash.
# Says whether a timed unit that rests off the charger may start, as its
# ExecCondition: rests-on-battery UNIT SECONDS --let-go FILE | --ran FILE,
# then the CHARGE in percent a run needs more than, 0 to 99: half unless
# given, and at 0 none at all, so a battery read as empty lets it go too.
# It ends 0, so the unit starts, on the charger, and off it once FILE is
# SECONDS old or missing while the batteries are over CHARGE between them;
# otherwise 1, which systemd reads as a start skipped, not failed, and
# says why in a line. With --let-go the file is the look's own, touched
# at each start it lets go, so one let go off the charger rests SECONDS
# again; with --ran it is the unit's own mark of work done, never touched
# here, so every start past it goes until the unit writes it, one whose
# work failed among them.
#
# On the charger is as systemd-ac-power says, which is what
# ConditionACPower reads for the units resting with no bound, so both
# kinds agree on where the machine is. A look that can't tell lets the
# start go, since a unit named with a bound is one that must not starve:
# one asked wrongly, one told nothing of the power, one past its bound
# that can read no battery, and one that fails, as where the unit may not
# write the look's own file. Such a unit is never seen to have run, so
# off the charger it starts at every beat on a battery over CHARGE.
#
# The look is the service's own command, so it runs as the unit does, and
# a start it skips still runs the unit's ExecStopPost, where a unit
# resting with no bound runs nothing.
#
# POWER_SUPPLIES names the supplies in place of the kernel's, for the
# script's check. Its help takes the shape every command of ours does
# (docs/commands.md), by hand.
case ${1:-} in
-h | --help)
  cat <<'EOF'
rests-on-battery  say if a resting unit may start

  A timed unit that rests off the charger asks it before
  each start: rests-on-battery UNIT SECONDS, then
  --let-go FILE or --ran FILE, then CHARGE, 0 to 99, if
  not 50. On the charger the unit starts. Off it, the
  unit starts once FILE is SECONDS old, or missing, on
  a battery over CHARGE percent, or any battery at 0.
  --let-go touches FILE at each start let go; --ran
  leaves FILE to the unit, its mark of work done.

EXAMPLES
  rests-on-battery tidy 259200 \
    --let-go ~/.local/state/rests-on-battery/tidy
  rests-on-battery tick 3600 --ran ~/tick.done 0

EXIT
  0   the unit starts, a look that can't tell included
  1   the unit rests, said in a line
EOF
  exit 0
  ;;
*) ;;
esac

unit=${1:-a unit}
set -E
trap 'echo "rests-on-battery: $unit starts, since its look failed at line $LINENO" >&2; exit 0' ERR
# A charge given is one a battery can be over, so none is taken that
# would hold the unit back for good; an empty word is none given rightly.
if (($# != 4 && $# != 5)) || [[ ! $2 =~ ^[0-9]+$ || ! $3 =~ ^--(let-go|ran)$ ]] ||
  [[ ! ${5-50} =~ ^[0-9]{1,2}$ ]]; then
  echo "rests-on-battery: $unit starts, since its look was asked wrongly: $*" >&2
  exit 0
fi

longest=$2
kind=$3
file=$4
over=$((10#${5-50}))
supplies=${POWER_SUPPLIES:-/sys/class/power_supply}

go() {
  if [[ $kind == --let-go ]]; then
    mkdir -p -- "${file%/*}"
    touch -- "$file"
  fi
  exit 0
}

# It says yes or no, and ends 1 for a no as for a read that failed, so
# only the word tells the two apart.
power=$(systemd-ac-power --verbose) || true
case $power in
yes) go ;;
no) ;;
*)
  echo "rests-on-battery: $unit starts, since nothing says where the power comes from" >&2
  go
  ;;
esac

# How long ago the file was written. A unit with none has never been
# seen to run, so it has rested long enough, and a file dated ahead of
# the clock says nothing of when it ran.
bound="$((longest / 3600)) hours at most"
if [[ -e $file ]]; then
  rested=$(($(date +%s) - $(stat -c %Y -- "$file")))
  told="rested $((rested / 3600)) hours of $bound"
  if ((rested < 0)); then
    rested=$longest
    told="its file dated ahead of the clock, of $bound"
  fi
else
  rested=$longest
  told="never seen to run, of $bound"
fi
if ((rested < longest)); then
  echo "rests-on-battery: $unit rests off the charger, $told" >&2
  exit 1
fi

# The mean of the machine's batteries, a device's own, such as a mouse's,
# left out. A machine's battery often says no scope at all.
total=0
count=0
for supply in "$supplies"/*; do
  [[ -r $supply/type && $(<"$supply/type") == Battery ]] || continue
  [[ -r $supply/scope && $(<"$supply/scope") == Device ]] && continue
  [[ -r $supply/capacity ]] || continue
  read -r capacity <"$supply/capacity" || continue
  [[ $capacity =~ ^[0-9]+$ ]] || continue
  total=$((total + 10#$capacity))
  count=$((count + 1))
done
if ((count == 0)); then
  echo "rests-on-battery: $unit starts off the charger, $told, since no battery could be read" >&2
  go
fi
charge=$((total / count))

if ((over > 0 && charge <= over)); then
  echo "rests-on-battery: $unit waits for the charger, $told, since the battery is at $charge%, not over $over%" >&2
  exit 1
fi
echo "rests-on-battery: $unit starts off the charger, $told, the battery at $charge%" >&2
go
