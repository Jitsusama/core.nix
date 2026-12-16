#!/usr/bin/env bash
# The merge gate's cases for the files it lets no head lengthen, in a
# repository of its own made here: a code file past 800 lines merges no
# longer than main has it, whether or not it says why it is long or
# waits in main's list, and none arrives; what a head moves out of one
# it may add to it, and no more. Over a hundred landings once, three of
# main's five longest files grew by 658, 701 and 753 lines, each by a
# head the gate let merge. And the comments of the crate's Rust that
# name a day, which no head adds to: one more than main's tree holds
# is refused, each named by its file and line, and one moved or
# reworded is not.
#
#   merge-gate-grows-test.sh GATE COUNTS
set -euo pipefail

usage="merge-gate-grows-test.sh GATE COUNTS"
gate=$(realpath "${1:?Name the gate: ${usage}}")
counts=$(realpath "${2:?Name the counts: ${usage}}")
# shellcheck source=scripts/gate-test-kit.sh
source "$(dirname "${BASH_SOURCE[0]}")/gate-test-kit.sh"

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
# Main holds the counts' rule, the gate, a long file that
# waits in its list, one that says why, one at the line, a short one,
# a long page and a comment that names a day.
mkdir nix src scripts
echo "// On 1 December 2026 it held." > src/dated.rs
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
# many lines, one that said why saying it still.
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
  commit "a head holding $*"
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
expect refuses "${sha}" "src/brim.rs 1, main has 0" "listing it is refused as it was"
git checkout -q --detach "${first}"
lines src/brim.rs 801 "${why}"
git add src
sha=$(commit "a head that says why of the file it lengthens")
expect refuses "${sha}" "src/brim.rs: 800 before, 801 after" \
  "and saying why of it lets by no growth: it is refused"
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
said=$(bash "${gate}" --lists "${sha}" 2>&1) || true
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
expect refuses "${sha}" "src/elsewhere.rs: 0 before, 900 after" \
  "a long file moved whole to another path is refused"
# A comment that names a day: main's tree holds one, and a head may
# hold as many, wherever and however worded, and no more.
way="adds a comment that names a day to the crate's Rust, above by its file and line: say"
way+=" it in the present, or put the day in the commit."
git checkout -q --detach "${first}"
echo "// On 2 December 2026 it fell." >> src/short.rs
git add src
sha=$(commit "a head that adds a comment naming a day")
added="src/short.rs:701: // On 2 December 2026 it fell."
expect refuses "${sha}" "comments that name a day: 2 in all, main has 1"$'\n'"${added}" \
  "a head that adds a comment naming a day is refused, the line named by its file and line"
expect refuses "${sha}" "merge-gate: ${sha:0:12} ${way}" "and its refusal ends on the way"
said=$(bash "${gate}" --lists "${sha}" 2>&1) || true
if [[ ${said} == *"src/dated.rs"* || ${said} == *"raises a list"* ||
  ${said} == *$'\n'"way "* ]]; then
  echo "FAIL the comment main holds isn't named with the one added, nor a list said, nor" \
    "the rule's way out twice: ${said}" >&2
  failed=1
fi
git checkout -q --detach "${first}"
git rm -q src/dated.rs
echo "    // On 1 December 2026 it held." >> src/short.rs
git add src
sha=$(commit "a head that moves a comment naming a day")
expect merges "${sha}" "no comment naming a day is added to its Rust" \
  "a head that moves such a comment to another file merges, the yes saying none is added"
git checkout -q --detach "${first}"
echo "// Until 3 December 2026 it held fast." > src/dated.rs
git add src
sha=$(commit "a head that rewords a comment naming a day")
expect merges "${sha}" "holds main" "and so does one that rewords it, the sum as main's"
# Main as it landed is asked nothing of this: what it holds, it holds.
pass_as_main "${first}"
gate_flag=--after expect merges "${first}" "may take it" \
  "main as it landed, long files and all, may be taken"

finish
