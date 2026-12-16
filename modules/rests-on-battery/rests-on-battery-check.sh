# shellcheck shell=bash # The check runs it with bash.
# Runs rests-on-battery.sh, the script named first, in a scratch folder
# with a stand-in for systemd-ac-power and supplies of its own, and holds
# it to when it lets a unit start and what it says: always on the
# charger; off it only once the file is as old as the bound or missing,
# on batteries over half between them, a device's own left out; a start
# let go rests the bound again where the file is the look's, and every
# start goes until the unit writes its own; a look asked wrongly lets the
# start go. It runs the script with errexit, nounset and pipefail set, as
# its package does.
set -euo pipefail

script=$1
work=$(mktemp -d)
cd "$work"
mkdir bin supplies
export POWER_SUPPLIES=$work/supplies
# Three hours, the bound every case is asked with.
bound=10800

fail() {
  echo "✕ $1" >&2
  exit 1
}

# systemd-ac-power, ending as the file `charger` says: 0 on the charger.
# It is run by the bash running this, since a build has no /usr/bin/env.
# shellcheck disable=SC2016 # The stand-in expands its own name as it runs.
printf '#!%s\nexit "$(<"${0%%/*}/../charger")"\n' "$BASH" >bin/systemd-ac-power
chmod +x bin/systemd-ac-power
PATH=$work/bin:$PATH

on_charger() { echo 0 >charger; }
on_battery() { echo 1 >charger; }

# A supply of the machine's by name, a battery at the charge given, or
# with a third word a device's own.
battery() {
  mkdir -p "supplies/$1"
  echo Battery >"supplies/$1/type"
  echo "$2" >"supplies/$1/capacity"
  echo "${3:-System}" >"supplies/$1/scope"
}
no_batteries() { rm -rf supplies/*; }

# Makes the file as old as the hours given.
aged() { touch -d "$2 hours ago" "$1"; }
# Fails, saying the words given last, unless the file was written at
# least, or under, so many seconds ago.
written() {
  local now at
  now=$(date +%s)
  at=$(stat -c %Y "$1")
  case $2 in
  at-least) ((now - at >= $3)) || fail "$4" ;;
  under) ((now - at < $3)) || fail "$4" ;;
  *) fail "written takes at-least or under, not $2" ;;
  esac
}

# Asks the look of a unit, keeping how it ended and what it said.
look() {
  status=0
  said=$(bash -euo pipefail "$script" "$@" 2>&1) || status=$?
}
ends() {
  ((status == $1)) || fail "$2: ended $status, not $1, saying: $said"
}
says() {
  [[ $said == *"$1"* ]] || fail "$2: said «$said», not «$1»"
}

# On the charger every start goes, and the look's own file is touched,
# the unit's own never.
on_charger
battery BAT0 20
look tidy "$bound" --let-go state/tidy
ends 0 "on the charger"
[[ -e state/tidy ]] || fail "on the charger: the start let go wasn't kept"
look repack "$bound" --ran repack.done
ends 0 "on the charger, by the unit's own file"
[[ ! -e repack.done ]] || fail "on the charger: the unit's own file was written"

# Off the charger a unit that ran an hour ago rests, whatever the charge,
# and its file is left as it was.
on_battery
battery BAT0 80
aged state/tidy 1
look tidy "$bound" --let-go state/tidy
ends 1 "an hour off the charger"
says "tidy rests off the charger, rested 1 hours of 3 hours at most" "an hour off the charger"
written state/tidy at-least 3600 "an hour off the charger: the rest was started over"

# Past its bound on a battery over half it starts, and rests again.
aged state/tidy 4
look tidy "$bound" --let-go state/tidy
ends 0 "past its bound"
says "tidy starts off the charger, rested 4 hours of 3 hours at most, the battery at 80%" "past its bound"
written state/tidy under 60 "past its bound: the start let go wasn't kept"
look tidy "$bound" --let-go state/tidy
ends 1 "just let go"

# At half it waits for the charger, and at one over it starts.
aged state/tidy 4
battery BAT0 50
look tidy "$bound" --let-go state/tidy
ends 1 "at half"
says "tidy waits for the charger, rested 4 hours of 3 hours at most, since the battery is at 50%" "at half"
written state/tidy at-least 14400 "at half: the rest was started over"
battery BAT0 51
look tidy "$bound" --let-go state/tidy
ends 0 "one over half"

# A unit never seen to run has rested long enough.
look fresh "$bound" --let-go state/fresh
ends 0 "never seen to run"
says "never seen to run" "never seen to run"
[[ -e state/fresh ]] || fail "never seen to run: the start let go wasn't kept"

# By the unit's own file every start goes until the unit writes it.
aged repack.done 4
look repack "$bound" --ran repack.done
ends 0 "past the unit's own file"
look repack "$bound" --ran repack.done
ends 0 "past the unit's own file, again"
written repack.done at-least 14400 "the unit's own file was touched"
touch repack.done
look repack "$bound" --ran repack.done
ends 1 "the unit's own file written"

# A device's battery says nothing of the machine's, and two of the
# machine's are read as their mean.
aged state/tidy 4
battery BAT0 20
battery mouse 100 Device
look tidy "$bound" --let-go state/tidy
ends 1 "a full mouse beside a low battery"
battery BAT1 70
look tidy "$bound" --let-go state/tidy
ends 1 "two batteries at 45% between them"
says "the battery is at 45%" "two batteries at 45% between them"
battery BAT1 90
look tidy "$bound" --let-go state/tidy
ends 0 "two batteries at 55% between them"

# No battery read is no charge, so the unit waits.
aged state/tidy 4
no_batteries
look tidy "$bound" --let-go state/tidy
ends 1 "no battery read"

# A look asked wrongly lets the start go and says so.
look tidy "$bound" state/tidy
ends 0 "asked wrongly"
says "its look was asked wrongly" "asked wrongly"
look tidy soon --let-go state/tidy
ends 0 "asked a bound that is no number"
