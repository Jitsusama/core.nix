# shellcheck shell=bash # The check runs it with bash.
# Whether systemd can start a reader's units at login in the order
# they name: its stand, its rounds and their timer, as a machine's
# account lays them, read by systemd's own verify beside the units an
# account's manager brings. Where they close a cycle, systemd breaks
# it at login by dropping a start, as it drops the timers target's.
# The three are given too with the timer ordered after the stand, which
# must be found in a cycle, so the verify is known to read the order at
# all.
#
# Usage: ordered.sh MANAGER STAND ROUNDS TIMER
set -euo pipefail

fail() {
  printf 'ordered: %s\n' "$*" >&2
  exit 1
}

[[ $# -eq 4 ]] || fail "usage: ordered.sh MANAGER STAND ROUNDS TIMER"
manager=$1
stand=$2
rounds=$3
timer=$4

work=$(mktemp -d)
mkdir -p "$work"/{units,after,run,home}
export XDG_RUNTIME_DIR=$work/run HOME=$work/home

# The stand, its rounds and their timer in FOLDER, under the names the
# units give each other.
lay() {
  cp -- "$stand" "$1/sense-reader-changes-stands.service"
  cp -- "$rounds" "$1/sense-reader-changes.service"
  cp -- "$timer" "$1/sense-reader-changes.timer"
  chmod u+w "$1"/*
}

# What systemd's verify says of the three in FOLDER. It fails all the
# same for what a build lacks, such as the programs the units run.
order() {
  SYSTEMD_UNIT_PATH=$1:$manager systemd-analyze --user verify --man=no \
    "$1/sense-reader-changes.timer" \
    "$1/sense-reader-changes-stands.service" \
    "$1/sense-reader-changes.service" 2>&1 || true
}

lay "$work/units"
lay "$work/after"
sed -i '0,/^\[Unit\]$/s//[Unit]\nAfter=sense-reader-changes-stands.service/' \
  "$work/after/sense-reader-changes.timer"
grep -qx 'After=sense-reader-changes-stands.service' "$work/after/sense-reader-changes.timer" ||
  fail "the timer has no [Unit] section to order after the stand"

after=$(order "$work/after")
grep -qF 'Found ordering cycle' <<<"$after" ||
  fail "systemd finds no cycle with the timer ordered after the stand, so it read no order: $after"

said=$(order "$work/units")
if grep -qF 'ordering cycle' <<<"$said"; then
  fail "systemd finds the reader's units in a cycle at login: $said"
fi
printf 'ordered: the stand, rounds and timer start in an order systemd keeps\n'
