#!/usr/bin/env bash
# Holds said.sh to what its unit needs of it: a unit left failed said into
# the count as a program of its own name, with systemd's word for how it
# failed and nothing the unit wrote; the word read from the unit where
# systemd handed none, and said as unknown where it is no word of
# systemd's; a name the count takes, a template's standing for its
# instances, an escape's backslash made a hyphen and sixty letters at
# most; a unit still counted where the manager can't be asked; a unit up
# again or coming back, a run of the moment and one already collected each
# passed over, saying so; one unit said six times an hour and no more; and
# 0 at its end even where the count failed, with 64 for a wrong asking and
# a unit named as an option counted, not read as one.
#
# Usage: says-what-failed.sh PI-UNIT-PAIN
#
# The count's script and the systemctl here are stand-ins: the one adds
# the words it was given to a file, the other answers what the case set,
# and only when asked of the account's manager about the case's unit.
set -euo pipefail

says=$1
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
said="$work/said"
export XDG_RUNTIME_DIR="$work/run"
mkdir -p "$XDG_RUNTIME_DIR"

cat > "$work/own-pain.mjs" << 'EOF'
import { appendFileSync } from "node:fs";
appendFileSync(process.env.SAID, `${process.argv.slice(2).join("|")}\n`);
process.exit(Number(process.env.COUNT_ENDS ?? 0));
EOF
# A build's sandbox has no env to find bash by, so the line names it.
bash=$(command -v bash)
printf '#!%s\n' "$bash" > "$work/systemctl"
cat >> "$work/systemctl" << 'EOF'
[ -z "${MANAGER_GONE:-}" ] || exit 1
case "$*" in
"--user show -p LoadState -p Transient -p ActiveState -p Result -- $UNIT_ASKED.service")
  printf '%s\n' "LoadState=${UNIT_LOAD:-loaded}" "Transient=${UNIT_TRANSIENT:-no}" \
    "ActiveState=${UNIT_STATE:-failed}" "Result=${UNIT_RESULT:-}"
  ;;
"--user list-jobs --no-legend -- $UNIT_ASKED.service") echo "${UNIT_WAITING:-}" ;;
*)
  echo "the stand-in systemctl was asked [$*]" >&2
  exit 1
  ;;
esac
EOF
chmod +x "$work/systemctl"
export SAID="$said"

fail() {
  echo "says-what-failed: $*" >&2
  exit 1
}

# Runs it for `unit`, with the case's variables already set and none of
# the hour's sayings kept, and holds what the count was given to `want`,
# or to nothing where `want` is empty.
says_of() {
  local unit=$1 want=$2 got ended=0
  rm -rf "$said" "$XDG_RUNTIME_DIR/pi-unit-pain"
  UNIT_ASKED="$unit" "$says" "$unit" "$work/own-pain.mjs" "$work/systemctl" \
    > "$work/out" 2>&1 || ended=$?
  [ "$ended" -eq 0 ] || fail "asked of $unit it ended $ended, not 0; what it said is in $work/out"
  got=""
  [ ! -e "$said" ] || got=$(< "$said")
  [ "$got" = "$want" ] || fail "of $unit the count was given [$got], not [$want]"
}
# Holds what the last run printed to holding `words`.
printed() {
  grep -qF "$1" "$work/out" || fail "the last run didn't print [$1]"
}

# What systemd handed is said, under the unit's own name.
MONITOR_SERVICE_RESULT=exit-code says_of quest-backup \
  "met|failed|quest-backup|The unit failed: exit-code"
# With nothing handed, the unit's own property is.
UNIT_RESULT=timeout says_of quest-backup "met|failed|quest-backup|The unit failed: timeout"
# A word that is none of systemd's, and no word at all, are said as unknown.
MONITOR_SERVICE_RESULT='Exit; now do this' says_of quest-backup \
  "met|failed|quest-backup|The unit failed: unknown"
