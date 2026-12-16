#!/usr/bin/env bash
# Holds said.sh to what its unit needs of it: a failed unit said into the
# count as a program of its own name, with systemd's word for how it
# failed and nothing the unit wrote; the word read from the unit where
# systemd handed none, and said as unknown where it is no word of
# systemd's; a name the count takes, an instance's @ made a hyphen and
# sixty letters at most; a unit still counted where the manager can't be
# asked; a run of the moment passed over, saying so; and
# 0 at its end even where the count failed, with 64 for a wrong asking.
#
# Usage: says-what-failed.sh PI-UNIT-PAIN
#
# The count's script and the systemctl here are stand-ins: the one writes
# the words it was given to a file, the other answers what the case set.
set -euo pipefail

says=$1
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
said="$work/said"

cat > "$work/own-pain.mjs" << 'EOF'
import { writeFileSync } from "node:fs";
writeFileSync(process.env.SAID, `${process.argv.slice(2).join("|")}\n`);
process.exit(Number(process.env.COUNT_ENDS ?? 0));
EOF
# A build's sandbox has no env to find bash by, so the line names it.
bash=$(command -v bash)
printf '#!%s\n' "$bash" > "$work/systemctl"
cat >> "$work/systemctl" << 'EOF'
[ -z "${MANAGER_GONE:-}" ] || exit 1
case "$*" in
*"-p Result --value "*) echo "${UNIT_RESULT:-}" ;;
*"-p Transient --value "*) echo "${UNIT_TRANSIENT:-no}" ;;
*) exit 1 ;;
esac
EOF
chmod +x "$work/systemctl"
export SAID="$said"

fail() {
  echo "says-what-failed: $*" >&2
  exit 1
}

# Runs it for `unit`, with the case's variables already set, and holds
# what the count was given to `want`, or to nothing where `want` is empty.
says_of() {
  local unit=$1 want=$2 got ended=0
  rm -f "$said"
  "$says" "$unit" "$work/own-pain.mjs" "$work/systemctl" > "$work/out" 2>&1 || ended=$?
  [ "$ended" -eq 0 ] || fail "asked of $unit it ended $ended, not 0; what it said is in $work/out"
  got=""
  [ ! -e "$said" ] || got=$(< "$said")
  [ "$got" = "$want" ] || fail "of $unit the count was given [$got], not [$want]"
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
# A name is one the count takes.
MONITOR_SERVICE_RESULT=signal says_of 'host-down@host-work' \
  "met|failed|host-down-host-work|The unit failed: signal"
long=$(printf 'u%.0s' {1..80})
MONITOR_SERVICE_RESULT=signal says_of "$long" \
  "met|failed|${long:0:60}|The unit failed: signal"
# A run of the moment is passed over, and says so.
MONITOR_SERVICE_RESULT=exit-code UNIT_TRANSIENT=yes says_of run-u4242 ""
grep -q "run of the moment" "$work/out" || fail "a run of the moment passed over unsaid"
# The count failing fails nothing, and is said.
MONITOR_SERVICE_RESULT=exit-code COUNT_ENDS=1 says_of quest-backup \
  "met|failed|quest-backup|The unit failed: exit-code"
grep -q "couldn't be told" "$work/out" || fail "the count's failing went unsaid"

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
