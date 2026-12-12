#!/usr/bin/env bash
# The merge gate's cases for the files it lets no head lengthen, in a
# repository of its own made here: a code file past 800 lines merges
# no longer than main has it, whether or not it says why it is long or
# waits in main's list, and none arrives; what a head moves out of one
# it may add to it, and no more. From main's 1581st landing to its
# 1682nd, on 12 December 2026, three of its five longest files grew
# by 658, 701 and 753 lines, each by a head the gate let merge. A
# train's tip is told the same before anything is built at it, so the
# train of such a head is never made.
#
#   merge-gate-grows-test.sh GATE TRAIN COUNTS
set -euo pipefail

usage="merge-gate-grows-test.sh GATE TRAIN COUNTS"
gate=$(realpath "${1:?Name the gate: ${usage}}")
train=$(realpath "${2:?Name the train: ${usage}}")
counts=$(realpath "${3:?Name the counts: ${usage}}")
# shellcheck source=scripts/gate-test-kit.sh
source "$(dirname "${BASH_SOURCE[0]}")/gate-test-kit.sh"
train=$(tried_copy "${train}")

# A file at `path` of `count` lines, the first holding `text` where
# one is given.
lines() {
  mkdir -p "$(dirname "$1")"
  awk -v count="$2" -v text="${3:-}" \
    'BEGIN { for (n = 1; n <= count; n++) print (n == 1 && text != "" ? text : "// line " n) }' \
    > "$1"
}
why="// Long because it is one table."

git init -q --bare -b main "${work}/origin.git"
git clone -q "${work}/origin.git" "${work}/tree" 2> /dev/null
into "${work}/tree"
# Main holds the counts' rule, the gate a train asks, a long file that
# waits in its list, one that says why, one at the line, a short one
# and a long page.
mkdir nix src scripts
cp "${counts}" nix/counts.sh
cp "${gate}" scripts/merge-gate.sh
lines src/long.rs 900
lines src/said.rs 900 "${why}"
lines src/brim.rs 800
lines src/short.rs 700
lines PAGE.md 900
printf '%s\n' "# Waiting." "src/long.rs" > nix/long-files-waiting.txt
git add nix src scripts PAGE.md
first=$(commit first)
git push -q origin HEAD:main

# A head off main holding each `path=count` named as a file of that
# many lines, one that said why saying it still, with every check a
# merge waits for passed there, so only the counts can refuse it.
headed() {
  local pair path said
  git checkout -q --detach "${first}"
  for pair in "$@"; do
    path=${pair%%=*}
    said=""
    if [[ -f ${path} ]] && grep -q "^${why}\$" "${path}"; then said=${why}; fi
    lines "${path}" "${pair#*=}" "${said}"
    git add "${path}"
  done
  local sha
  sha=$(commit "a head holding $*")
  pass "${sha}"
  echo "${sha}"
}

sha=$(headed src/short.rs=750)
expect merges "${sha}" "holds main" "a head that lengthens a file short of the line merges"
sha=$(headed src/short.rs=800)
expect merges "${sha}" "holds main" "as does one that brings it to the line"
sha=$(headed src/long.rs=900 src/short.rs=701)
expect merges "${sha}" "holds main" "and one that leaves a long file as long as main has it"
sha=$(headed src/long.rs=901)
expect refuses "${sha}" "src/long.rs: 900 before, 901 after" \
  "a head that lengthens a long file by a line is refused, the file named with both lengths"
expect refuses "${sha}" "in a refactor commit of this head" "and told what mends it"
sha=$(headed src/said.rs=901)
expect refuses "${sha}" "src/said.rs: 900 before, 901 after" \
  "a long file that says why is held as any other"
sha=$(headed src/brim.rs=801)
expect refuses "${sha}" "src/brim.rs: 800 before, 801 after" \
  "a head that takes a file past the line is refused"
git checkout -q --detach "${first}"
lines src/brim.rs 801
printf '%s\n' "# Waiting." "src/long.rs" "src/brim.rs" > nix/long-files-waiting.txt
git add nix src
sha=$(commit "a head that lists the file it lengthens")
pass "${sha}"
expect refuses "${sha}" "src/brim.rs 1, main has 0" "listing it is refused as it was"
git checkout -q --detach "${first}"
lines src/brim.rs 801 "${why}"
git add src
sha=$(commit "a head that says why of the file it lengthens")
pass "${sha}"
expect refuses "${sha}" "src/brim.rs: 800 before, 801 after" \
  "and saying why of it, which main's counts let by until 12 December 2026, is refused"
sha=$(headed src/new.rs=801)
expect refuses "${sha}" "src/new.rs: 0 before, 801 after" \
  "a new file past the line is refused, as 0 before"
sha=$(headed src/new.rs=800)
expect merges "${sha}" "holds main" "a new file at the line merges"
sha=$(headed src/long.rs=850 src/moved-out.rs=50 src/short.rs=750)
expect merges "${sha}" "holds main" \
  "a head that moves lines out of a long file into one of its own merges"
sha=$(headed src/long.rs=900 src/moved-out.rs=50)
expect merges "${sha}" "holds main" \
  "and may put back as many as it moved out"
sha=$(headed src/long.rs=899 src/said.rs=901)
expect refuses "${sha}" "src/said.rs: 900 before, 901 after" \
  "a line out of one long file pays for none into another"
