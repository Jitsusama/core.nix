#!/usr/bin/env bash
# The merge gate's cases for the tests a change waits for before it
# merges, in a repository of its own made here: a tip that changes
# nothing under src/share merges on the checks every merge waits for,
# and one that does merges only where the tests in a debug build are
# kept as passed at the head that brings the change, or at the tip.
# With them, the cases for which flake a kept check was built from.
#
#   merge-gate-suites-test.sh GATE COUNTS
set -euo pipefail

usage="merge-gate-suites-test.sh GATE COUNTS"
gate=$(realpath "${1:?Name the gate: ${usage}}")
counts=$(realpath "${2:?Name the counts: ${usage}}")
# shellcheck source=scripts/gate-test-kit.sh
source "$(dirname "${BASH_SOURCE[0]}")/gate-test-kit.sh"

# Each folder or file the gate names is one the tree this file sits
# in holds: a change that moves one leaves the gate judging by a name
# nothing is under, every later change there merging untested, so it
# must name where it went, which is a change to the gate and read as
# one. And each has its reason beside it, one for one, or the refusal
# would say another's of it.
here=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
named=$(sed -n 's/^suites_for=(\(.*\))$/\1/p' "${gate}")
if [[ -z ${named} ]]; then
  echo "FAIL the gate names no folder whose changes wait for the tests" >&2
  failed=1
fi
names=0
for folder in ${named}; do
  names=$((names + 1))
  if [[ ! -e ${here}/${folder} ]]; then
    echo "FAIL the gate holds changes to ${folder} to the tests, and this" \
      "tree has no such folder or file: name where it went" >&2
    failed=1
  fi
done
reasons=$(sed -n '/^suites_why=($/,/^)$/p' "${gate}" | grep -c '^  "' || true)
if ((reasons != names)); then
  echo "FAIL the gate names ${names} folders and files whose changes wait for" \
    "the tests, and says why of ${reasons}" >&2
  failed=1
fi

git init -q --bare -b main "${work}/origin.git"
git clone -q "${work}/origin.git" "${work}/tree" 2> /dev/null
into "${work}/tree"
mkdir -p nix src/share src/link src/node tests/realm
cp "${counts}" nix/counts.sh
echo "a ledger" > src/share/ledger.rs
echo "an exchange" > src/share/exchange.rs
echo "a pace" > src/link/share_pace.rs
echo "what is shared" > src/shared.rs
echo "other code" > src/other.rs
echo "the hubs" > src/node/hub.rs
echo "an arrival" > src/node/arrival.rs
echo "the hubs' bar" > tests/hubs.rs
echo "what a hub reads" > tests/hubs_read.rs
echo "ten thousand cells and their bars" > tests/realm/mod.rs
echo "what counts them" > tests/realm/counting.rs
echo "several realms" > tests/realms.rs
git add nix src tests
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
writes src/link/share_pace.rs "more"
git add src/link/share_pace.rs
beside=$(commit "and the pace")
if git diff --quiet "${main}" "${beside}" -- src/shared.rs ||
  git diff --quiet "${main}" "${beside}" -- src/link/share_pace.rs; then
  echo "FAIL the head of the case below changes both files it names" >&2
  failed=1
fi
beside_tip=$(laid "${main}" "${beside}")
pass "${beside_tip}"
expect merges "${beside_tip}" "${yes}" \
  "a change to src/shared.rs and to src/link/share_pace.rs is no change under src/share"
# Nor one whose head changed the folder and put it back: what is read
# is what the merge brings, not what its commits passed through.
git checkout -q -B back "${share}"
git checkout -q "${main}" -- src/share
writes src/other.rs "and more"
git add src/other.rs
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
# Kept at a tip, they answer for the merges under it that hold the
# folder as it does, the ones they ran on. The inner merge of a train
# tested at its tip alone holds another, on main's own line once it
# lands, so its head owes them as under any tip.
second=$(head_that second writes src/share/exchange.rs "more")
train_tip=$(laid "${share_tip}" "${second}")
unkept "${share}" "${share_tip}"
pass "${train_tip}"
tested "${train_tip}"
expect refuses "${train_tip}" "passed at the head that brings it, ${share:0:12}:" \
  "a train tested at its tip alone owes the tests at the head its inner merge lays"
