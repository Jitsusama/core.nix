# shellcheck shell=bash # The check runs it with bash.
# Holds the drop-ins an account naming three units is given to what
# systemd makes of them (checks.nix says which account): tidy, with no
# bound, fold, bounded at 72 hours by the look's own file with no charge
# named, so on a battery over half, and repack, at one hour by a file of
# its own at any charge. It is told the drop-ins written and those
# wanted, those of an account naming none, whether a laptop's account
# can name any, the three files, and how many times each of five
# namings is refused. No machine's supplies are in a build, which
# systemd takes as on the charger, so the condition succeeds and the
# look lets each start go.
set -euo pipefail

written=$1
wanted=$2
none=$3
on_laptop=$4
tidy=$5
fold=$6
repack=$7
refused=$8

fail() {
  echo "✕ $1" >&2
  exit 1
}

[[ $written == "$wanted" ]] || fail "the drop-ins written are «$written», not «$wanted»"
[[ -z $none ]] || fail "an account naming no unit is given $none"
[[ $on_laptop == 1 ]] || fail "a laptop's account can't name the units that rest"
refusals="a file with no bound, a charge with none, a timer's name and a service's whole name"
[[ $refused == "1 1 1 1 0" ]] ||
  fail "$refusals are each refused once and a template not, and were: $refused"

# Each drop-in beside a service of its name, as an account's units lie.
work=$(mktemp -d)
cd "$work"
mkdir -p units/{tidy,fold,repack}.service.d state/night-shift run home
for unit in tidy fold repack; do
  printf '[Service]\nType=oneshot\nExecStart=true\n' >"units/$unit.service"
done
cp -- "$tidy" units/tidy.service.d/rests-on-battery.conf
cp -- "$fold" units/fold.service.d/rests-on-battery.conf
cp -- "$repack" units/repack.service.d/rests-on-battery.conf
# An account's manager looks its folders up, though it reads no unit there.
export SYSTEMD_UNIT_PATH=$work/units XDG_RUNTIME_DIR=$work/run HOME=$work/home

said=$(systemd-analyze --user condition --unit tidy.service 2>&1) ||
  fail "systemd doesn't take tidy's drop-in: $said"
grep -qxF 'tidy.service: ConditionACPower=true succeeded.' <<<"$said" ||
  fail "systemd reads no ConditionACPower=true on tidy: $said"
for unit in fold repack; do
  said=$(systemd-analyze --user condition --unit "$unit.service" 2>&1) ||
    fail "systemd doesn't take $unit's drop-in: $said"
  if grep -qF ConditionACPower <<<"$said"; then
    fail "$unit has a bound, and is given the condition that has none: $said"
  fi
done

# systemd reads every line of each drop-in where it is: a key in a
# section it isn't read in is one it says it ignores, naming the file.
# Its verify fails all the same, for want of the targets a unit starts
# beside, which a build has none of.
for unit in tidy fold repack; do
  said=$(systemd-analyze --user verify "units/$unit.service" 2>&1) || true
  if grep -qF rests-on-battery.conf <<<"$said"; then
    fail "systemd doesn't read $unit's drop-in whole: $said"
  fi
done

# The look as systemd would run it, %S being the account's state and %N
# the unit's name.
asked() {
  local line
  line=$(grep -m1 '^ExecCondition=' "units/$1.service.d/rests-on-battery.conf") ||
    fail "$1 has a bound, and no look is asked before it starts"
  line=${line#ExecCondition=}
  line=${line//%S/$work/state}
  echo "${line//%N/$1}"
}
# Runs the look, split at its spaces as systemd splits it, keeping how
# it ended and what it said.
run() {
  local -a words
  read -r -a words <<<"$look"
  status=0
  said=$("${words[@]}" 2>&1) || status=$?
}

look=$(asked fold)
[[ $look == *" fold 259200 --let-go $work/state/rests-on-battery/fold" ]] ||
  fail "fold's look is asked «$look»"
run
[[ $status == 0 && -z $said && -e state/rests-on-battery/fold ]] ||
  fail "fold's look ended $status, kept no start let go, or said: $said"

look=$(asked repack)
[[ $look == *" repack 3600 --ran $work/state/night-shift/repack.done 0" ]] ||
  fail "repack's look is asked «$look»"
run
[[ $status == 0 && -z $said && ! -e state/night-shift/repack.done ]] ||
  fail "repack's look ended $status, wrote the unit's own file, or said: $said"