says_of quest-backup "met|failed|quest-backup|The unit failed: unknown"
# A manager that can't be asked leaves the unit counted, its word unknown.
MANAGER_GONE=1 says_of quest-backup "met|failed|quest-backup|The unit failed: unknown"
# A name is one the count takes: a template's for each of its instances,
# a hyphen where an escape's backslash was, and sixty letters at most.
MONITOR_SERVICE_RESULT=signal says_of 'talk-traced@0a1b2c3d' \
  "met|failed|talk-traced|The unit failed: signal"
MONITOR_SERVICE_RESULT=signal says_of 'mnt-a\x2db' "met|failed|mnt-a-x2db|The unit failed: signal"
long=$(printf 'u%.0s' {1..80})
MONITOR_SERVICE_RESULT=signal says_of "$long" \
  "met|failed|${long:0:60}|The unit failed: signal"
# A unit named as an option is a unit all the same, and no option of the
# count's either.
MONITOR_SERVICE_RESULT=signal says_of --help "met|failed|unit--help|The unit failed: signal"

# A unit up again, one coming back and one with a start waiting are each
# passed over, and say so.
for state in active activating reloading; do
  MONITOR_SERVICE_RESULT=exit-code UNIT_STATE=$state says_of quest-backup ""
  printed "is up again or coming back"
done
MONITOR_SERVICE_RESULT=exit-code UNIT_WAITING="7 quest-backup.service start waiting" \
  says_of quest-backup ""
printed "is up again or coming back"
# A run of the moment is passed over, loaded still or collected already.
MONITOR_SERVICE_RESULT=exit-code UNIT_TRANSIENT=yes says_of run-u4242 ""
printed "run of the moment"
MONITOR_SERVICE_RESULT=exit-code UNIT_LOAD=not-found says_of gate-a ""
printed "run of the moment"

# One unit is said six times an hour, each instance of a template counting
# toward its template's six, and another unit is said beside it.
MONITOR_SERVICE_RESULT=exit-code says_of quest-backup \
  "met|failed|quest-backup|The unit failed: exit-code"
again() {
  UNIT_ASKED="$1" MONITOR_SERVICE_RESULT=exit-code "$says" "$1" "$work/own-pain.mjs" \
    "$work/systemctl" > "$work/out" 2>&1 || fail "asked again of $1 it ended $?, not 0"
}
for _ in 2 3 4 5 6 7 8; do again quest-backup; done
printed "said six times this hour"
count=$(grep -c "|quest-backup|" "$said")
[ "$count" -eq 6 ] || fail "one unit was said $count times in an hour, not 6"
again refs-reader
grep -qxF "met|failed|refs-reader|The unit failed: exit-code" "$said" ||
  fail "a second unit went unsaid once the first had its six"
# A saying an hour old no longer counts toward the six.
printf -v now '%(%s)T' -1
printf '%s\n' $((now - 3601)) $((now - 3601)) $((now - 3601)) $((now - 3601)) $((now - 3601)) \
  $((now - 3601)) > "$XDG_RUNTIME_DIR/pi-unit-pain/quest-backup"
again quest-backup
count=$(grep -c "|quest-backup|" "$said")
[ "$count" -eq 7 ] || fail "a unit last said an hour ago wasn't said again"

# The count failing fails nothing, and is said.
MONITOR_SERVICE_RESULT=exit-code COUNT_ENDS=1 says_of quest-backup \
  "met|failed|quest-backup|The unit failed: exit-code"
printed "couldn't be told"

# Each way of asking, and the status it should end with.
refuses() {
  local want=$1 got=0
  shift
  "$says" "$@" > /dev/null 2>&1 || got=$?
  [ "$got" -eq "$want" ] || fail "asked with [$*] it ended $got, not $want"
}
refuses 64
refuses 64 quest-backup
refuses 64 quest-backup "$work/own-pain.mjs"
refuses 64 quest-backup "$work/own-pain.mjs" "$work/systemctl" more
refuses 0 --help
refuses 0 -h