ran="the tests kept at ${train_tip:0:12} ran on ${named} as it holds it, and"
ran+=" ${share_tip:0:12}, which lays ${share:0:12} on main under it, holds it otherwise"
expect refuses "${train_tip}" "${ran}" \
  "and is told which merge holds another folder than the tests ran on"
tested "${share}"
expect merges "${train_tip}" "${yes}" \
  "and merges once they passed at that head too"
unkept "${share}" "${train_tip}"
# Of two heads a tip lays, only the one that changes the folder owes
# them.
both_tip=$(laid "${share_tip}" "${other}")
unkept "${share}" "${other}" "${share_tip}"
pass "${both_tip}"
tested "${share}"
expect merges "${both_tip}" "${yes}" \
  "of two heads laid, the one that changes src/share alone owes the tests"
# What a merge changes is read against the one before it, and not
# the head against main: a head cut before main gained a change under
# src/share differs from main there, having changed nothing.
git checkout -q -B gained "${main}"
writes src/share/exchange.rs "main's own"
git add src/share/exchange.rs
gained=$(commit "main changes the folder")
git push -q origin HEAD:main
late_tip=$(laid "${gained}" "${share}")
late_tip=$(laid "${late_tip}" "${other}")
pass "${late_tip}"
expect merges "${late_tip}" "${yes}" \
  "a head cut before main changed src/share, changing nothing there, owes no tests"
git push -q -f origin "${main}:main"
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
# Not where main changed the folder since: the tip made again holds
# another than the tests ran on, and the head owes them.
git push -q -f origin "${gained}:main"
joined=$(laid "${gained}" "${share}")
remade "ends 1" "${share_tip}" "${joined}" "passed at the head that brings it, ${share:0:12}:" \
  "a tip made again on a main that changed src/share owes the tests at its head"
git push -q -f origin "${onward}:main"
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
expect refuses "${share_tip}" "${share_tip:0:12} changes src/share, and nothing kept in ${kept_said} says" \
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
# And says what to land once they pass.
expect refuses "${share_tip}" "once they pass there, land ${share_tip} again" \
  "and the refusal says what to land once they pass"
expect refuses "${share_tip}" \
  "again. Where main has moved by then, landing it lays its heads onto main again" \
  "and what landing it does where main has moved by then"
second_process="which ask a second process what the library's own tests don't. Build"
the_bar="hold the hub records to their bar, which no check a merge waits for does"
expect refuses "${share_tip}" "in a debug build, ${second_process}" \
  "and why a change under src/share waits for them"
# A file the gate names waits as the folder does, and the refusal
# names which path the tip changes and why that one waits: on 9
# December 2026 a change to src/node/hub.rs landed on the checks every
# merge waits for and held the hub records past their bar at main.
hub=$(head_that hub writes src/node/hub.rs "more")
hub_tip=$(laid "${main}" "${hub}")
pass "${hub_tip}"
expect refuses "${hub_tip}" "${hub_tip:0:12} changes src/node/hub.rs, and nothing kept in" \
  "a tip that changes src/node/hub.rs with the tests kept nowhere is refused, naming the file"
expect refuses "${hub_tip}" "${owed}, ${hub:0:12}: a change there waits" \
  "and the head that brings the change"
expect refuses "${hub_tip}" "in a debug build, which ${the_bar}. Build" \
  "and why a change to that file waits for them"
said=$(bash "${gate}" "${hub_tip}" 2>&1) || true
if [[ ${said} == *"src/share"* || ${said} == *"second process"* ]]; then
  echo "FAIL and nothing is said of src/share, which it doesn't change: ${said}" >&2
  failed=1
fi
tested "${hub}"
expect merges "${hub_tip}" "${yes}" \
  "and merges once the tests passed at the head that brings it"
unkept "${hub}"
# So does the test that holds the bar: a bar moved to pass is the
# same red unseen.
bar=$(head_that bar writes tests/hubs.rs "a higher bar")
bar_tip=$(laid "${main}" "${bar}")
pass "${bar_tip}"
expect refuses "${bar_tip}" "${bar_tip:0:12} changes tests/hubs.rs, and nothing kept in" \
  "a tip that changes tests/hubs.rs owes the tests, naming that file"
