# shellcheck shell=bash # The check runs it with bash.
# Runs own-subvolumes.sh, the script named first, as a folder's waiter,
# which needs no Btrfs, with the stand-in named second for systemctl,
# and holds it to which writers named it counts as running and what it
# counts under: every writer that goes on running is said in one line,
# for whoever stops them to read; one only starting, stopping or mid-run
# is said when none goes on; one standing with no process isn't running;
# and what a move counted under other writers than it's told now, or
# under none as it once counted, is forgotten, so it tries again. It
# runs the script with errexit set, as its package does. That a move
# waits out a writer mid-run, holds one a timer fires and goes through,
# and takes a process left in a standing unit's group as running, is the
# VM test's to show (tests/vm/disks/subvolumes.nix).
set -euo pipefail

script=$1
standin=$2
work=$(mktemp -d)
work=$(realpath -- "$work")
cd "$work"

fail() {
  echo "✕ $1" >&2
  exit 1
}

# The stand-in is systemctl, and a sleep is the moment the writers stop:
# the waiter looks, sleeps and looks again, so what stands after its
# first sleep is what the file `after` holds.
mkdir -p bin run folder
printf '%s\n' "#!$BASH" "exec '$BASH' '$standin' \"\$@\"" >bin/systemctl
printf '%s\n' "#!$BASH" "cp -- '$work/after' '$work/stand'" >bin/sleep
chmod +x bin/systemctl bin/sleep
: >after

# Runs the folder's waiter with the writers given, each a unit, keeping
# what it said, how it ended and which units it asked to start again.
# What earlier runs counted is cleared first, unless `counting` is set.
counts="$work/run/own-subvolumes"
counting=''
waits() {
  local -a named=()
  local unit
  for unit in "$@"; do
    named+=(--writer "$unit")
  done
  [ -n "$counting" ] || rm -rf -- "$counts"
  status=0
  : >asked
  said=$(PATH="$work/bin:$PATH" XDG_RUNTIME_DIR="$work/run" WRITERS_STAND="$work/stand" \
    WRITERS_ASKED="$work/asked" bash -e "$script" "${named[@]}" --waiter waits.service \
    --after-quit move.service "$work/folder" 2>&1) || status=$?
}

# Two daemons go on running beside a round mid-run and a unit standing
# with no process: both daemons are said, in one line, and nothing else.
all=(node.service daemon.service round.service stands.service idle.service)
printf '%s\n' 'node.service active running' 'daemon.service active running' \
  'round.service activating start' 'stands.service active exited' >stand
waits "${all[@]}"
[ "$status" = 0 ] || fail "a waiter whose writers stopped ended $status: $said"
[[ $said == *"node.service and daemon.service are running, so this waits"* ]] ||
  fail "it didn't say both writers that go on running, in one line: $said"
[[ $said != *round.service* && $said != *stands.service* && $said != *idle.service* ]] ||
  fail "it said a writer that doesn't go on running beside those that do: $said"
[ "$(cat asked)" = move.service ] || fail "it didn't start the move once they stopped: $said"

# Three are said as a list.
printf '%s\n' 'node.service active running' 'daemon.service active running' \
  'idle.service active running' >stand
waits "${all[@]}"
[[ $said == *"node.service, daemon.service and idle.service are running, so"* ]] ||
  fail "it didn't say three writers running as a list: $said"

# A round mid-run alone is waited for, as is a unit stopping.
for passing in 'activating start' 'deactivating stop' 'reloading reload'; do
  echo "round.service $passing" >stand
  waits "${all[@]}"
  [[ $said == *"round.service is running, so this waits"* ]] ||
    fail "it didn't wait for a writer $passing: $said"
  [ "$(cat asked)" = move.service ] || fail "it didn't start the move once that ended: $said"
done

# A unit standing with no process can't write, so nothing waits for it.
echo 'stands.service active exited' >stand
cp stand after
waits "${all[@]}"
[[ $said != *"is running"* ]] || fail "it waited for a unit standing with no process: $said"
[ "$(cat asked)" = move.service ] || fail "it didn't start the move past such a unit: $said"
: >after

# What was counted before the writers were kept apart, three starts of
# the move with nothing held, and three copies, would have this one
# start no move. It is forgotten, with what was counted under other
# writers, and the count begins at one under the writers told now.
: >stand
counting=yes
rm -rf -- "$counts"
mkdir -p "$counts"
echo 3 >"$counts/waits.service.idle"
echo 3 >"$counts/waits.service.copies"
: >"$counts/waits.service.waits"
echo 3 >"$counts/other.service.idle"
waits node.service
[ "$(cat asked)" = move.service ] ||
  fail "a count kept before its writers were told held this move back: $said"
[ ! -e "$counts/waits.service.idle" ] && [ ! -e "$counts/waits.service.copies" ] &&
  [ ! -e "$counts/waits.service.waits" ] || fail "what was counted under no writers stands"
[ "$(cat "$counts/other.service.idle")" = 3 ] || fail "another folder's count went"
mapfile -t kept < <(find "$counts" -name 'waits.service.*')
[ "${#kept[@]}" = 1 ] && [ "$(cat "${kept[0]}")" = 1 ] ||
  fail "the count didn't begin at one under the writers told: ${kept[*]}"
one=${kept[0]}

# The same writers count on, and after three such starts the move waits.
waits node.service
waits node.service
[ "$(cat "$one")" = 3 ] || fail "the same writers didn't count on: $(cat "$one")"
waits node.service
[ ! -s asked ] || fail "a fourth start with nothing held started the move: $said"
[[ $said == *"3 times in a row with nothing held a minute"* ]] ||
  fail "it didn't say why it starts the move no more: $said"

# Told one writer more, it counts anew, and the old count is gone.
waits node.service daemon.service
[ "$(cat asked)" = move.service ] ||
  fail "a move told another writer was held by the count of the old ones: $said"
[ ! -e "$one" ] || fail "the count under the old writers stands"
mapfile -t kept < <(find "$counts" -name 'waits.service.*')
[ "${#kept[@]}" = 1 ] && [ "$(cat "${kept[0]}")" = 1 ] ||
  fail "the count didn't begin at one under the new writers: ${kept[*]}"

echo "the writers named are counted as they stand, and a count begins anew with them"
