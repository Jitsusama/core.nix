#!/usr/bin/env bash
# The merge gate's cases for the tests a change waits for before it
# merges, in a repository of its own made here: a tip that changes
# nothing under src/share merges on the checks every merge waits for,
# and one that does merges only where the tests in a debug build are
# kept as passed at the head that brings the change, or at the tip.
#
#   merge-gate-suites-test.sh GATE COUNTS
set -euo pipefail

usage="merge-gate-suites-test.sh GATE COUNTS"
gate=$(realpath "${1:?Name the gate: ${usage}}")
counts=$(realpath "${2:?Name the counts: ${usage}}")
# shellcheck source=scripts/gate-test-kit.sh
source "$(dirname "${BASH_SOURCE[0]}")/gate-test-kit.sh"

git init -q --bare -b main "${work}/origin.git"
git clone -q "${work}/origin.git" "${work}/tree" 2> /dev/null
cd "${work}/tree"
mkdir -p nix src/share src/link
cp "${counts}" nix/counts.sh
echo "a ledger" > src/share/ledger.rs
echo "an exchange" > src/share/exchange.rs
echo "a pace" > src/link/share_pace.rs
echo "what is shared" > src/shared.rs
echo "other code" > src/other.rs
git add nix src
main=$(commit main)
git push -q origin HEAD:main

suite=mycelium-tests-pass-in-dev
# The merge of head `$2` onto `$1` as git makes it, said as its commit.
laid() {
  local tree
  tree=$(git merge-tree --write-tree --no-messages "$1" "$2")
  git commit-tree "${tree%%$'\n'*}" -p "$1" -p "$2" -m "merge ${2:0:12}"
}
# A head off main, named `$1`, once the command after it has changed
# the tree, said as its commit.
head_that() {
  local name=$1
  shift
  git checkout -q -B "${name}" "${main}"
  "$@"
  git add -A
  git commit -q -m "${name}"
  git rev-parse HEAD
}
writes() {
  echo "$2" >> "$1"
}
# The tests in a debug build kept as passed at a commit, beside what
# is kept there already.
tested() {
  printf '{"check":"checks.x86_64-linux.%s","dir":null}\n' "${suite}" \
    >> "${MERGE_GATE_PASSED}/$1"
}
# Nothing kept as passed at each commit named.
unkept() {
  local sha
  for sha in "$@"; do
    rm -f "${MERGE_GATE_PASSED}/${sha}"
  done
}
# Whether the gate let `new` merge as `old` made again, and said `words`.
remade() {
  local meant=$1 old=$2 new=$3 words=$4 why=$5 said code=0
  said=$(bash "${gate}" --remade "${old}" "${new}" 2>&1) || code=$?
  local did=merges
  ((code == 0)) || did="ends ${code}"
  if [[ ${did} != "${meant}" || ${said} != *"${words}"* ]]; then
    echo "FAIL ${why}: it ${did}, saying: ${said}" >&2
    failed=1
  fi
}

yes="holds main and every check a merge waits for passed there"
other=$(head_that other writes src/other.rs "more")
share=$(head_that share writes src/share/ledger.rs "more")
other_tip=$(laid "${main}" "${other}")
share_tip=$(laid "${main}" "${share}")

# A tip that changes nothing under src/share waits for no more than
# every merge does.
pass "${other_tip}"
expect merges "${other_tip}" "${yes}" \
  "a tip that changes nothing under src/share merges on the checks every merge waits for"
# Nor does one that changes a file named like the folder, or a file of
# that name elsewhere: the folder is src/share and no other.
beside=$(head_that beside writes src/shared.rs "more")
git checkout -q beside
writes src/link/share_pace.rs "more"
beside=$(commit "and the pace")
beside_tip=$(laid "${main}" "${beside}")
pass "${beside_tip}"
expect merges "${beside_tip}" "${yes}" \
  "a change to src/shared.rs and to src/link/share_pace.rs is no change under src/share"
# Nor one whose head changed the folder and put it back: what is read
# is what the merge brings, not what its commits passed through.
git checkout -q -B back "${share}"
git checkout -q "${main}" -- src/share
writes src/other.rs "and more"
back=$(commit "put back")
back_tip=$(laid "${main}" "${back}")
pass "${back_tip}"
expect merges "${back_tip}" "${yes}" \
  "a head that changed src/share and put it back brings no change there"

# A tip that changes src/share merges where the tests in a debug build
# are kept as passed at the head that brings the change: a head never
# changes, so its pass is never stale, however main moves.
pass "${share_tip}"
tested "${share}"
expect merges "${share_tip}" "${yes}" \
  "a tip that changes src/share merges once the tests passed at the head that brings it"
# Or at the tip itself, with the checks every merge waits for.
unkept "${share}"
pass "${share_tip}"
tested "${share_tip}"
expect merges "${share_tip}" "${yes}" \
  "or once they passed at the tip itself"
# Of two heads a tip lays, only the one that changes the folder owes
# them.
both_tip=$(laid "${share_tip}" "${other}")
unkept "${share}" "${other}" "${share_tip}"
pass "${both_tip}"
tested "${share}"
expect merges "${both_tip}" "${yes}" \
  "of two heads laid, the one that changes src/share alone owes the tests"
# A tip made again on a main that moved carries the same: the tests
# kept at the head stand, and so do tests kept at the tip it was.
git checkout -q -B trunk "${main}"
onward=$(commit onward)
git push -q origin HEAD:main
again=$(laid "${onward}" "${share}")
unkept "${share}" "${share_tip}"
pass "${share_tip}"
tested "${share}"
remade merges "${share_tip}" "${again}" "made again there" \
  "a tip made again merges on tests kept at the head it lays"
unkept "${share}"
pass "${share_tip}"
tested "${share_tip}"
remade merges "${share_tip}" "${again}" "made again there" \
  "or on tests kept at the tip it was, with the rest of its pass"
# The checks asked for by name are as they were: the tests are named
# among those left for main, and not among those every merge waits for.
asked=$(bash "${gate}" --asks)
if [[ ${asked} == *"${suite}"* ]]; then
  echo "FAIL the checks every merge waits for don't name the tests: ${asked}" >&2
  failed=1
fi
asked=$(bash "${gate}" --asks --after)
if [[ ${asked} != *"checks.x86_64-linux.${suite}"* ]]; then
  echo "FAIL the checks left for main still name the tests: ${asked}" >&2
  failed=1
fi
git push -q -f origin "${main}:main"

finish
