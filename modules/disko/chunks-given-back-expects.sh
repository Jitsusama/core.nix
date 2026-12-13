# shellcheck shell=bash # The check that reads it runs under bash.
# What a case of chunks-given-back-check.sh,
# chunks-given-back-floor-check.sh,
# chunks-given-back-packing-check.sh or
# chunks-given-back-room-check.sh expects of the run before it,
# read after chunks-given-back-stand-ins.sh, whose folder of files
# ($work) these read: each says what the run did where its case
# expected otherwise, with what the script said, and ends the check.

# The stand-ins' folder of files, which their file sets first.
: "${work:?chunks-given-back-stand-ins.sh is read first, and sets the folder of files}"

expect() {
  local steps status
  steps=$(tr '\n' ' ' <"$work/steps")
  status=$(cat "$work/status")
  if [ "$steps" != "$1" ] || [ "$status" != "$2" ]; then
    echo "$3, but the steps run were '$steps' and it ended $status, not '$1' and $2"
    cat "$work/err"
    exit 1
  fi
}

# A step slow to die was let go by its case, in the case's time.
expect_released() {
  local late
  if [ -e "$work/unreleased" ]; then
    late=$(tr '\n' ' ' <"$work/unreleased")
    echo "$1, but the step was let go late: $late"
    cat "$work/out" "$work/err"
    exit 1
  fi
}

# The word a night that ended short keeps in the folder its unit
# names, or nothing where none is kept, and no other file beside it.
expect_kept() {
  local kept="" beside=""
  if [ -f "$work/state/short" ]; then
    kept=$(cat "$work/state/short")
  fi
  if [ -d "$work/state" ]; then
    beside=$(ls -A "$work/state")
  fi
  if [ "$kept" != "$1" ] || [ "${beside:-short}" != short ]; then
    echo "$2, but the folder held '$beside' and its word was '$kept', not '$1'"
    cat "$work/err"
    exit 1
  fi
}

expect_said() {
  if ! grep -qF "$1" "$work/out" "$work/err"; then
    echo "$2, but it didn't say '$1'"
    cat "$work/out" "$work/err"
    exit 1
  fi
}

# The steps the script's signal ended, and none that ran on past it.
expect_ended() {
  local ended
  ended=$(tr '\n' ' ' <"$work/ended")
  if [ "$ended" != "$1" ] || [ -e "$work/outlived" ]; then
    echo "$2, but the steps ended were '$ended', not '$1', or one ran on unended"
    cat "$work/out" "$work/err"
    exit 1
  fi
}

# The script said WORDS a number of TIMES.
expect_said_times() {
  local times
  times=$(cat "$work/out" "$work/err" | grep -cF "$2" || true)
  if [ "$times" != "$1" ]; then
    echo "$3, but it said '$2' $times times, not $1"
    cat "$work/out" "$work/err"
    exit 1
  fi
}

expect_said_once() {
  expect_said_times 1 "$@"
}

# The chunks each step was let move at the most.
expect_limits() {
  local limits
  limits=$(tr '\n' ' ' <"$work/limits")
  if [ "$limits" != "$1" ]; then
    echo "$2, but the steps' most chunks were '$limits', not '$1'"
    exit 1
  fi
}

# The rests of ten seconds the script took.
expect_rests() {
  local rests
  rests=$(wc -l <"$work/rests")
  if [ "$rests" != "$1" ]; then
    echo "$2, but it rested $rests times, not $1"
    exit 1
  fi
}

expect_deadlines() {
  local deadlines
  deadlines=$(tr '\n' ' ' <"$work/deadlines")
  if [ "$deadlines" != "$1" ]; then
    echo "$2, but the steps' deadlines were '$deadlines', not '$1'"
    exit 1
  fi
}

expect_unsaid() {
  if grep -qF "$1" "$work/out" "$work/err"; then
    echo "$2, but it said '$1'"
    cat "$work/out" "$work/err"
    exit 1
  fi
}