# Changed together, each is named and their one reason said once.
git checkout -q -B twice "${hub}"
writes tests/hubs.rs "a higher bar"
git add tests/hubs.rs
twice=$(commit "and the bar")
twice_tip=$(laid "${main}" "${twice}")
pass "${twice_tip}"
expect refuses "${twice_tip}" \
  "${twice_tip:0:12} changes src/node/hub.rs and tests/hubs.rs, and nothing kept in" \
  "a tip that changes both is told of both"
expect refuses "${twice_tip}" "in a debug build, which ${the_bar}. Build" \
  "and their one reason once"
# With the folder, each is named in the gate's own order, and each
# reason said.
git checkout -q -B wide "${share}"
writes src/node/hub.rs "more"
git add src/node/hub.rs
wide=$(commit "and the hubs")
wide_tip=$(laid "${main}" "${wide}")
pass "${wide_tip}"
expect refuses "${wide_tip}" \
  "${wide_tip:0:12} changes src/share and src/node/hub.rs, and nothing kept in" \
  "a tip that changes src/share and src/node/hub.rs is told of both"
expect refuses "${wide_tip}" \
  "which ask a second process what the library's own tests don't and ${the_bar}. Build" \
  "and why each waits"
# The folder the bars' fixture and assert are kept in waits as the
# two files do, with its own reason: the assert that failed on 9
# December 2026 is there, and a bar moved there is the same red
# unseen.
realm=$(head_that realm writes tests/realm/mod.rs "a higher bar")
realm_tip=$(laid "${main}" "${realm}")
pass "${realm_tip}"
the_fixture="read ten thousand cells against their bars by the fixture and the assert kept there"
expect refuses "${realm_tip}" "${realm_tip:0:12} changes tests/realm, and nothing kept in" \
  "a tip that changes tests/realm/mod.rs owes the tests, naming the folder"
expect refuses "${realm_tip}" "in a debug build, which ${the_fixture}. Build" \
  "and why a change in that folder waits for them"
said=$(bash "${gate}" "${realm_tip}" 2>&1) || true
if [[ ${said} == *"hub records"* || ${said} == *"second process"* ]]; then
  echo "FAIL and nothing is said of the paths it doesn't change: ${said}" >&2
  failed=1
fi
tested "${realm}"
expect merges "${realm_tip}" "${yes}" \
  "and merges once the tests passed at the head that brings it"
unkept "${realm}"
counting=$(head_that counting writes tests/realm/counting.rs "more")
counting_tip=$(laid "${main}" "${counting}")
pass "${counting_tip}"
expect refuses "${counting_tip}" \
  "${counting_tip:0:12} changes tests/realm, and nothing kept in" \
  "a tip that changes the folder's other file owes them too"
# With the hubs' file, each is named and each reason said.
git checkout -q -B hub-and-realm "${hub}"
writes tests/realm/mod.rs "a higher bar"
git add tests/realm/mod.rs
hub_realm=$(commit "and the realm")
hub_realm_tip=$(laid "${main}" "${hub_realm}")
pass "${hub_realm_tip}"
expect refuses "${hub_realm_tip}" \
  "${hub_realm_tip:0:12} changes src/node/hub.rs and tests/realm, and nothing kept in" \
  "a tip that changes src/node/hub.rs and tests/realm is told of both"
expect refuses "${hub_realm_tip}" "which ${the_bar} and ${the_fixture}. Build" \
  "and why each waits"
# A file beside the one named, one named like the test and one named
# like the folder wait for no more than every merge does: the names
# are those two files and that folder.
near=$(head_that near writes src/node/arrival.rs "more")
writes tests/hubs_read.rs "more"
git add tests/hubs_read.rs
writes tests/realms.rs "more"
git add tests/realms.rs
near=$(commit "and what a hub reads")
if git diff --quiet "${main}" "${near}" -- src/node/arrival.rs ||
  git diff --quiet "${main}" "${near}" -- tests/hubs_read.rs ||
  git diff --quiet "${main}" "${near}" -- tests/realms.rs; then
  echo "FAIL the head of the case below changes each file it names" >&2
  failed=1
fi
near_tip=$(laid "${main}" "${near}")
pass "${near_tip}"
expect merges "${near_tip}" "${yes}" \
  "a change to src/node/arrival.rs, tests/hubs_read.rs and tests/realms.rs is no change to a named path"
