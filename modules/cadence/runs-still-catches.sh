#!/usr/bin/env bash
# Shows runs-still.sh is a guard and not only a pass: it must accept
# the files as they are, and refuse each changed as a rewording in
# mycelium, a third word there, another reading of the two, or another
# name for either key a stop's time is read by, the field's or the one
# serde is told to print it by, would change it, saying the line it
# misses, so a case caught by another line can't stand in for its own.
# Each change is made from today's file, anchored on the line it
# changes, so the copies can't drift from the source the way kept
# fixtures would, and one that changes nothing fails here rather than
# passing as caught.
# It takes runs-still.sh, then the same files in the same order.
set -euo pipefail

check=$1
shift
files=("$@")
work=$(mktemp -d)

if ! bash "$check" "${files[@]}" 2>"$work/said"; then
  echo "a line cadence holds mycelium to, a word it copies or a key it reads, has moved:" >&2
  cat "$work/said" >&2
  exit 1
fi

# A copy of file number $2 changed by the sed program $3 must be refused,
# with the words $4.
refused() {
  local name=$1 at=$2 copy="$work/$1.rs" given=("${files[@]}")
  sed "$3" "${files[$at]}" >"$copy"
  if cmp -s "$copy" "${files[$at]}"; then
    echo "$name changed nothing in ${files[$at]}, so it can't show the check fails" >&2
    exit 1
  fi
  given[at]=$copy
  if bash "$check" "${given[@]}" 2>"$work/said"; then
    echo "the check passed ${files[$at]} with $name" >&2
    exit 1
  fi
  if ! grep -qF -- "$4" "$work/said"; then
    echo "the check refused $name, but not by saying '$4':" >&2
    cat "$work/said" >&2
    exit 1
  fi
}

refused cadence-reworded 0 \
  's/"its link is let rest"\];$/"its link rests"];/' \
  'no longer has the line: const RUNS_STILL'
refused hold-off-reworded 1 \
  '/^pub const HOLD_OFF: &str = "(mycelium hold-off)";$/s/hold-off/holds off/' \
  'no longer has the line: pub const HOLD_OFF'
refused rest-reworded 2 \
  '/^pub const SAID: &str = "its link is let rest";$/s/is let rest/rests/' \
  'no longer has the line: pub const SAID'
refused hold-off-read-otherwise 3 \
  '/self\.by\.ends_with(crate::link::membership::HOLD_OFF)$/s/ends_with/contains/' \
  'self.by.ends_with(crate::link::membership::HOLD_OFF)'
refused rest-read-otherwise 3 \
  '/self\.by\.ends_with(crate::link::at_rest::SAID)$/s/ends_with/contains/' \
  'self.by.ends_with(crate::link::at_rest::SAID)'
refused a-third-word 3 \
  's/^        self\.holds_off() || self\.rests()$/& || self.naps()/' \
  'no longer has the line:         self.holds_off() || self.rests()'
refused said-renamed 3 \
  's/^    pub said: i64,$/    pub last_said: i64,/' \
  'no longer has, one after the other, the lines:     #[serde(default)] and     pub said: i64,'
refused said-renamed-on-the-wire 3 \
  '/^    #\[serde(default)\]$/{N;/\n    pub said: i64,$/s/(default)/(default, rename = "last_said")/;}' \
  'no longer has, one after the other, the lines:     #[serde(default)] and     pub said: i64,'
refused stopped-renamed 4 \
  's/^    pub stopped: Option<Stopped>,$/    pub halted: Option<Stopped>,/' \
  'and     pub stopped: Option<Stopped>,'
refused stopped-renamed-on-the-wire 4 \
  '/^    #\[serde(default, skip_serializing_if = "Option::is_none")\]$/{N;/\n    pub stopped: Option<Stopped>,$/s/(default,/(default, rename = "halted",/;}' \
  'and     pub stopped: Option<Stopped>,'