said=$(bash "${gate}" "${sha}" 2>&1) || true
if [[ ${said} == *"src/long.rs:"* ]]; then
  echo "FAIL the file that shrank isn't named with the one that grew: ${said}" >&2
  failed=1
fi
sha=$(headed src/long.rs=901 src/brim.rs=801)
expect refuses "${sha}" "src/brim.rs: 800 before, 801 after"$'\n'"src/long.rs: 900 before, 901 after" \
  "every file that grew is named, a line each"
sha=$(headed PAGE.md=1000)
expect merges "${sha}" "holds main" "a page is no code file, so a long one may grow"
# A long file moved to another path is a new file past the line: its
# writer cuts it as it moves.
git checkout -q --detach "${first}"
git mv src/long.rs src/elsewhere.rs
sha=$(commit "a head that moves a long file whole")
pass "${sha}"
expect refuses "${sha}" "src/elsewhere.rs: 0 before, 900 after" \
  "a long file moved whole to another path is refused"
# Main as it landed is asked nothing of this: what it holds, it holds.
pass_as_main "${first}"
gate_flag=--after expect merges "${first}" "may take it" \
  "main as it landed, long files and all, may be taken"

# Asked only what tests a tip owes, as making a train asks of the tip
# it has laid, the gate names the long files it lengthens too, in the
# words it says as the tip lands and by an end of its own, 5: until
# the change after 12 December 2026 such a tip was pushed, every check
# a merge waits for was built at it, and its landing first said so.
sha=$(headed src/short.rs=750)
owed "owes none" "${sha}" "of its counts only its long files were read, and no check" \
  "a tip that lengthens no long file owes none, and is told what was read of it"
sha=$(headed src/long.rs=901)
owed "ends 5" "${sha}" "src/long.rs: 900 before, 901 after" \
  "a tip that lengthens a long file is told so before anything is built at it, ending 5"
if [[ ${said} != *"in a refactor commit of this head"*"ends 5, since 1 says tests are owed"* ||
  ${said} == *"make the train again"* ]]; then
  echo "FAIL and it is told what mends it, why it ends 5 and of no tests to build: ${said}" >&2
  failed=1
fi
sha=$(headed src/long.rs=901 src/share/ledger.rs=10)
owed "ends 1" "${sha}" "src/long.rs: 900 before, 901 after" \
  "a tip that lengthens a long file and owes tests is told of the file, ending 1"
if [[ ${said} != *"checks.x86_64-linux.mycelium-tests-pass-in-dev"*"make the train again"* ]]; then
  echo "FAIL and of the tests it owes, as any tip that owes them: ${said}" >&2
  failed=1
fi
git checkout -q --detach "${first}"
lines src/brim.rs 801
printf '%s\n' "# Waiting." "src/long.rs" "src/brim.rs" > nix/long-files-waiting.txt
git add nix src
sha=$(commit "a tip that lists the file it lengthens")
owed "ends 5" "${sha}" "src/brim.rs: 800 before, 801 after" \
  "a tip that lists the file it lengthens is told of the file"
if [[ ${said} == *"main has 0"* ]]; then
  echo "FAIL and its lists stay unread until it lands: ${said}" >&2
  failed=1
fi
# Making a train asks, so the train of a head that lengthens a long
# file is made nowhere and no check is built at its tip. The train
# says the gate's end as an asking's, and to mend what the gate names
# of a head before making it again: until the change after 12
# December 2026 it said the gate hadn't said whether tests are owed.
sha=$(headed src/long.rs=901)
code=0
said=$(bash "${train}" make "${sha}" 2>&1) || code=$?
if ((code != 1)) ||
  [[ ${said} != *"src/long.rs: 900 before, 901 after"*"the gate ended 5 of "* ||
    ${said} != *"no train is pushed"*"mend what it names of a head, where it names one"* ]]; then
  echo "FAIL no train is made of a head that lengthens a long file, which is named:" \
    "it ends ${code}, saying: ${said}" >&2
  failed=1
fi
trains=$(git ls-remote origin 'refs/heads/train/*')
if [[ -n ${trains} ]]; then
  echo "FAIL and nothing is pushed for a check to be built at: ${trains}" >&2
  failed=1
fi
sha=$(headed src/long.rs=850 src/moved-out.rs=50)
code=0
said=$(bash "${train}" make "${sha}" 2>&1) || code=$?
trains=$(git ls-remote origin 'refs/heads/train/*')
if ((code != 0)) || [[ -z ${trains} ]]; then
  echo "FAIL a train is made of a head that moves lines out of one:" \
    "it ends ${code}, saying: ${said}" >&2
  failed=1
fi
# A main that moved since the tip was made refuses nothing here: the
# tip is read against the main it was made on, so what main moved out
# of a long file since isn't read as the tip's to move out.
sha=$(headed src/short.rs=750)
git checkout -q --detach "${first}"
lines src/long.rs 850
git add src
moved=$(commit "main moves lines out of a long file")
git push -q origin "${moved}:main"
owed "owes none" "${sha}" "read against main at ${first:0:12}" \
  "a tip made before main shortened a long file lengthens none, read against its own main"
# The rule that reads it is main's as it is now, whichever main it
# is read against.
echo 'echo "src/short.rs: 1 before, 2 after, by the rule main has now"' > nix/counts.sh
git add nix
ruled=$(commit "main changes its rule")
git push -q origin "${ruled}:main"
owed "ends 5" "${sha}" "by the rule main has now" \
  "and the rule that reads it is main's as it is now"

finish