# The tests are said first, before the checks every merge waits for
# are kept at the tip, so they are built beside those and not after.
unkept "${share_tip}"
expect refuses "${share_tip}" "${owed}, ${share:0:12}" \
  "a tip with nothing kept is told of the tests it owes"
expect refuses "${share_tip}" "says these passed at ${share_tip:0:12}" \
  "and of the checks every merge waits for"
pass "${share_tip}"
# A check of that name built from a flake in a folder of the head's
# is no pass of the tests: the head's root names them.
printf '{"check":"checks.x86_64-linux.%s","dir":"beside"}\n' "${suite}" \
  >> "${MERGE_GATE_PASSED}/${share}"
expect refuses "${share_tip}" "${owed}, ${share:0:12}" \
  "tests kept as built from a flake in a folder of the head are none"
expect refuses "${share_tip}" \
  "${share:0:12} (kept there only as built from a flake in a folder beside its root's" \
  "and the refusal says they are kept there only as built from such a flake"
unkept "${share}"
# Nor is any other check, at a tip or at main once landed, nor a
# Mac's build: a commit may bring a flake in a folder beside that
# names every check and builds nothing.
beside_record() {
  printf '{"check":"checks.%s","dir":"beside"}\n' "$2" >> "${MERGE_GATE_PASSED}/$1"
}
pass "${other_tip}" counts-only-fall
beside_record "${other_tip}" x86_64-linux.counts-only-fall
expect refuses "${other_tip}" "checks.x86_64-linux.counts-only-fall. Build" \
  "a check a merge waits for, kept as built from a flake in a folder, is none"
pass_as_main "${main}" mycelium
beside_record "${main}" x86_64-linux.mycelium
gate_flag=--after expect refuses "${main}" \
  "passed at ${main:0:12}: checks.x86_64-linux.mycelium. Build" \
  "nor is a check left for main, at main once landed"
pass_as_main "${main}"
beside_record "${main}" aarch64-darwin.mycelium
gate_flag=--after expect merges "${main}" "No Mac built it" \
  "nor is a Mac's build from a flake in a folder a Mac's build of main"
unkept "${main}"
pass "${other_tip}"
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
each="mycelium/${share} checks.x86_64-linux.${suite} && nix-offload there"
each+=" github:Jitsusama/mycelium/${second} checks.x86_64-linux.${suite}"
expect refuses "${two_tip}" "${each}" \
  "and the command that builds them at each, as a shell runs it"
tested "${share}"
expect refuses "${two_tip}" "${owed}, ${second:0:12}:" \
  "of two heads that change src/share, the one lacking the tests alone is named"
said=$(bash "${gate}" "${two_tip}" 2>&1) || true
if [[ ${said} == *"${share:0:12}"* ]]; then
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
expect refuses "${share}" \
  "${share:0:12}, the tip itself, which isn't a line of merges" \
  "and is told that it is no line of merges, so no head's pass is looked for"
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
# Nor does a merge of the right parents holding a tree git didn't
# make of them borrow a pass: one whose tree brings a change under
# src/share its second parent doesn't owes the tests at itself,
# whatever is kept at that parent.
tree=$(git rev-parse "${share_tip}^{tree}")
forged=$(git commit-tree "${tree}" -p "${main}" -p "${other}" -m "a tree of its writer's")
unkept "${main}" "${share}"
pass "${forged}"
tested "${other}"
tested "${main}"
expect refuses "${forged}" "${owed}, ${forged:0:12}" \
  "a merge holding a change its head doesn't bring owes the tests at itself"
# As does a merge git can't make, its clash settled by hand: what
# settled it is the tip's own.
git push -q origin "${gained}:main"
clash=$(head_that clash writes src/share/exchange.rs "a head's own")
git checkout -q -B settled "${gained}"
git merge -q --no-commit "${clash}" > /dev/null 2>&1 || true
echo "settled by hand" > src/share/exchange.rs
git add src/share/exchange.rs
tree=$(git write-tree)
git merge --abort 2> /dev/null || git reset -q --hard
settled=$(git commit-tree "${tree}" -p "${gained}" -p "${clash}" -m "settled by hand")
pass "${settled}"
tested "${clash}"
expect refuses "${settled}" "${owed}, ${settled:0:12}" \
  "a merge whose clash was settled by hand owes the tests at itself"
