# shellcheck shell=bash # The check runs it with bash.
# Whether systemd can start a reader's units at login in the order
# they name: its stand, its rounds and their timer, as a machine's
# account lays them, read by systemd's own verify beside the units an
# account's manager brings. Where they close a cycle, systemd breaks
# it at login by dropping a start, as it drops the timers target's.
# The stand is given too as it would be with systemd's default
# dependencies, the timer still ordered after it, and must be found in
# a cycle, so the verify is known to read the order at all.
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
mkdir -p "$work"/{units,defaulted,run,home}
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
lay "$work/defaulted"
sed -i '/^DefaultDependencies=/d' "$work/defaulted/sense-reader-changes-stands.service"
grep -qx 'After=sense-reader-changes-stands.service' "$work/defaulted/sense-reader-changes.timer" ||
  fail "the timer isn't ordered after the stand, which is what the cycle needs"

defaulted=$(order "$work/defaulted")
grep -qF 'Found ordering cycle' <<<"$defaulted" ||
  fail "systemd finds no cycle in a stand with its default dependencies, so it read no order: $defaulted"

said=$(order "$work/units")
if grep -qF 'ordering cycle' <<<"$said"; then
  fail "systemd finds the reader's units in a cycle at login: $said"
fi
printf 'ordered: the stand, rounds and timer start in an order systemd keeps\n'
