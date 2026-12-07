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

# A tip that changes src/share and has the tests kept nowhere is
# refused, naming the head to build them at and the command: on 7
# December 2026 such a change landed on the checks every merge waits
# for, and main failed seven tests that ask a second process.
owed="says checks.x86_64-linux.${suite} passed at the head that brings it"
unkept "${share}" "${share_tip}"
pass "${share_tip}"
expect refuses "${share_tip}" "${share_tip:0:12} changes src/share, and nothing kept in" \
  "a tip that changes src/share with the tests kept nowhere is refused"
expect refuses "${share_tip}" "${owed}, ${share:0:12}" \
  "and the refusal names the head that brings the change"
expect refuses "${share_tip}" \
  "nix-offload there github:Jitsusama/mycelium/${share} checks.x86_64-linux.${suite}" \
  "and the command that builds them there"
# It ends 1, as a refusal no asking again would change: a build at
# the head answers it.
code=0
bash "${gate}" "${share_tip}" > /dev/null 2>&1 || code=$?
if ((code != 1)); then
  echo "FAIL a tip refused for its tests ends 1, not ${code}" >&2
  failed=1
fi
# Tests kept at another commit answer nothing: at main, or at a head
# laid beside that changes nothing there.
tested "${main}"
expect refuses "${share_tip}" "${owed}, ${share:0:12}" \
  "tests kept at main are none kept at the head"
unkept "${main}" "${both_tip}" "${share}" "${other}"
pass "${both_tip}"
tested "${other}"
expect refuses "${both_tip}" "${owed}, ${share:0:12}" \
  "nor are tests kept at a head laid beside it"
# Each head that changes the folder owes them, and each one lacking
# them is named.
second=$(head_that second writes src/share/exchange.rs "more")
two_tip=$(laid "${share_tip}" "${second}")
unkept "${share}" "${second}"
pass "${two_tip}"
expect refuses "${two_tip}" "${owed}, ${share:0:12}, nor at ${second:0:12}" \
  "of two heads that change src/share and lack the tests, both are named"
each="mycelium/${share} checks.x86_64-linux.${suite}; and nix-offload there"
each+=" github:Jitsusama/mycelium/${second} checks.x86_64-linux.${suite}"
expect refuses "${two_tip}" "${each}" \
  "and the command that builds them at each"
tested "${share}"
expect refuses "${two_tip}" "${owed}, ${second:0:12}" \
  "of two heads that change src/share, the one lacking the tests is named"
said=$(bash "${gate}" "${two_tip}" 2>&1) || true
if [[ ${said} == *"${share:0:12},"* ]]; then
  echo "FAIL and the head whose tests are kept isn't named beside it" >&2
  failed=1
fi
tested "${second}"
expect merges "${two_tip}" "${yes}" \
  "and with the tests kept at both it merges"
# A file added there, one taken away and one moved out are changes
# there as much as a line is.
for change in adds removes moves; do
  git checkout -q -B "${change}" "${main}"
  case ${change} in
    adds) echo "new" > src/share/new.rs ;;
    removes) git rm -q src/share/exchange.rs ;;
    *) git mv src/share/exchange.rs src/exchange.rs ;;
  esac
  git add -A
  git commit -q -m "${change} one"
  head=$(git rev-parse HEAD)
  tip=$(laid "${main}" "${head}")
  pass "${tip}"
  expect refuses "${tip}" "${owed}, ${head:0:12}" \
    "a head that ${change} a file under src/share owes the tests"
done
# A head that is no merge onto main brings its change itself, so the
# tests are owed at it: a plain commit on main, and a merge whose
# first parent isn't main.
pass "${share}"
expect refuses "${share}" "${owed}, ${share:0:12}" \
  "a plain head on main that changes src/share owes the tests at itself"
tested "${share}"
expect merges "${share}" "${yes}" \
  "and merges once they are kept there"
tree=$(git rev-parse "${share}^{tree}")
turned=$(git commit-tree "${tree}" -p "${share}" -p "${main}" -m "main merged under a head")
unkept "${share}"
pass "${turned}"
tested "${main}"
expect refuses "${turned}" "${owed}, ${turned:0:12}" \
  "a merge whose first parent isn't main owes the tests at itself, not at what it merged in"
# A tip made again whose head lacks the tests carries no pass: the
# gate ends 3, as where checks built would answer, and names the head.
git push -q origin "${onward}:main"
unkept "${share}" "${share_tip}" "${main}"
pass "${share_tip}"
remade "ends 3" "${share_tip}" "${again}" "${owed}, ${share:0:12}" \
  "a tip made again whose head lacks the tests carries no pass"
git push -q -f origin "${main}:main"
# A git that can't say whether the tip changes the folder has said
# neither yes nor no, so the gate judges nothing.
real_git=$(command -v git)
mkdir "${work}/failing-git"
cat > "${work}/failing-git/git" << EOF_GIT
#!${BASH}
if [[ " \$* " == *" diff-tree "* ]]; then
  echo "fatal: the trees can't be read" >&2
  exit 128
fi
exec "${real_git}" "\$@"
EOF_GIT
chmod +x "${work}/failing-git/git"
pass "${other_tip}"
PATH="${work}/failing-git:${PATH}" expect "ends 4" "${other_tip}" \
  "git couldn't say whether ${other_tip:0:12} changes src/share" \
  "a git that fails asked what a tip changes is no yes and no refusal"

finish