# Nor is the tree git leaves of a clash, its marks in it, one git
# made of the merge.
marked=$(git merge-tree --write-tree --no-messages "${gained}" "${clash}") || true
marked=$(git commit-tree "${marked%%$'\n'*}" -p "${gained}" -p "${clash}" -m "marks and all")
pass "${marked}"
expect refuses "${marked}" "${owed}, ${marked:0:12}" \
  "a merge holding the marks of its clash owes the tests at itself"
git push -q -f origin "${main}:main"
# A merge of a head that shares no history with main is no such line
# either, and no failing of git's, which refuses that merge the same
# way each time it is asked: the tip is refused, and nobody is told
# to ask once more.
git checkout -q --orphan apart
apart=$(commit apart)
tree=$(git rev-parse "${share_tip}^{tree}")
strange=$(git commit-tree "${tree}" -p "${main}" -p "${apart}" -m "a head from elsewhere")
pass "${strange}"
expect refuses "${strange}" \
  "${owed}, ${strange:0:12}, the tip itself, which isn't a line of merges" \
  "a merge of a head that shares no history with main is no line of merges"
# A tip made again whose head lacks the tests carries no pass, and
# ends 1: on 3 the train sends its writer to build the checks at the
# tip, which answer nothing here. The gate names the head, and says
# to land the tip that passed again once they pass, which lands where
# its pass still carries by then: tests started at the head before
# the tip was made end inside the thirty minutes a pass carries for.
git push -q origin "${onward}:main"
unkept "${share}" "${share_tip}" "${main}"
pass "${share_tip}"
remade "ends 1" "${share_tip}" "${again}" "${owed}, ${share:0:12}" \
  "a tip made again whose head lacks the tests carries no pass"
cure="once they pass there, land ${share_tip} again: it lands where it was made,"
cure+=" and its pass of the checks last written, no more than thirty minutes"
cure+=" before. Where either is older by then, make the train again, build the"
cure+=" checks at its tip and land that."
remade "ends 1" "${share_tip}" "${again}" "${cure}" \
  "and is told to land the tip that passed again, and what to do where it is too old"
said=$(bash "${gate}" --remade "${share_tip}" "${again}" 2>&1) || true
if [[ ${said} == *"carries one by then"* ]]; then
  echo "FAIL and isn't told that no pass carries by then: ${said}" >&2
  failed=1
fi
# Where its pass doesn't carry either it ends the same, told of the
# tests alone: checks built at the tip made again would be as old.
unkept "${share_tip}"
remade "ends 1" "${share_tip}" "${again}" "${cure}" \
  "a tip made again that lacks its pass and the tests is told of the tests"
said=$(bash "${gate}" --remade "${share_tip}" "${again}" 2>&1) || true
if [[ ${said} == *"Build the checks a merge waits for at the tip made again"* ]]; then
  echo "FAIL and isn't told to build the checks at the tip made again: ${said}" >&2
  failed=1
fi
# A tip made again that is no line of merges names no head to build
# them at, and isn't the tip that passed made again: it is told so,
# and to make the train again, not to build the tests at itself.
tree=$(git rev-parse "${again}^{tree}")
odd=$(git commit-tree "${tree}" -p "${onward}" -p "${apart}" -m "a head from elsewhere")
pass "${share_tip}"
remade "ends 1" "${share_tip}" "${odd}" \
  "So ${odd:0:12} isn't ${share_tip:0:12} made again, and names no head to build them at" \
  "a tip made again that is no line of merges is told it isn't the passed tip made again"
said=$(bash "${gate}" --remade "${share_tip}" "${odd}" 2>&1) || true
if [[ ${said} == *"mycelium/${odd} checks"* || ${said} == *"once they pass there"* ]]; then
  echo "FAIL and isn't told to build the tests at itself: ${said}" >&2
  failed=1
fi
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
# Nor has a git that fails as the tip's line of merges is read said
# that the tip is no such line: the gate judges nothing, where it
# once refused the tip and named it as the commit to build at.
# The git here fails where it is asked what FAIL_AT names, and, where
# FAIL_ONTO is set, only of that commit.
cat > "${work}/failing-git/git" << EOF_GIT
#!${BASH}
if [[ " \$* " == *" \${FAIL_AT:-merge-tree} "* ]] &&
  [[ -z \${FAIL_ONTO:-} || " \$* " == *" \${FAIL_ONTO} "* ]]; then
  echo "fatal: the objects can't be written" >&2
  exit 128
