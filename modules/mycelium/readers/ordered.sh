# shellcheck shell=bash # The check runs it with bash.
# Whether systemd can start a reader's units at login in the order
# they name: its stand, its rounds and their timer, as a machine's
# account lays them, read by systemd's own verify beside the units an
# account's manager brings. Where they close a cycle, systemd breaks
# it at login by dropping a start, as it drops the timers target's.
# The three are given too with the timer ordered after the stand, which
# must be found in a cycle, so the verify is known to read the order at
# all. A reader whose rounds a folder's moving starts too (rounds.nix's
# `moves`) gives its source and the path unit beside them, which is
# read in the same order and, ordered after the stand, must be found in
# a cycle as the timer is. Such a reader may give, last, the unit that
# moves the nodes' state folder into a subvolume of its own, which is
# ordered before the stand and the rounds (../state-subvolume): it
# is read beside them in the same order, and, ordered before the timer
# or the path unit as well, must be found in a cycle, which is why its
# move is told neither.
#
# Usage: ordered.sh MANAGER STAND ROUNDS TIMER [SOURCE PATH [MOVE]]
set -euo pipefail

fail() {
  printf 'ordered: %s\n' "$*" >&2
  exit 1
}

[[ $# -eq 4 || $# -eq 6 || $# -eq 7 ]] ||
  fail "usage: ordered.sh MANAGER STAND ROUNDS TIMER [SOURCE PATH [MOVE]]"
manager=$1
stand=$2
rounds=$3
timer=$4
moved=${6:-}
move=${7:-}
# The name the move is laid under, which no unit here names.
moves=own-subvolume-state.service
reader=sense-reader-${5:-changes}

work=$(mktemp -d)
mkdir -p "$work"/{units,run,home}
export XDG_RUNTIME_DIR=$work/run HOME=$work/home

# The stand, its rounds and their timer in FOLDER, under the names the
# units give each other.
lay() {
  cp -- "$stand" "$1/$reader-stands.service"
  cp -- "$rounds" "$1/$reader.service"
  cp -- "$timer" "$1/$reader.timer"
  [[ -z $moved ]] || cp -- "$moved" "$1/$reader.path"
  [[ -z $move ]] || cp -- "$move" "$1/$moves"
  chmod u+w "$1"/*
}

# What systemd's verify says of the units in FOLDER. It fails all the
# same for what a build lacks, such as the programs the units run.
order() {
  local units=("$1/$reader.timer" "$1/$reader-stands.service" "$1/$reader.service")
  [[ -z $moved ]] || units+=("$1/$reader.path")
  [[ -z $move ]] || units+=("$1/$moves")
  SYSTEMD_UNIT_PATH=$1:$manager systemd-analyze --user verify --man=no "${units[@]}" 2>&1 || true
}

# The units laid in a folder of their own with UNIT ordered after the
# stand, which systemd must find in a cycle.
cycles() {
  local folder=$work/after-$1
  mkdir -p "$folder"
  lay "$folder"
  sed -i "0,/^\[Unit\]\$/s//[Unit]\nAfter=$reader-stands.service/" "$folder/$reader.$1"
  grep -qx "After=$reader-stands.service" "$folder/$reader.$1" ||
    fail "the $1 unit has no [Unit] section to order after the stand"
  local after
  after=$(order "$folder")
  grep -qF 'Found ordering cycle' <<<"$after" ||
    fail "systemd finds no cycle with the $1 unit ordered after the stand, so it read no order: $after"
}

# The units laid in a folder of their own with the move ordered before
# UNIT as well, which systemd must find in a cycle.
held() {
  local folder=$work/before-$1
  mkdir -p "$folder"
  lay "$folder"
  sed -i "0,/^\[Unit\]\$/s//[Unit]\nBefore=$reader.$1/" "$folder/$moves"
  grep -qx "Before=$reader.$1" "$folder/$moves" ||
    fail "the move has no [Unit] section to order before the $1 unit"
  local before
  before=$(order "$folder")
  grep -qF 'Found ordering cycle' <<<"$before" ||
    fail "systemd finds no cycle with the move ordered before the $1 unit: $before"
}

lay "$work/units"
cycles timer
[[ -z $moved ]] || cycles path
if [[ -n $move ]]; then
  # Each unit it comes before is a line of its own, as an account's units are written.
  comes=$(grep '^Before=' "$move" || true)
  for unit in "$reader.service" "$reader-stands.service"; do
    grep -qx "Before=$unit" <<<"$comes" ||
      fail "the move isn't ordered before $unit: ${comes//$'\n'/ }"
  done
  held timer
  held path
fi

said=$(order "$work/units")
if grep -qF 'ordering cycle' <<<"$said"; then
  fail "systemd finds the reader's units in a cycle at login: $said"
fi
printf 'ordered: the stand, rounds and what starts them start in an order systemd keeps\n'