fi
exec "${real_git}" "\$@"
EOF_GIT
unkept "${share}"
pass "${share_tip}"
PATH="${work}/failing-git:${PATH}" expect "ends 4" "${share_tip}" \
  "git couldn't read the line of merges ${share_tip:0:12} is" \
  "a git that fails reading a tip's line of merges is no yes and no refusal"
PATH="${work}/failing-git:${PATH}" expect "ends 4" "${share_tip}" \
  "fatal: the objects can't be written" \
  "and what git said as it failed is there to be read"
# Wherever in the reading it fails: listing the merges, naming one's
# parents, naming the tree one holds, or saying what main and a head
# share.
for asked in "rev-list --first-parent --reverse ${main}..${share_tip}" \
  "rev-list --parents -n 1 ${share_tip}" "rev-parse ${share_tip}^{tree}" \
  "merge-base ${main} ${share}"; do
  FAIL_AT=${asked} PATH="${work}/failing-git:${PATH}" expect "ends 4" "${share_tip}" \
    "git couldn't read the line of merges ${share_tip:0:12} is" \
    "a git that fails asked ${asked%% [0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f]*} of a tip's line is no refusal"
done
git push -q origin "${onward}:main"
pass "${other_tip}"
other_again=$(laid "${onward}" "${other}")
# A check kept at the tip that passed only as built from a flake in a
# folder carries to no tip made again, the one landing where nothing
# is built at the commit that lands.
pass "${other_tip}" counts-only-fall
beside_record "${other_tip}" x86_64-linux.counts-only-fall
remade "ends 3" "${other_tip}" "${other_again}" \
  "says these passed at ${other_tip:0:12}: checks.x86_64-linux.counts-only-fall" \
  "a check kept from a flake in a folder carries to no tip made again"
pass "${other_tip}"
# Whichever line it fails on: the tip that passed, laid onto the main
# it was made on, or the tip made again on main as it is.
for onto in "${main}" "${onward}"; do
  code=0
  said=$(PATH="${work}/failing-git:${PATH}" FAIL_ONTO=${onto} bash "${gate}" --remade \
    "${other_tip}" "${other_again}" 2>&1) || code=$?
  if ((code != 4)) || [[ ${said} != *"git couldn't read the line of merges"* ]]; then
    echo "FAIL a git that fails reading a line onto ${onto:0:12}, of a tip made" \
      "again, is no refusal: it ends ${code}, saying: ${said}" >&2
    failed=1
  fi
done

# A checkout cut short of its history can't say what two commits
# share, so the gate judges nothing in one, and says that asked
# again as it is the answer is the same: the train, which answers a
# gate that judged nothing by naming the tip to land again, then
# says nothing against it. Main is a commit past the one the head
# was cut from, so the cut leaves out what the two share, and a gate
# that judged here would read the tip as no line of merges.
git push -q origin "${again}:refs/heads/tip"
git clone -q --depth 1 "file://${work}/origin.git" "${work}/short"
into "${work}/short"
pass "${again}"
expect "ends 4" "${again}" "this checkout holds only part of the history" \
  "a checkout cut short of its history judges nothing"
expect "ends 4" "${again}" "Asked again as it is, the gate says the same" \
  "and says that asked again as it is the answer is the same"
# Nor does it say whether a main that landed has its checks, which
# asks which commit holds which.
code=0
said=$(bash "${gate}" --after "${onward}" 2>&1) || code=$?
if ((code != 4)) || [[ ${said} != *"can't say here what two commits share"* ]]; then
  echo "FAIL a checkout cut short of its history says nothing of a main that" \
    "landed either: it ends ${code}, saying: ${said}" >&2
  failed=1
fi
into "${work}/tree"
git push -q -f origin "${main}:main"

# Asked only what tests a tip owes, before anything is built at it,
# as making a train asks: until 9 December 2026 the tests were first
# said as a tip landed, once its checks had been built, and no build
# at a tip answers them. What the gate said is left in `said`.
owed() {
  local meant=$1 sha=$2 words=$3 why=$4 code=0
  said=$(bash "${gate}" --owes "${sha}" 2>&1) || code=$?
  local did="owes none"
  ((code == 0)) || did="ends ${code}"
  if [[ ${did} != "${meant}" || ${said} != *"${words}"* ]]; then
    echo "FAIL ${why}: it ${did}, saying: ${said}" >&2
    failed=1
  fi
}
none="owes no tests ${kept_said} lacks"
# A tip that changes nothing under src/share owes none, with no check
# kept at it, and that is no yes: asked whether it merges, the same
# tip is refused for the checks it lacks.
unkept "${other_tip}" "${other}"
owed "owes none" "${other_tip}" "${none}" \
  "a tip that changes nothing under src/share owes no tests, nothing built at it"
if [[ ${said} == *"holds main"* || ${said} != *"That is no yes to a merge"* ]]; then
  echo "FAIL and its end says it is no yes, in none of a yes's words: ${said}" >&2
  failed=1
fi
expect refuses "${other_tip}" "nothing kept in" \
  "and the same tip, asked whether it merges, is refused for its checks"
# One whose head changes src/share is told the head and the one
# command, and to make the train again, never to land a tip or to
# build at one.
unkept "${share_tip}" "${share}"
owed "ends 1" "${share_tip}" \
  "nix-offload there github:Jitsusama/mycelium/${share} checks.x86_64-linux.${suite}" \
  "a tip whose head changes src/share is told the command that builds the tests at the head"
if [[ ${said} != *"once the tests pass, make the train again"* ||
  ${said} == *"land ${share_tip} again"* ]]; then
  echo "FAIL and it is told to make the train again, not to land a tip" \
    "nothing was built at: ${said}" >&2
  failed=1
fi
# Kept at the head, it owes none, though no check is kept at the tip.
tested "${share}"
owed "owes none" "${share_tip}" "${none}" \
  "a tip whose head's tests are kept owes none, nothing built at the tip"
# The counts aren't read: a tip that raises a list is refused as it
# lands, as any head is, and owes no tests.
lister=$(head_that lister writes nix/long-files-waiting.txt src/long.rs)
lister_tip=$(laid "${main}" "${lister}")
pass "${lister_tip}"
expect refuses "${lister_tip}" "raises a list that only shrinks" \
  "a tip that raises a list doesn't merge"
owed "owes none" "${lister_tip}" "no count and no check was read" \
  "and asked only what tests it owes, it owes none, its counts unread"
# A main that moved since the tip was made refuses nothing here: the
# tip is read against the main it was made on, and whether it holds
# main is asked as it lands.
git push -q origin "${onward}:main"
unkept "${share}"
owed "ends 1" "${share_tip}" \
  "nix-offload there github:Jitsusama/mycelium/${share} checks.x86_64-linux.${suite}" \
  "a tip main moved under since it was made is still told the tests its head owes"
if [[ ${said} == *"doesn't hold main"* ]]; then
  echo "FAIL and isn't refused for the main that moved: ${said}" >&2
  failed=1
fi
tested "${share}"
owed "owes none" "${share_tip}" "read against main at ${main:0:12}" \
  "and owes none once they are kept, read against the main it was made on"
# A commit on no main of main's own line has no main to be read
# against, and is refused.
tree=$(git rev-parse "${share}^{tree}")
lone=$(git commit-tree "${tree}" -m "a commit on no main")
owed "ends 1" "${lone}" "is made on no main of main's own line" \
  "a commit on no main of main's line is refused, asked what tests it owes"
git push -q -f origin "${main}:main"
# Asked one way only: beside another question, or of a commit not
# named whole, it asks nothing.
asks_nothing() {
  local code=0
  said=$(bash "${gate}" "$@" 2>&1) || code=$?
  if ((code != 1)) || [[ ${said} != *"merge-gate.sh --owes SHA"* ]]; then
    echo "FAIL the gate asked $* asks nothing and says how to ask: it ends" \
      "${code}, saying: ${said}" >&2
    failed=1
  fi
}
asks_nothing --owes --after "${share_tip}"
asks_nothing --after --owes "${share_tip}"
asks_nothing --owes "${share_tip:0:12}"
asks_nothing --owes
asks_nothing --remade "${share_tip}" --owes "${share_tip}"

finish
