#!/usr/bin/env bash
# The merge gate's cases for a head that only takes back one merge of
# main's, in a repository of its own made here: such a head owes no
# tests where it leaves src/share as main held it before that merge
# and as main came to hold it since the remote's branch green, the
# tests having run on exactly that, and hasn't gone back from, which
# the gate proves by git's trees, and any other head that changes
# the folder pays the tests as a change does. Long because each case
# stands on mains and heads the cases before it made.
#
#   merge-gate-back-test.sh GATE COUNTS
set -euo pipefail

usage="merge-gate-back-test.sh GATE COUNTS"
gate=$(realpath "${1:?Name the gate: ${usage}}")
counts=$(realpath "${2:?Name the counts: ${usage}}")
# shellcheck source=scripts/gate-test-kit.sh
source "$(dirname "${BASH_SOURCE[0]}")/gate-test-kit.sh"
# What the gate holds to the tests, as its words say it: src/share,
# which these cases change, and since 9 December 2026 two files
# beside, which they don't.
named=$(sed -n 's/^suites_for=(\(.*\))$/\1/p' "${gate}")

git init -q --bare -b main "${work}/origin.git"
git clone -q "${work}/origin.git" "${work}/tree" 2> /dev/null
into "${work}/tree"
mkdir -p nix src/share
cp "${counts}" nix/counts.sh
echo "a ledger" > src/share/ledger.rs
echo "an exchange" > src/share/exchange.rs
echo "other code" > src/other.rs
git add nix src
first=$(commit first)
git push -q origin HEAD:main
# The remote's branch green names the main every check last passed
# at, the tests among them: the first.
git push -q origin "${first}:refs/heads/green"

suite=mycelium-tests-pass-in-dev
owed="says checks.x86_64-linux.${suite} passed at the head that brings it"
# The merge of head `$2` onto `$1` as git makes it, said as its commit.
laid() {
  local tree
  tree=$(git merge-tree --write-tree --no-messages "$1" "$2")
  git commit-tree "${tree%%$'\n'*}" -p "$1" -p "$2" -m "merge ${2:0:12}"
}
# A head off `$1` that adds a line to the file `$2`, said as its commit.
head_on() {
  git checkout -q -B head "$1"
  echo "more of ${2}" >> "$2"
  git add "$2"
  git commit -q -m "more of ${2}"
  git rev-parse HEAD
}
# The commit git makes of taking the merge `$2` back on `$1`, to its
# first parent, said as its commit.
taken_back() {
  git checkout -q -B back "$1"
  git revert --no-edit -m 1 "$2" > /dev/null
  git rev-parse HEAD
}
# Main moved to the merge of head `$2` onto `$1`, said as its commit.
lands() {
  local merge
  merge=$(laid "$1" "$2")
  git push -q -f origin "${merge}:main"
  echo "${merge}"
}
# The tests kept as passed at `$1`, beside whatever else is kept there.
tests_kept() {
  printf '{"check":"checks.x86_64-linux.%s","dir":null}\n' "${suite}" \
    >> "${MERGE_GATE_PASSED}/$1"
}
# What the gate says of `$1`, left in `said`, and how it ends, in `code`.
ask() {
  code=0
  said=$(bash "${gate}" "$1" 2>&1) || code=$?
}

# Main gains a merge that changes src/share, and a head takes it back.
share=$(head_on "${first}" src/share/ledger.rs)
broke=$(lands "${first}" "${share}")
back=$(taken_back "${broke}" "${broke}")
back_tip=$(laid "${broke}" "${back}")
pass "${back_tip}"
if git diff --quiet "${broke}" "${back_tip}" -- src/share ||
  ! git diff --quiet "${first}" "${back_tip}" -- src/share; then
  echo "FAIL the tip of the cases below puts src/share back as main held it" >&2
  failed=1
fi
# It owes no tests: it only takes back one merge of main's, and leaves
# src/share as main held it before that merge.
yes="holds main and every check a merge waits for passed there"
expect merges "${back_tip}" "${yes}" \
  "a head that only takes back one merge of main's owes no tests"
words="${back:0:12} only takes back ${broke:0:12}, a merge on main's own line, and"
words+=" leaves ${named} as main held it before that, at ${first:0:12}"
expect merges "${back_tip}" "${words}" \
  "and the gate says which merge it takes back and what main held before"
expect merges "${back_tip}" "which is as green holds it, at ${first:0:12}" \
  "and that green holds the same"
# The checks every merge waits for are owed at its tip as at any.
rm -f "${MERGE_GATE_PASSED}/${back_tip}"
expect refuses "${back_tip}" "says these passed at ${back_tip:0:12}" \
  "a tip that takes a merge back still owes the checks every merge waits for"
pass "${back_tip}"
# Made again on a main that moved elsewhere, it merges on its pass.
moved=$(head_on "${broke}" src/other.rs)
onward=$(lands "${broke}" "${moved}")
again=$(laid "${onward}" "${back}")
code=0
said=$(bash "${gate}" --remade "${back_tip}" "${again}" 2>&1) || code=$?
if ((code != 0)) || [[ ${said} != *"made again there"* ]]; then
  echo "FAIL a way back made again on a main that moved elsewhere merges on" \
    "its pass: it ends ${code}, saying: ${said}" >&2
  failed=1
fi
git push -q -f origin "${broke}:main"

# A head that takes the merge back and changes more in the same commit
# is no such head: its tree isn't the one git makes of taking it back.
git checkout -q -B more "${back}"
echo "and more" >> src/other.rs
git add src/other.rs
git commit -q --amend --no-edit
more=$(git rev-parse HEAD)
more_tip=$(laid "${broke}" "${more}")
pass "${more_tip}"
expect refuses "${more_tip}" "${owed}, ${more:0:12}" \
  "a head that takes a merge back and changes more owes the tests"
expect refuses "${more_tip}" \
  "${more:0:12} says it takes back ${broke:0:12}, and holds other than git makes" \
  "and is told that it holds other than the taking back"
# Nor is one that sits on a commit of its own: the head is more than
# the one commit.
under=$(head_on "${broke}" src/other.rs)
over=$(taken_back "${under}" "${broke}")
over_tip=$(laid "${broke}" "${over}")
pass "${over_tip}"
expect refuses "${over_tip}" "${owed}, ${over:0:12}" \
  "a taking back that sits on a commit of its head's own owes the tests"
expect refuses "${over_tip}" \
  "${over:0:12} says it takes back ${broke:0:12}, and isn't one commit on a commit" \
  "and is told that it isn't one commit on what main holds"
# Nor a merge that holds the same tree, whatever its message says.
tree=$(git rev-parse "${back}^{tree}")
words=$(git log -1 --format=%B "${back}")
joined=$(git commit-tree "${tree}" -p "${broke}" -p "${first}" -m "${words}")
joined_tip=$(laid "${broke}" "${joined}")
pass "${joined_tip}"
expect refuses "${joined_tip}" "${owed}, ${joined:0:12}" \
  "a merge that holds what a taking back would, and says it is one, owes the tests"
expect refuses "${joined_tip}" \
  "${joined:0:12} says it takes back ${broke:0:12}, and isn't one commit on a commit" \
  "and is told that it isn't one commit"
# Nor one that takes back a commit that is no merge on main's own
# line: the head's own commit, which main holds under a merge.
git checkout -q -B inner "${broke}"
git revert --no-edit "${share}" > /dev/null
inner=$(git rev-parse HEAD)
inner_tip=$(laid "${broke}" "${inner}")
pass "${inner_tip}"
expect refuses "${inner_tip}" "${owed}, ${inner:0:12}" \
  "a head that takes back a commit under a merge of main's owes the tests"
expect refuses "${inner_tip}" \
  "${inner:0:12} says it takes back ${share:0:12}, which is no merge of two on main's" \
  "and is told that what it names is no merge of two on main's own line"
# Nor a commit on main's own line that is no merge.
git checkout -q -B straight "${broke}"
echo "straight onto main" >> src/share/exchange.rs
git add src/share/exchange.rs
straight=$(commit "straight onto main")
git push -q -f origin "${straight}:main"
git revert --no-edit "${straight}" > /dev/null
unstraight=$(git rev-parse HEAD)
unstraight_tip=$(laid "${straight}" "${unstraight}")
pass "${unstraight_tip}"
expect refuses "${unstraight_tip}" "${owed}, ${unstraight:0:12}" \
  "a head that takes back a commit of main's line that is no merge owes the tests"
expect refuses "${unstraight_tip}" \
  "${unstraight:0:12} says it takes back ${straight:0:12}, which is no merge of two" \
  "and is told that what it names is no merge of two"
git push -q -f origin "${broke}:main"

# Where a later merge changed src/share before the taking back was
# cut, it doesn't leave what main held before the merge taken back:
# it isn't plain, and pays the tests.
later=$(head_on "${broke}" src/share/exchange.rs)
since=$(lands "${broke}" "${later}")
mixed=$(taken_back "${since}" "${broke}")
mixed_tip=$(laid "${since}" "${mixed}")
pass "${mixed_tip}"
expect refuses "${mixed_tip}" "${owed}, ${mixed:0:12}" \
  "a taking back cut after a later merge changed src/share owes the tests"
changed="yet ${named} has changed since ${broke:0:12} landed, so taking it back"
changed+=" doesn't leave what main held before it, at ${first:0:12}"
expect refuses "${mixed_tip}" "${mixed:0:12} says it takes back ${broke:0:12}, ${changed}" \
  "and is told that src/share has changed since the merge it takes back"
# The same where main changed the folder after the taking back was
# cut: the head holds what main held, and its merge doesn't.
late_tip=$(laid "${since}" "${back}")
pass "${late_tip}"
expect refuses "${late_tip}" "${owed}, ${back:0:12}" \
  "a taking back that main changed src/share under owes the tests"
expect refuses "${late_tip}" "${back:0:12} says it takes back ${broke:0:12}, ${changed}" \
  "and is told the same"
# And where the merge holds what main held and the head doesn't: main
# took the later merge back itself, so the two join as main once was,
# and the head alone is still a tree main never held there.
undone=$(taken_back "${since}" "${since}")
git push -q -f origin "${undone}:main"
joined_tip=$(laid "${undone}" "${mixed}")
pass "${joined_tip}"
if ! git diff --quiet "${first}" "${joined_tip}" -- src/share; then
  echo "FAIL the merge of the case below holds src/share as main first held it" >&2
  failed=1
fi
expect refuses "${joined_tip}" "${owed}, ${mixed:0:12}" \
  "a taking back whose head holds a src/share main never held owes the tests"
expect refuses "${joined_tip}" "${mixed:0:12} says it takes back ${broke:0:12}, ${changed}" \
  "and is told the same again"
git push -q -f origin "${broke}:main"

# A taking back git can't make cleanly, its marks left in the tree,
# is no such head either, though the folder is as main held it.
both=$(head_on "${first}" src/share/ledger.rs)
git checkout -q -B head "${both}"
echo "a line of the head's" > src/other.rs
git add src/other.rs
both=$(commit "and other code")
git push -q -f origin "${first}:main"
wide=$(lands "${first}" "${both}")
git checkout -q -B rewrite "${wide}"
echo "main's own line" > src/other.rs
git add src/other.rs
rewrite=$(commit "main rewrites other code")
rewritten=$(lands "${wide}" "${rewrite}")
tree=$(git merge-tree --write-tree --no-messages --merge-base="${wide}" \
  "${rewritten}" "${first}") || true
words="This reverts commit ${wide}, reversing changes made to ${first}."
marked=$(git commit-tree "${tree%%$'\n'*}" -p "${rewritten}" -m "${words}")
marked_tip=$(laid "${rewritten}" "${marked}")
pass "${marked_tip}"
if ! git diff --quiet "${first}" "${marked_tip}" -- src/share; then
  echo "FAIL the tip of the case below holds src/share as main first held it" >&2
  failed=1
fi
expect refuses "${marked_tip}" "${owed}, ${marked:0:12}" \
  "a taking back that holds the marks of its clash owes the tests"
expect refuses "${marked_tip}" \
  "${marked:0:12} says it takes back ${wide:0:12}, and holds other than git makes" \
  "and is told that it holds other than the taking back"
git push -q -f origin "${broke}:main"

# Tests kept at a head that isn't one are its answer as before, and of
# two heads only the one that owes them is named.
second=$(head_on "${broke}" src/share/exchange.rs)
two_tip=$(laid "${back_tip}" "${second}")
pass "${two_tip}"
ask "${two_tip}"
if ((code != 1)) || [[ ${said} != *"${owed}, ${second:0:12}:"* ]]; then
  echo "FAIL of a taking back and a change to src/share, the change alone" \
    "owes the tests: it ends ${code}, saying: ${said}" >&2
  failed=1
fi
tests_kept "${second}"
expect merges "${two_tip}" "${yes}" \
  "and with the tests kept at the change it merges"

# A git that fails making the taking back has said neither that the
# head is one nor that it isn't, so the gate judges nothing.
real_git=$(command -v git)
mkdir "${work}/failing-git"
cat > "${work}/failing-git/git" << EOF_GIT
#!${BASH}
if [[ " \$* " == *" --merge-base=${broke} "* ]]; then
  echo "fatal: the objects can't be written" >&2
  exit 128
fi
exec "${real_git}" "\$@"
EOF_GIT
chmod +x "${work}/failing-git/git"
PATH="${work}/failing-git:${PATH}" expect "ends 4" "${back_tip}" \
  "git couldn't make the taking back of ${broke:0:12} on ${broke:0:12}" \
  "a git that fails making the taking back is no yes and no refusal"

# What a taking back goes back to is what green holds, the one main
# the tests are known to have passed at: a commit on main's own line
# need never have been a main, nor tested. Taking back the merge that
# took a break back lays the break on main again, and owes the tests.
undo=$(lands "${broke}" "${back}")
forth=$(taken_back "${undo}" "${undo}")
forth_tip=$(laid "${undo}" "${forth}")
pass "${forth_tip}"
if ! git diff --quiet "${broke}" "${forth_tip}" -- src/share; then
  echo "FAIL the tip of the case below holds src/share as the break left it" >&2
  failed=1
fi
expect refuses "${forth_tip}" "${owed}, ${forth:0:12}" \
  "a head that takes back a taking back, laying the break again, owes the tests"
# It is told the tests aren't kept on what it leaves, where they
# aren't, and where they are that main has gone back from it.
came_to="yet that leaves ${named} as main came to hold it at"
unkept="and nothing kept in ${kept_said} says the tests passed on exactly"
unkept+=" that, at a commit of main's line that holds it so or at a head one of"
unkept+=" them laid that holds the same, since green, at"
expect refuses "${forth_tip}" \
  "${forth:0:12} says it takes back ${undo:0:12}, ${came_to} ${broke:0:12}, ${unkept} ${first:0:12}" \
  "and is told the tests aren't kept on what it leaves"
tests_kept "${share}"
other="yet that leaves ${named} as main held it only where it has gone back from"
other+=" since, last at"
expect refuses "${forth_tip}" \
  "${forth:0:12} says it takes back ${undo:0:12}, ${other} ${broke:0:12}" \
  "and is told that main has gone back from what it leaves"
# As does taking back to an inner merge of a train, which nothing was
# built at: two heads, the second undoing the first, land owing no
# tests, their tip holding what main held, and the merge of the first
# is on main's own line from then on.
git push -q -f origin "${first}:main"
one=$(head_on "${first}" src/share/ledger.rs)
git revert --no-edit "${one}" > /dev/null
two=$(git rev-parse HEAD)
inner=$(laid "${first}" "${one}")
outer=$(laid "${inner}" "${two}")
pass "${outer}"
expect merges "${outer}" "${yes}" \
  "a train whose second head undoes its first owes no tests"
git push -q -f origin "${outer}:main"
onto=$(taken_back "${outer}" "${outer}")
onto_tip=$(laid "${outer}" "${onto}")
pass "${onto_tip}"
if ! git diff --quiet "${inner}" "${onto_tip}" -- src/share; then
  echo "FAIL the tip of the case below holds src/share as the inner merge did" >&2
  failed=1
fi
expect refuses "${onto_tip}" "${owed}, ${onto:0:12}" \
  "a head that takes back to an inner merge of a train owes the tests"
expect refuses "${onto_tip}" \
  "${onto:0:12} says it takes back ${outer:0:12}, ${came_to} ${inner:0:12}, ${unkept} ${first:0:12}" \
  "and is told nothing ran the tests on it"
tests_kept "${one}"
expect refuses "${onto_tip}" \
  "${onto:0:12} says it takes back ${outer:0:12}, ${other} ${inner:0:12}" \
  "and with the tests kept at its first head, that main has gone back from it"
# A second taking back to green's own folder, after the break was
# laid again with its tests, is as plain as the first: every check
# passed at green, whatever main did since.
git push -q -f origin "${undo}:main"
again=$(head_on "${undo}" src/share/ledger.rs)
tests_kept "${again}"
anew=$(lands "${undo}" "${again}")
if ! git diff --quiet "${broke}" "${anew}" -- src/share; then
  echo "FAIL the main of the case below holds src/share as the break did" >&2
  failed=1
fi
twice=$(taken_back "${anew}" "${anew}")
twice_tip=$(laid "${anew}" "${twice}")
pass "${twice_tip}"
expect merges "${twice_tip}" "which is as green holds it, at ${first:0:12}" \
  "a second taking back to green's own folder owes no tests"
git push -q -f origin "${broke}:main"
# Nor is there a way back where green is no commit of main's own
# line, or the remote names no such branch.
git push -q -f origin "${share}:refs/heads/green"
expect refuses "${back_tip}" \
  "${back:0:12} says it takes back ${broke:0:12}, yet green, at ${share:0:12}, isn't on main's" \
  "a taking back where green isn't on main's own line owes the tests"
git push -q origin :refs/heads/green
expect refuses "${back_tip}" \
  "${back:0:12} says it takes back ${broke:0:12}, yet origin names no branch green" \
  "a taking back where the remote names no green owes the tests"
# Green is seldom the main before the merge taken back: where other
# code landed between, a taking back is plain as long as the folder
# is as green holds it, green being found on main's own line.
git push -q -f origin "${first}:main"
calm=$(head_on "${first}" src/other.rs)
passed_at=$(lands "${first}" "${calm}")
calmer=$(head_on "${passed_at}" src/other.rs)
ahead=$(lands "${passed_at}" "${calmer}")
breaks=$(head_on "${ahead}" src/share/ledger.rs)
red=$(lands "${ahead}" "${breaks}")
mend=$(taken_back "${red}" "${red}")
mend_tip=$(laid "${red}" "${mend}")
pass "${mend_tip}"
git push -q origin "${passed_at}:refs/heads/green"
expect merges "${mend_tip}" "which is as green holds it, at ${passed_at:0:12}" \
  "a taking back to what a green two mains before it holds owes no tests"
# A branch whose name only ends in green's isn't green, though git
# lists it for the asking: with green it isn't read, and alone it
# stands in for none.
git push -q origin "${red}:refs/heads/a/refs/heads/green"
expect merges "${mend_tip}" "which is as green holds it, at ${passed_at:0:12}" \
  "a branch whose name ends in green's isn't read for green"
git push -q origin :refs/heads/green
git push -q -f origin "${passed_at}:refs/heads/a/refs/heads/green"
expect refuses "${mend_tip}" \
  "${mend:0:12} says it takes back ${red:0:12}, yet origin names no branch green" \
  "nor does it stand in where the remote names no green"
git push -q origin :refs/heads/a/refs/heads/green
# A green main holds only under a merge is off main's own line, though
# the folder there is as the taking back leaves it.
git push -q origin "${calmer}:refs/heads/green"
if ! git diff --quiet "${calmer}" "${mend_tip}" -- src/share; then
  echo "FAIL the green of the case below holds src/share as the tip does" >&2
  failed=1
fi
expect refuses "${mend_tip}" \
  "${mend:0:12} says it takes back ${red:0:12}, yet green, at ${calmer:0:12}, isn't on main's" \
  "a green main holds only under a merge is off main's own line"
git push -q -f origin "${broke}:main"
git push -q -f origin "${first}:refs/heads/green"

# Green trails main, and a change there since green shuts no way
# back: a taking back may leave the folder as main came to hold it
# on its own line since green, where a head brought exactly that for
# the tests to run on, and main hasn't gone back from it.
git push -q -f origin "${first}:main"
whole=$(head_on "${first}" src/share/exchange.rs)
stands=$(lands "${first}" "${whole}")
harm=$(head_on "${stands}" src/share/ledger.rs)
hurt=$(lands "${stands}" "${harm}")
heal=$(taken_back "${hurt}" "${hurt}")
heal_tip=$(laid "${hurt}" "${heal}")
pass "${heal_tip}"
expect refuses "${heal_tip}" \
  "${heal:0:12} says it takes back ${hurt:0:12}, ${came_to} ${stands:0:12}, ${unkept} ${first:0:12}" \
  "a taking back to a folder a head brought whole, the tests kept nowhere, owes them"
tests_kept "${whole}"
came="which is as main came to hold it at"
kept_at="where the tests are kept as passed on exactly that, at"
unleft="and hasn't gone back from since green, at"
expect merges "${heal_tip}" \
  "${came} ${stands:0:12}, ${kept_at} ${whole:0:12}, ${unleft} ${first:0:12}" \
  "a taking back to a folder a head brought whole since green owes no tests"
# What main went back from isn't laid again as a way back: the break,
# once taken back, comes again only with its tests.
tests_kept "${harm}"
healed=$(lands "${hurt}" "${heal}")
relapse=$(taken_back "${healed}" "${healed}")
relapse_tip=$(laid "${healed}" "${relapse}")
pass "${relapse_tip}"
expect refuses "${relapse_tip}" "${owed}, ${relapse:0:12}" \
  "a taking back of a taking back since green owes the tests"
expect refuses "${relapse_tip}" \
  "${relapse:0:12} says it takes back ${healed:0:12}, ${other} ${hurt:0:12}" \
  "and is told where main last came to what it went back from"
expect refuses "${relapse_tip}" "${other} ${hurt:0:12}, and what main went back from" \
  "and of no commit that took it back, main having come again to what it held"
# A taking back is asked no tests, so the folder it leaves counts by
# what it went back to: a second in a row rests on the tests kept
# before the first, main not having gone back from that between.
onward=$(head_on "${healed}" src/share/exchange.rs)
further=$(lands "${healed}" "${onward}")
retreat=$(taken_back "${further}" "${further}")
retreat_tip=$(laid "${further}" "${retreat}")
pass "${retreat_tip}"
expect merges "${retreat_tip}" \
  "${came} ${healed:0:12}, ${kept_at} ${whole:0:12}, ${unleft} ${first:0:12}" \
  "a second taking back in a row rests on the tests kept before the first"
# And by nothing where that lies under green, unless the taking back
# paid the tests itself, as any head may.
git push -q -f origin "${hurt}:refs/heads/green"
expect refuses "${retreat_tip}" \
  "${retreat:0:12} says it takes back ${further:0:12}, ${came_to} ${healed:0:12}, ${unkept} ${hurt:0:12}" \
  "a taking back to what an earlier taking back left, under green, owes the tests"
tests_kept "${heal}"
expect merges "${retreat_tip}" \
  "${came} ${healed:0:12}, ${kept_at} ${heal:0:12}, ${unleft} ${hurt:0:12}" \
  "a taking back to what a taking back that paid its tests left owes none"
git push -q -f origin "${first}:refs/heads/green"
git push -q -f origin "${healed}:main"
# Laid again with its tests, the folder counts from there.
mended=$(head_on "${healed}" src/share/ledger.rs)
relaid=$(lands "${healed}" "${mended}")
if ! git diff --quiet "${hurt}" "${relaid}" -- src/share; then
  echo "FAIL the main of the case below holds src/share as the break did" >&2
  failed=1
fi
# Not what it was laid over, though: main left that for a folder it
# held before, and the newest time main came to a folder is the one
# that says whether it stands.
swing=$(taken_back "${relaid}" "${relaid}")
swing_tip=$(laid "${relaid}" "${swing}")
pass "${swing_tip}"
expect refuses "${swing_tip}" \
  "${swing:0:12} says it takes back ${relaid:0:12}, ${other} ${healed:0:12}" \
  "a taking back to a folder main last left for one it held before owes the tests"
quiet=$(head_on "${relaid}" src/other.rs)
still=$(lands "${relaid}" "${quiet}")
worse=$(head_on "${still}" src/share/exchange.rs)
worst=$(lands "${still}" "${worse}")
remedy=$(taken_back "${worst}" "${worst}")
remedy_tip=$(laid "${worst}" "${remedy}")
pass "${remedy_tip}"
# The tests kept before main went back from it don't answer for it
# laid again; those kept at a head laid since, which holds it the
# same, do.
expect refuses "${remedy_tip}" \
  "${remedy:0:12} says it takes back ${worst:0:12}, ${came_to} ${relaid:0:12}, ${unkept} ${first:0:12}" \
  "a folder laid again rests on no tests kept before main went back from it"
tests_kept "${quiet}"
expect merges "${remedy_tip}" \
  "${came} ${relaid:0:12}, ${kept_at} ${quiet:0:12}, ${unleft} ${first:0:12}" \
  "a taking back to a folder laid again after main went back from it owes no tests"
# A third taking back in a row to one folder still rests on the
# tests kept before the first: main came back to it each time, and
# the record is dropped only where main went back between two
# comings, not at the coming itself.
git push -q -f origin "${first}:main"
seat=$(head_on "${first}" src/share/exchange.rs)
tests_kept "${seat}"
rung=$(lands "${first}" "${seat}")
for file in src/share/ledger.rs src/share/exchange.rs; do
  tried=$(head_on "${rung}" "${file}")
  rung=$(lands "${rung}" "${tried}")
  untried=$(taken_back "${rung}" "${rung}")
  rung=$(lands "${rung}" "${untried}")
done
tried=$(head_on "${rung}" src/share/third.rs)
third=$(lands "${rung}" "${tried}")
thrice=$(taken_back "${third}" "${third}")
thrice_tip=$(laid "${third}" "${thrice}")
pass "${thrice_tip}"
expect merges "${thrice_tip}" \
  "${came} ${rung:0:12}, ${kept_at} ${seat:0:12}, ${unleft} ${first:0:12}" \
  "a third taking back in a row rests on the tests kept before the first"
# A break taken back with another change there left standing leaves
# a folder main never held, and that taking back pays its tests: a
# later change taken back from it is a way back to what it left.
git push -q -f origin "${first}:main"
crack=$(head_on "${first}" src/share/ledger.rs)
cracked=$(lands "${first}" "${crack}")
atop=$(head_on "${cracked}" src/share/exchange.rs)
tests_kept "${atop}"
both=$(lands "${cracked}" "${atop}")
apart=$(taken_back "${both}" "${cracked}")
tests_kept "${apart}"
alone=$(lands "${both}" "${apart}")
# Taking that taking back away is no way back, though: main went
# back from the folder the break and the other change made, to one
# it never held, and the break comes again only with its tests.
recrack=$(taken_back "${alone}" "${alone}")
recrack_tip=$(laid "${alone}" "${recrack}")
pass "${recrack_tip}"
if ! git diff --quiet "${both}" "${recrack_tip}" -- src/share; then
  echo "FAIL the tip of the case below holds src/share as the break and the other did" >&2
  failed=1
fi
expect refuses "${recrack_tip}" "${owed}, ${recrack:0:12}" \
  "a taking back of a break's taking back, another change left standing, owes the tests"
expect refuses "${recrack_tip}" \
  "${recrack:0:12} says it takes back ${alone:0:12}, ${other} ${both:0:12}" \
  "and is told that main has gone back from what it leaves"
expect refuses "${recrack_tip}" \
  "last at ${both:0:12}, by ${apart:0:12}, a taking back ${alone:0:12} brought, and what" \
  "and by which commit"
# A git that fails saying what a commit of the line brought, or
# whether main held what that takes back, has said nothing of
# whether main went back, so the gate judges nothing.
cat > "${work}/failing-git/git" << EOF_GIT
#!${BASH}
if [[ " \$* " == *" log -1 --no-show-signature --format=%B ${apart} "* ]]; then
  echo "fatal: the objects can't be read" >&2
  exit 128
fi
exec "${real_git}" "\$@"
EOF_GIT
PATH="${work}/failing-git:${PATH}" expect "ends 4" "${recrack_tip}" \
  "git couldn't read what ${apart:0:12} says, which ${alone:0:12} brought onto ${both:0:12}" \
  "a git that fails reading what a commit brought says is no yes and no refusal"
cat > "${work}/failing-git/git" << EOF_GIT
#!${BASH}
if [[ " \$* " == *" rev-list "*"${both}..${alone} "* ]]; then
  echo "fatal: the objects can't be read" >&2
  exit 128
fi
exec "${real_git}" "\$@"
EOF_GIT
PATH="${work}/failing-git:${PATH}" expect "ends 4" "${recrack_tip}" \
  "git couldn't read what ${alone:0:12} brought onto ${both:0:12}" \
  "nor one that fails listing the commits it brought"
cat > "${work}/failing-git/git" << EOF_GIT
#!${BASH}
if [[ " \$* " == *" rev-parse --verify --quiet ${cracked}^{commit} "* ]]; then
  echo "fatal: the objects can't be read" >&2
  exit 128
fi
exec "${real_git}" "\$@"
EOF_GIT
PATH="${work}/failing-git:${PATH}" expect "ends 4" "${recrack_tip}" \
  "git couldn't say what commit ${cracked:0:12} names, which" \
  "nor one that fails saying what commit a taking back names"
# What git said as it failed is heard above the gate's answer,
# though the gate keeps git's words of a name that is no commit to
# itself: once, and above the gate's own words, which point there.
PATH="${work}/failing-git:${PATH}" expect "ends 4" "${recrack_tip}" \
  "fatal: the objects can't be read" \
  "and what git said as it failed is heard above the gate's answer"
PATH="${work}/failing-git:${PATH}" ask "${recrack_tip}"
above=${said%%merge-gate: git couldn\'t say what commit*}
if [[ ${above} == "${said}" || ${above} != *"fatal: the objects can't be read"* ||
  ${said} == *"fatal:"*"fatal:"* ]]; then
  echo "FAIL what git said as it failed isn't said once, above the gate's" \
    "words of it: it ends ${code}, saying: ${said}" >&2
  failed=1
fi
# A git that fails so the once and would answer if asked again is
# judged by its first answer and asked no second time: the words
# heard above are those of the ask that failed.
rm -f "${work}/asked"
cat > "${work}/failing-git/git" << EOF_GIT
#!${BASH}
if [[ " \$* " == *" rev-parse --verify --quiet ${cracked}^{commit} "* ]]; then
  echo asked >> "${work}/asked"
  if [[ \$(wc -l < "${work}/asked") -eq 1 ]]; then
    echo "fatal: the objects can't be read this once" >&2
    exit 128
  fi
fi
exec "${real_git}" "\$@"
EOF_GIT
PATH="${work}/failing-git:${PATH}" expect "ends 4" "${recrack_tip}" \
  "git couldn't say what commit ${cracked:0:12} names, which" \
  "nor one that fails so the once and answers when asked again"
asked=$(wc -l < "${work}/asked")
if ((asked != 1)); then
  echo "FAIL a git that failed saying what commit a name is was asked" \
    "${asked} times, not once" >&2
  failed=1
fi
rm -f "${work}/asked"
PATH="${work}/failing-git:${PATH}" expect "ends 4" "${recrack_tip}" \
  "fatal: the objects can't be read this once" \
  "and the words above it are those of the ask that failed"
# A git that warns before it names the commit is read by the name
# it gives, its warning kept from above the gate's answer as before.
cat > "${work}/failing-git/git" << EOF_GIT
#!${BASH}
if [[ " \$* " == *" rev-parse --verify --quiet ${cracked}^{commit} "* ]]; then
  echo "warning: refname '${cracked}' is ambiguous." >&2
fi
exec "${real_git}" "\$@"
EOF_GIT
PATH="${work}/failing-git:${PATH}" expect refuses "${recrack_tip}" "${owed}, ${recrack:0:12}" \
  "a git that warns before it names a commit is read by the name it gives"
PATH="${work}/failing-git:${PATH}" ask "${recrack_tip}"
if [[ ${said} == *"warning:"* ]]; then
  echo "FAIL what git warned of as it named a commit is said beside the" \
    "gate's answer: ${said}" >&2
  failed=1
fi
# A git that ends well and names no commit has said nothing the
# gate can judge by.
cat > "${work}/failing-git/git" << EOF_GIT
#!${BASH}
if [[ " \$* " == *" rev-parse --verify --quiet ${cracked}^{commit} "* ]]; then
  echo "no name at all"
  exit 0
fi
exec "${real_git}" "\$@"
EOF_GIT
PATH="${work}/failing-git:${PATH}" expect "ends 4" "${recrack_tip}" \
  "git named no commit by ${cracked:0:12}, which" \
  "nor one that ends well and names no commit"
cat > "${work}/failing-git/git" << EOF_GIT
#!${BASH}
if [[ " \$* " == *" merge-base --is-ancestor ${cracked} ${both} "* ]]; then
  echo "fatal: the objects can't be read" >&2
  exit 128
fi
exec "${real_git}" "\$@"
EOF_GIT
PATH="${work}/failing-git:${PATH}" expect "ends 4" "${recrack_tip}" \
  "git couldn't say whether ${both:0:12} holds ${cracked:0:12}" \
  "nor one that fails saying whether main held it by then"
cat > "${work}/failing-git/git" << EOF_GIT
#!${BASH}
if [[ " \$* " == *" diff-tree --quiet "*" ${apart} -- src/share "* ]]; then
  echo "fatal: the objects can't be read" >&2
  exit 128
fi
exec "${real_git}" "\$@"
EOF_GIT
PATH="${work}/failing-git:${PATH}" expect "ends 4" "${recrack_tip}" \
  "git couldn't say whether ${apart:0:12}, a taking back ${alone:0:12} brought" \
  "nor one that fails saying whether the taking back changed the folder"
fresh=$(head_on "${alone}" src/share/exchange.rs)
freshened=$(lands "${alone}" "${fresh}")
stale=$(taken_back "${freshened}" "${freshened}")
stale_tip=$(laid "${freshened}" "${stale}")
pass "${stale_tip}"
expect merges "${stale_tip}" \
  "${came} ${alone:0:12}, ${kept_at} ${apart:0:12}, ${unleft} ${first:0:12}" \
  "a taking back to what a break's taking back left, its tests paid, owes none"
# Main may come to a folder twice. Where it left the second time
# for one it held before, by no taking back, the commit that took
# the first away isn't said of the second.
git checkout -q -B head "${alone}"
git checkout -q "${both}" -- src/share
git commit -q -m "src/share as the break and the other left it"
second=$(git rev-parse HEAD)
tests_kept "${second}"
seconded=$(lands "${alone}" "${second}")
git checkout -q -B head "${seconded}"
git checkout -q "${cracked}" -- src/share
git commit -q -m "src/share as the break alone left it"
flee=$(git rev-parse HEAD)
fled=$(lands "${seconded}" "${flee}")
homing=$(taken_back "${fled}" "${fled}")
homing_tip=$(laid "${fled}" "${homing}")
pass "${homing_tip}"
expect refuses "${homing_tip}" \
  "${other} ${seconded:0:12}, and what main went back from" \
  "a folder main came to twice and left by hand is laid to no taking back before"
# A taking back elsewhere, which leaves the folder as it was, is no
# going back from it; nor is a commit a head takes back that main
# never held, as where a writer undid a slip of the head's own, or
# names one this checkout doesn't hold.
git push -q -f origin "${first}:main"
hush=$(head_on "${first}" src/other.rs)
hushed=$(lands "${first}" "${hush}")
plinth=$(head_on "${hushed}" src/share/exchange.rs)
tests_kept "${plinth}"
plinthed=$(lands "${hushed}" "${plinth}")
chip=$(head_on "${plinthed}" src/share/ledger.rs)
chipped=$(lands "${plinthed}" "${chip}")
unhush=$(taken_back "${chipped}" "${hushed}")
unhushed=$(lands "${chipped}" "${unhush}")
unchip=$(taken_back "${unhushed}" "${chipped}")
unchip_tip=$(laid "${unhushed}" "${unchip}")
pass "${unchip_tip}"
expect merges "${unchip_tip}" \
  "${came} ${plinthed:0:12}, ${kept_at} ${plinth:0:12}, ${unleft} ${first:0:12}" \
  "a taking back elsewhere on main since is no going back from the folder"
git checkout -q -B head "${plinthed}"
echo "a slip" >> src/share/ledger.rs
git add src/share/ledger.rs
slip=$(commit "a slip")
git revert --no-edit "${slip}" > /dev/null
unslip=$(git rev-parse HEAD)
commit "This reverts commit 0123456789012345678901234567890123456789." > /dev/null
echo "and what was meant" >> src/share/exchange.rs
git add src/share/exchange.rs
wobble=$(commit "what was meant")
wobbled=$(lands "${plinthed}" "${wobble}")
steady=$(taken_back "${wobbled}" "${wobbled}")
steady_tip=$(laid "${wobbled}" "${steady}")
pass "${steady_tip}"
expect merges "${steady_tip}" \
  "${came} ${plinthed:0:12}, ${kept_at} ${plinth:0:12}, ${unleft} ${first:0:12}" \
  "a head that took back a commit of its own went back from nothing of main's"
# A git that fails saying what such a taking back was made on, what
# it holds that main didn't, what it and a commit it holds changed,
# or whether that commit was made since main came to the folder,
# has said nothing of whether it is spared, so the gate judges
# nothing.
cat > "${work}/failing-git/git" << EOF_GIT
#!${BASH}
if [[ " \$* " == *" rev-parse --verify --quiet ${unslip}^1 "* ]]; then
  echo "fatal: the objects can't be read" >&2
  exit 128
fi
exec "${real_git}" "\$@"
EOF_GIT
PATH="${work}/failing-git:${PATH}" expect "ends 4" "${steady_tip}" \
  "git couldn't say what ${unslip:0:12} was made on" \
  "a git that fails saying what a taking back was made on is no yes"
cat > "${work}/failing-git/git" << EOF_GIT
#!${BASH}
if [[ " \$* " == *" diff-tree -p ${unslip} "* ]]; then
  echo "fatal: the objects can't be read" >&2
  exit 128
fi
exec "${real_git}" "\$@"
EOF_GIT
PATH="${work}/failing-git:${PATH}" expect "ends 4" "${steady_tip}" \
  "git couldn't say what the taking back ${unslip:0:12} undid changed in src/share" \
  "nor one that fails saying what the taking back undid"
cat > "${work}/failing-git/git" << EOF_GIT
#!${BASH}
if [[ " \$* " == *" diff-tree -p ${plinthed} ${slip} "* ]]; then
  echo "fatal: the objects can't be read" >&2
  exit 128
fi
exec "${real_git}" "\$@"
EOF_GIT
PATH="${work}/failing-git:${PATH}" expect "ends 4" "${steady_tip}" \
  "git couldn't say what ${slip:0:12}, which ${unslip:0:12} holds, changed in src/share" \
  "nor one that fails saying what a commit it holds changed"
cat > "${work}/failing-git/git" << EOF_GIT
#!${BASH}
if [[ " \$* " == *" patch-id "* ]]; then
  echo "fatal: no patch can be read" >&2
  exit 128
fi
exec "${real_git}" "\$@"
EOF_GIT
PATH="${work}/failing-git:${PATH}" expect "ends 4" "${steady_tip}" \
  "git couldn't say what the taking back ${unslip:0:12} undid changed in src/share" \
  "nor one that fails making its id of a patch"
cat > "${work}/failing-git/git" << EOF_GIT
#!${BASH}
if [[ " \$* " == *" patch-id --stable "* ]]; then
  echo "fatal: no patch can be read" >&2
  exit 128
fi
exec "${real_git}" "\$@"
EOF_GIT
PATH="${work}/failing-git:${PATH}" expect "ends 4" "${steady_tip}" \
  "git couldn't say what the taking back ${unslip:0:12} undid changed in src/share" \
  "nor one that fails making the id of its letters alone"
cat > "${work}/failing-git/git" << EOF_GIT
#!${BASH}
if [[ " \$* " == *" rev-list --topo-order --parents ${unslip} ^${plinthed} "* ]]; then
  echo "fatal: the objects can't be read" >&2
  exit 128
fi
exec "${real_git}" "\$@"
EOF_GIT
PATH="${work}/failing-git:${PATH}" expect "ends 4" "${steady_tip}" \
  "git couldn't list what ${unslip:0:12} holds that ${plinthed:0:12} doesn't" \
  "nor one that fails listing what the taking back holds that main didn't"
# Nor has one that fails taking the commit found out of the folder
# as the taking back's parent holds it: listing the folder as the
# commit found holds it, or as the commit it was made on does,
# keeping either alone, the taking out itself.
cat > "${work}/failing-git/git" << EOF_GIT
#!${BASH}
if [[ " \$* " == *" ls-tree -r -z --full-name ${slip} -- src/share "* ]]; then
  echo "fatal: the objects can't be read" >&2
  exit 128
fi
exec "${real_git}" "\$@"
EOF_GIT
PATH="${work}/failing-git:${PATH}" expect "ends 4" "${steady_tip}" \
  "git couldn't lay out what ${slip:0:12} changed in src/share" \
  "nor one that fails listing the folder as the commit found holds it"
cat > "${work}/failing-git/git" << EOF_GIT
#!${BASH}
if [[ " \$* " == *" ls-tree -r -z --full-name ${plinthed} -- src/share "* ]]; then
  echo "fatal: the objects can't be read" >&2
  exit 128
fi
exec "${real_git}" "\$@"
EOF_GIT
PATH="${work}/failing-git:${PATH}" expect "ends 4" "${steady_tip}" \
  "git couldn't lay out what ${slip:0:12} changed in src/share" \
  "nor one that fails listing it as the commit that one was made on does"
cat > "${work}/failing-git/git" << EOF_GIT
#!${BASH}
if [[ " \$* " == *" update-index -z --index-info "* ]]; then
  echo "fatal: the objects can't be read" >&2
  exit 128
fi
exec "${real_git}" "\$@"
EOF_GIT
PATH="${work}/failing-git:${PATH}" expect "ends 4" "${steady_tip}" \
  "git couldn't lay out what ${slip:0:12} changed in src/share" \
  "nor one that fails laying a folder out alone"
# Nor has one that lays a folder out short and ends 0, as git
# passes over a name it won't keep: what was laid out is another
# folder, and nothing is judged of it.
cat > "${work}/failing-git/git" << EOF_GIT
#!${BASH}
if [[ " \$* " == *" update-index -z --index-info "* ]]; then
  echo "Ignoring path src/share/one-it-passes-over" >&2
  tr '\\0' '\\n' | sed 1d | tr '\\n' '\\0' | "${real_git}" "\$@"
  exit
fi
exec "${real_git}" "\$@"
EOF_GIT
passed_over="holds a name under ${named} that git keeps in no index, as .git,"
passed_over+=" passing it over as it says above, so the gate couldn't lay out what"
the_same="Asking once more ends the same while a commit the head holds bears such a name."
PATH="${work}/failing-git:${PATH}" expect "ends 4" "${steady_tip}" \
  "${slip:0:12} ${passed_over} ${slip:0:12} changed there and judged nothing. ${the_same}" \
  "nor one that lays a folder out short and says it is done"
# Git itself lays out short a folder that holds a name it keeps in
# no index: a head with a commit that bears `.git` there is told
# so, and that asking again ends the same.
echo "a name git keeps in no index" > "${work}/unkept"
unkept_blob=$(git hash-object -w "${work}/unkept")
share_was=$(git rev-parse "${plinthed}:./src/share")
src_was=$(git rev-parse "${plinthed}:./src")
git ls-tree --full-tree "${share_was}" > "${work}/entries"
printf '100644 blob %s\t.git\n' "${unkept_blob}" >> "${work}/entries"
share_now=$(git mktree < "${work}/entries")
git ls-tree --full-tree "${src_was}" | sed "s/${share_was}/${share_now}/" > "${work}/entries"
src_now=$(git mktree < "${work}/entries")
git ls-tree --full-tree "${plinthed}:${crate_under}" | sed "s/${src_was}/${src_now}/" \
  > "${work}/entries"
whole_now=$(git mktree < "${work}/entries")
# Where the crate lies under a folder that tree is the folder's, and
# each folder above it is made again around it, up to the top.
held=${crate_under}
while [[ -n ${held} ]]; do
  held_was=$(git rev-parse "${plinthed}:${held}")
  up_one=""
  [[ ${held} != */* ]] || up_one=${held%/*}
  git ls-tree --full-tree "${plinthed}:${up_one}" | sed "s/${held_was}/${whole_now}/" \
    > "${work}/entries"
  whole_now=$(git mktree < "${work}/entries")
  held=${up_one}
done
bore=$(git commit-tree "${whole_now}" -p "${plinthed}" \
  -m "a name git keeps in no index")
unbore=$(git commit-tree "${plinthed}^{tree}" -p "${bore}" \
  -m "Revert it" -m "This reverts commit ${bore}.")
git checkout -q -B head "${unbore}"
echo "and what was meant, past such a name" >> src/share/exchange.rs
git add src/share/exchange.rs
borne=$(commit "what was meant, past such a name")
borne_in=$(lands "${plinthed}" "${borne}")
borne_un=$(taken_back "${borne_in}" "${borne_in}")
borne_tip=$(laid "${borne_in}" "${borne_un}")
pass "${borne_tip}"
expect "ends 4" "${borne_tip}" \
  "${bore:0:12} ${passed_over} ${bore:0:12} changed there and judged nothing. ${the_same}" \
  "a head with a commit that bears .git in the folder is told what it is"
ask "${borne_tip}"
if [[ ${said} == *"Ask once more"* ]]; then
  echo "FAIL a head that bears such a name is told to ask once more all the same: ${said}" >&2
  failed=1
fi
git push -q -f origin "${wobbled}:main"
cat > "${work}/failing-git/git" << EOF_GIT
#!${BASH}
if [[ " \$* " == *" write-tree "* ]]; then
  echo "fatal: the objects can't be read" >&2
  exit 128
fi
exec "${real_git}" "\$@"
EOF_GIT
PATH="${work}/failing-git:${PATH}" expect "ends 4" "${steady_tip}" \
  "git couldn't lay out what ${slip:0:12} changed in src/share" \
  "nor one that fails keeping a folder alone"
cat > "${work}/failing-git/git" << EOF_GIT
#!${BASH}
if [[ " \$* " == *" commit-tree --no-gpg-sign -m the folders alone "* ]]; then
  echo "fatal: the objects can't be read" >&2
  exit 128
fi
exec "${real_git}" "\$@"
EOF_GIT
PATH="${work}/failing-git:${PATH}" expect "ends 4" "${steady_tip}" \
  "git couldn't lay out what ${slip:0:12} changed in src/share" \
  "nor one that fails making a commit of a folder alone"
cat > "${work}/failing-git/git" << EOF_GIT
#!${BASH}
if [[ " \$* " == *" merge.directoryRenames=false merge-tree --write-tree "* ]]; then
  echo "fatal: the objects can't be read" >&2
  exit 128
fi
exec "${real_git}" "\$@"
EOF_GIT
PATH="${work}/failing-git:${PATH}" expect "ends 4" "${steady_tip}" \
  "git couldn't take what ${slip:0:12} changed out of src/share" \
  "nor one that fails taking it out"
cat > "${work}/failing-git/git" << EOF_GIT
#!${BASH}
if [[ " \$* " == *" merge-base --is-ancestor ${plinthed} ${plinthed} "* ]]; then
  echo "fatal: the objects can't be read" >&2
  exit 128
fi
exec "${real_git}" "\$@"
EOF_GIT
PATH="${work}/failing-git:${PATH}" expect "ends 4" "${steady_tip}" \
  "git couldn't say whether ${plinthed:0:12} holds ${plinthed:0:12}, the main ${named} came to stand so at" \
  "nor one that fails saying whether the commit undone was made since main came to the folder"
# A taking back is spared by what it did to the folder alone, and
# by a name as short as git cuts one: a head that takes back a
# commit of its own under four of its sha's letters, other code
# changed in the same commit, went back from nothing of main's.
git checkout -q -B head "${plinthed}"
echo "a slide" >> src/share/ledger.rs
git add src/share/ledger.rs
slide=$(commit "a slide")
git -c core.abbrev=4 -c revert.reference=true revert --no-edit "${slide}" > /dev/null
echo "and other code" >> src/other.rs
git add src/other.rs
git commit -q --amend --no-edit
words=$(git log -1 --format=%B)
if [[ ${words} != *"This reverts commit ${slide:0:4}"* || ${words} == *"${slide:0:7}"* ]]; then
  echo "FAIL the taking back of the case below names its commit in under seven" >&2
  failed=1
fi
echo "and what was meant" >> src/share/exchange.rs
git add src/share/exchange.rs
glide=$(commit "what was meant, after a slide")
glided=$(lands "${plinthed}" "${glide}")
poise=$(taken_back "${glided}" "${glided}")
poise_tip=$(laid "${glided}" "${poise}")
pass "${poise_tip}"
expect merges "${poise_tip}" \
  "${came} ${plinthed:0:12}, ${kept_at} ${plinth:0:12}, ${unleft} ${first:0:12}" \
  "a taking back of the head's own commit, short named, other code beside, is spared"
# So is one whose name its own commit shares with another: git reads
# such a name as none, the gate asks each commit that begins with
# it, and neither is one main held. The slip is made over, its
# words alone differing, until two of its makings share four
# letters. Letters a commit main held begins with are passed over:
# the gate would count that commit, rightly, and the case would
# fail by chance, five times in 65536. Of the makings not passed
# over, two of any 65537 must share.
held_listed=$(git rev-list "${plinthed}")
declare -A held_four=()
while read -r held_one; do
  held_four[${held_one:0:4}]=1
done <<< "${held_listed}"
git checkout -q -B head "${plinthed}"
echo "a slither" >> src/share/ledger.rs
git add src/share/ledger.rs
slither_tree=$(git write-tree)
declare -A slithers=()
slither_of=""
pace=0
while [[ -z ${slither_of} ]]; do
  pace=$((pace + 1))
  slither=$(git commit-tree "${slither_tree}" -p "${plinthed}" -m "a slither, made ${pace} times")
  [[ -z ${held_four[${slither:0:4}]:-} ]] || continue
  slither_of=${slithers[${slither:0:4}]:-}
  slithers[${slither:0:4}]=${slither}
done
git reset -q --hard "${slither}"
git revert --no-commit "${slither}" > /dev/null
echo "and other code, once more" >> src/other.rs
git add src/other.rs
git commit -q -m "Take a slither back" -m "This reverts commit ${slither:0:4}."
echo "and what was meant" >> src/share/exchange.rs
git add src/share/exchange.rs
wend=$(commit "what was meant, after a slither")
wended=$(lands "${plinthed}" "${wend}")
settle=$(taken_back "${wended}" "${wended}")
settle_tip=$(laid "${wended}" "${settle}")
pass "${settle_tip}"
expect merges "${settle_tip}" \
  "${came} ${plinthed:0:12}, ${kept_at} ${plinth:0:12}, ${unleft} ${first:0:12}" \
  "a taking back of the head's own commit, named by letters another shares, is spared"
# And so is one whose name only files share, or one file alone
# begins: the gate asks what each is, passes it over, and names
# nothing by it, with no word of git's above its yes. A file is
# made over until two of its makings share four letters that no
# commit and no tag begins with, and another until its four letters
# begin nothing else.
#
# Whether the gate, asked of `$1`, says a word of git's beside its
# own. Git is known by the words it opens with in English, so the
# gate is asked where git speaks no other tongue.
gits_words() {
  local said
  said=$(LC_ALL=C bash "${gate}" ${gate_flag:+"${gate_flag}"} "$1" 2>&1) || true
  if [[ ${said} == *"error:"* || ${said} == *"fatal:"* || ${said} == *"warning:"* || ${said} == *"hint:"* ]]; then
    echo "FAIL git says something beside the gate's answer, $2: ${said}" >&2
    failed=1
  fi
}
files_only=0
only_files() {
  local listed each kind
  files_only=1
  listed=$(git rev-parse --disambiguate="$1")
  while read -r each; do
    [[ -n ${each} ]] || continue
    kind=$(git cat-file -t "${each}")
    [[ ${kind} == blob || ${kind} == tree ]] || files_only=0
  done <<< "${listed}"
}
declare -A leaves=()
leaf_of=""
pace=0
while [[ -z ${leaf_of} ]]; do
  pace=$((pace + 1))
  leaf=$(git hash-object -w --stdin <<< "a leaf, made ${pace} times")
  leaf_of=${leaves[${leaf:0:4}]:-}
  leaves[${leaf:0:4}]=${leaf}
  [[ -n ${leaf_of} ]] || continue
  only_files "${leaf:0:4}"
  ((files_only)) || leaf_of=""
done
lone=""
lone_listed=""
pace=0
while [[ ${lone_listed} != "${lone:-none}" ]]; do
  pace=$((pace + 1))
  lone=$(git hash-object -w --stdin <<< "a lone leaf, made ${pace} times")
  lone_listed=$(git rev-parse --disambiguate="${lone:0:4}")
done
# The case, of a taking back that names `$1`, letters `$2`.
files_spared() {
  git checkout -q -B head "${plinthed}"
  echo "a drift" >> src/share/ledger.rs
  git add src/share/ledger.rs
  drift=$(commit "a drift")
  git revert --no-commit "${drift}" > /dev/null
  git commit -q -m "Take a drift back" -m "This reverts commit $1."
  echo "and what was meant" >> src/share/exchange.rs
  git add src/share/exchange.rs
  veer=$(commit "what was meant, after a drift")
  veered=$(lands "${plinthed}" "${veer}")
  calm=$(taken_back "${veered}" "${veered}")
  calm_tip=$(laid "${veered}" "${calm}")
  pass "${calm_tip}"
  expect merges "${calm_tip}" \
    "${came} ${plinthed:0:12}, ${kept_at} ${plinth:0:12}, ${unleft} ${first:0:12}" \
    "a taking back of the head's own commit, named by letters $2, is spared"
  gits_words "${calm_tip}" "of a name by letters $2"
}
files_spared "${leaf:0:4}" "only files share"
files_spared "${lone:0:4}" "one file alone begins"
# A branch or a tag named as a taking back names its commit is read
# ahead of any sha, the commits that begin with its letters asked
# besides, and spares nothing by its name: where none of them is a
# commit main held, the taking back is held by what it undid, here
# a commit of its head's own. The tag takes a word no commit main
# held begins with, or the case would fail by chance.
tag_word=""
for held_one in fade cafe face bead deaf; do
  [[ -n ${tag_word} || -n ${held_four[${held_one}]:-} ]] || tag_word=${held_one}
done
git checkout -q -B head "${plinthed}"
echo "a trip" >> src/share/ledger.rs
git add src/share/ledger.rs
trip=$(commit "a trip")
git tag "${tag_word}" "${trip}"
git revert --no-commit "${trip}" > /dev/null
git commit -q -m "Take a trip back" -m "This reverts commit ${tag_word}."
echo "and what was meant" >> src/share/exchange.rs
git add src/share/exchange.rs
sway=$(commit "what was meant, after a trip")
swayed=$(lands "${plinthed}" "${sway}")
still=$(taken_back "${swayed}" "${swayed}")
still_tip=$(laid "${swayed}" "${still}")
pass "${still_tip}"
expect merges "${still_tip}" \
  "${came} ${plinthed:0:12}, ${kept_at} ${plinth:0:12}, ${unleft} ${first:0:12}" \
  "a taking back that names a tag, having undone the tag's commit alone, is spared"
gits_words "${still_tip}" "of a name that is a tag's"
git tag -d "${tag_word}" > /dev/null
# Main moves between a head's cutting and its landing more often
# than not: a head that took back a commit of its own is spared
# where it was cut on any main since the folder came to stand so.
git checkout -q -B head "${plinthed}"
echo "a stumble" >> src/share/ledger.rs
git add src/share/ledger.rs
stumble=$(commit "a stumble")
git revert --no-edit "${stumble}" > /dev/null
echo "and what was meant" >> src/share/exchange.rs
git add src/share/exchange.rs
amble=$(commit "what was meant, after a stumble")
byway=$(head_on "${plinthed}" src/other.rs)
bywayed=$(lands "${plinthed}" "${byway}")
ambled=$(lands "${bywayed}" "${amble}")
serene=$(taken_back "${ambled}" "${ambled}")
serene_tip=$(laid "${ambled}" "${serene}")
pass "${serene_tip}"
expect merges "${serene_tip}" \
  "${came} ${plinthed:0:12}, ${kept_at} ${plinth:0:12}, ${unleft} ${first:0:12}" \
  "a head that took back its own commit, main moved elsewhere before it landed, is spared"
# A head's commits laid again, as a rebase lays them or an amending
# does, keep the words they had: a taking back that names what its
# slip was called before is spared by what it undid.
git checkout -q -B head "${plinthed}"
echo "a tumble" >> src/share/ledger.rs
git add src/share/ledger.rs
tumble=$(commit "a tumble")
git revert --no-edit "${tumble}" > /dev/null
untumble=$(git rev-parse HEAD)
git checkout -q -B head "${tumble}"
git commit -q --amend -m "a tumble, said again"
git cherry-pick "${untumble}" > /dev/null
words=$(git log -1 --format=%B)
if [[ ${words} != *"This reverts commit ${tumble}"* ]] ||
  git merge-base --is-ancestor "${tumble}" HEAD; then
  echo "FAIL the taking back of the case below names a commit its head doesn't hold" >&2
  failed=1
fi
echo "and what was meant" >> src/share/exchange.rs
git add src/share/exchange.rs
ramble=$(commit "what was meant, after a tumble")
rambled=$(lands "${plinthed}" "${ramble}")
lull=$(taken_back "${rambled}" "${rambled}")
lull_tip=$(laid "${rambled}" "${lull}")
pass "${lull_tip}"
expect merges "${lull_tip}" \
  "${came} ${plinthed:0:12}, ${kept_at} ${plinth:0:12}, ${unleft} ${first:0:12}" \
  "a taking back that names its slip as it was before the head was laid again is spared"
# A head that takes a break back and lays it again leaves the folder
# as it was, and is read all the same: main went back from the
# break there, so a later taking back of the laying is no change
# laid since, and the way back to the folder with the break pays.
git checkout -q -B head "${chipped}"
git revert --no-edit "${plinth}" > /dev/null
unmade=$(git rev-parse HEAD)
git revert --no-edit "${unmade}" > /dev/null
anew=$(git rev-parse HEAD)
echo "and other code" >> src/other.rs
git add src/other.rs
mull=$(commit "other code, beside a break taken back and laid again")
mulled=$(lands "${chipped}" "${mull}")
if ! git diff --quiet "${chipped}" "${mulled}" -- src/share; then
  echo "FAIL the merge of the case below leaves src/share as main held it" >&2
  failed=1
fi
git checkout -q -B head "${mulled}"
git revert --no-edit "${anew}" > /dev/null
cull=$(git rev-parse HEAD)
culled=$(lands "${mulled}" "${cull}")
renew=$(head_on "${culled}" src/share/exchange.rs)
renewed=$(lands "${culled}" "${renew}")
uncut=$(taken_back "${renewed}" "${chipped}")
uncut_tip=$(laid "${renewed}" "${uncut}")
pass "${uncut_tip}"
words="${uncut:0:12} says it takes back ${chipped:0:12}, ${other} ${plinthed:0:12},"
words+=" by ${unmade:0:12}, a taking back ${mulled:0:12} brought,"
expect refuses "${uncut_tip}" "${words}" \
  "a break taken back and laid again in one head is main going back from it"
# A way back git named short of a full sha is read as no way back,
# and its writer is told that is why.
git checkout -q -B back "${renewed}"
git -c core.abbrev=12 -c revert.reference=true revert --no-edit -m 1 "${renewed}" > /dev/null
terse=$(git rev-parse HEAD)
terse_tip=$(laid "${renewed}" "${terse}")
pass "${terse_tip}"
expect refuses "${terse_tip}" \
  "${terse:0:12} says it takes one back by a name short of a full sha" \
  "a way back named short of a full sha owes the tests and is told why"
expect refuses "${terse_tip}" \
  "no way back is read by: git -c revert.reference=false revert names it whole" \
  "and how git names it whole"
# A taking back spared for a commit of the head's own still counts
# where its words name a commit main held as well.
git checkout -q -B head "${plinthed}"
echo "a skip" >> src/share/ledger.rs
git add src/share/ledger.rs
skip=$(commit "a skip")
git revert --no-commit "${skip}" > /dev/null
git commit -q -m "Take a skip back" -m "This reverts commit ${skip}." \
  -m "This reverts commit ${plinth}."
echo "and what was meant" >> src/share/exchange.rs
git add src/share/exchange.rs
hop=$(commit "what was meant, after a skip")
tests_kept "${hop}"
hopped=$(lands "${plinthed}" "${hop}")
halt=$(taken_back "${hopped}" "${hopped}")
halt_tip=$(laid "${hopped}" "${halt}")
pass "${halt_tip}"
expect refuses "${halt_tip}" \
  "${halt:0:12} says it takes back ${hopped:0:12}, ${other} ${plinthed:0:12}" \
  "a taking back that names its head's own commit and one main held counts"
# What a taking back undid is held against what its commit did, not
# against what the folder held: a slip taken back after the head
# changed the folder elsewhere is spared as one taken back at once.
git checkout -q -B head "${plinthed}"
echo "a skid" >> src/share/ledger.rs
git add src/share/ledger.rs
git commit -q -m "a skid"
skid=$(git rev-parse HEAD)
echo "and what was meant" >> src/share/exchange.rs
git add src/share/exchange.rs
git commit -q -m "what was meant, before a skid is taken back"
git revert --no-edit "${skid}" > /dev/null
grip=$(git rev-parse HEAD)
gripped=$(lands "${plinthed}" "${grip}")
firm=$(taken_back "${gripped}" "${gripped}")
firm_tip=$(laid "${gripped}" "${firm}")
pass "${firm_tip}"
expect merges "${firm_tip}" \
  "${came} ${plinthed:0:12}, ${kept_at} ${plinth:0:12}, ${unleft} ${first:0:12}" \
  "a slip taken back after the head changed the folder elsewhere is spared"
# The taking back may lie under a later commit of the head that
# brought it, and name a commit main holds only under a merge.
git checkout -q -B head "${both}"
git revert --no-edit "${crack}" > /dev/null
echo "a nick" >> src/share/exchange.rs
git add src/share/exchange.rs
nick=$(commit "a nick")
git revert --no-edit "${nick}" > /dev/null
shorn=$(git rev-parse HEAD)
tests_kept "${shorn}"
shorn_in=$(lands "${both}" "${shorn}")
regrow=$(taken_back "${shorn_in}" "${shorn_in}")
regrow_tip=$(laid "${shorn_in}" "${regrow}")
pass "${regrow_tip}"
expect refuses "${regrow_tip}" \
  "${regrow:0:12} says it takes back ${shorn_in:0:12}, ${other} ${both:0:12}" \
  "a taking back under a later commit of its head, of one main holds under a merge, counts"
# What counts is what the taking back undid, not only what the
# commit it names did. A merge of other code laid on the break,
# taken back to its second parent, takes the break out, and the
# merge it names left the folder be against its first.
git push -q -f origin "${first}:main"
rift=$(head_on "${first}" src/share/ledger.rs)
rifted=$(lands "${first}" "${rift}")
strut=$(head_on "${first}" src/other.rs)
strutted=$(lands "${rifted}" "${strut}")
prop=$(head_on "${strutted}" src/share/exchange.rs)
tests_kept "${prop}"
propped=$(lands "${strutted}" "${prop}")
git checkout -q -B back "${propped}"
git revert --no-edit -m 2 "${strutted}" > /dev/null
unrift=$(git rev-parse HEAD)
tests_kept "${unrift}"
unrifted=$(lands "${propped}" "${unrift}")
rerift=$(taken_back "${unrifted}" "${unrifted}")
rerift_tip=$(laid "${unrifted}" "${rerift}")
pass "${rerift_tip}"
expect refuses "${rerift_tip}" \
  "${rerift:0:12} says it takes back ${unrifted:0:12}, ${other} ${propped:0:12}" \
  "a merge taken back to its second parent, the break with it, is a going back"
# Several commits taken back as one keep git's words for the oldest
# alone, here one that left the folder be.
git push -q -f origin "${first}:main"
git checkout -q -B head "${first}"
echo "a case" >> src/other.rs
git add src/other.rs
cased=$(commit "a case")
echo "a snag" >> src/share/ledger.rs
git add src/share/ledger.rs
snag=$(commit "a snag")
snagged=$(lands "${first}" "${snag}")
brace=$(head_on "${snagged}" src/share/exchange.rs)
tests_kept "${brace}"
braced=$(lands "${snagged}" "${brace}")
git checkout -q -B back "${braced}"
git revert --no-commit "${cased}^..${snag}" > /dev/null
git commit -q --no-edit
unsnag=$(git rev-parse HEAD)
words=$(git log -1 --format=%B "${unsnag}")
if [[ ${words} != *"This reverts commit ${cased}"* || ${words} == *"${snag}"* ]]; then
  echo "FAIL the taking back of the case below names the oldest of its commits alone" >&2
  failed=1
fi
tests_kept "${unsnag}"
unsnagged=$(lands "${braced}" "${unsnag}")
resnag=$(taken_back "${unsnagged}" "${unsnagged}")
resnag_tip=$(laid "${unsnagged}" "${resnag}")
pass "${resnag_tip}"
expect refuses "${resnag_tip}" \
  "${resnag:0:12} says it takes back ${unsnagged:0:12}, ${other} ${braced:0:12}" \
  "commits taken back as one, named for one that left the folder be, are a going back"
# Git names the commit by a short sha where a writer's own settings
# ask it to, and the taking back counts all the same.
git checkout -q -B back "${both}"
git -c revert.reference=true revert --no-edit -m 1 "${cracked}" > /dev/null
brief=$(git rev-parse HEAD)
words=$(git log -1 --format=%B "${brief}")
if [[ ${words} != *"This reverts commit ${cracked:0:7}"* || ${words} == *"${cracked}"* ]]; then
  echo "FAIL the taking back of the case below names its commit by a short sha" >&2
  failed=1
fi
tests_kept "${brief}"
briefed=$(lands "${both}" "${brief}")
rebrief=$(taken_back "${briefed}" "${briefed}")
rebrief_tip=$(laid "${briefed}" "${rebrief}")
pass "${rebrief_tip}"
expect refuses "${rebrief_tip}" \
  "${rebrief:0:12} says it takes back ${briefed:0:12}, ${other} ${both:0:12}" \
  "a taking back that names its commit by git's short sha counts"
# The commit named still answers where the one that says so left
# the folder be: a head that takes a merge's other code back by
# git's own commit and its part of the folder by hand in the next.
# Each name is asked: it names one no checkout holds ahead.
git checkout -q -B head "${braced}"
git revert --no-commit -m 1 "${snagged}" > /dev/null
git checkout -q HEAD -- src/share
git commit -q -m "Take two back" \
  -m "This reverts commit 0123456789012345678901234567890123456789." \
  -m "This reverts commit ${snagged}."
git checkout -q "${unsnag}" -- src/share
halve=$(commit "the snag out by hand")
tests_kept "${halve}"
halved=$(lands "${braced}" "${halve}")
rehalve=$(taken_back "${halved}" "${halved}")
rehalve_tip=$(laid "${halved}" "${rehalve}")
pass "${rehalve_tip}"
expect refuses "${rehalve_tip}" \
  "${rehalve:0:12} says it takes back ${halved:0:12}, ${other} ${braced:0:12}" \
  "a taking back whose words and whose part of the folder are two commits counts"
# Whether git still reads the short name `$1` as the commit `$2`,
# left in `kept`. A name cut to four letters is one any commit made
# after it can come to share, one time in 65536 for each, and git
# then reads it as none. A case that names a commit so goes on to
# make commits of its own before the gate is asked, and on 9
# December 2026 one of those shared the name: the gate passed it
# over, as it then did any name git read as none, and the case
# failed for a commit the test had made. The gate now asks each
# commit that shares such a name, which the case after this one
# holds. This one is of a name git reads as one commit, so the name
# is asked again once those are made, and where git no longer keeps
# it the case is made once more, under the longer name git cuts by
# then.
kept=0
names_still() {
  local full=""
  kept=0
  full=$(git rev-parse --verify --quiet "$1^{commit}") || return 0
  [[ ${full} != "$2" ]] || kept=1
}
# So does a name git cut short there, read from four letters on.
pared_short() {
  short=$(git rev-parse --short=4 "${snagged}")
  git checkout -q -B head "${braced}"
  git revert --no-commit -m 1 "${snagged}" > /dev/null
  git checkout -q HEAD -- src/share
  git commit -q -m "Take one back" -m "This reverts commit ${short}."
  if ((${#short} > 6)); then
    echo "FAIL the taking back of the case below names its commit in under seven" >&2
    failed=1
  fi
  git checkout -q "${unsnag}" -- src/share
  pare=$(commit "the snag out by hand, its merge named short")
  tests_kept "${pare}"
  pared=$(lands "${braced}" "${pare}")
  repare=$(taken_back "${pared}" "${pared}")
  repare_tip=$(laid "${pared}" "${repare}")
  pass "${repare_tip}"
  names_still "${short}" "${snagged}"
}
pared_short
((kept)) || pared_short
if ((!kept)); then
  echo "FAIL git reads ${short} as no one commit, twice running, so the case" \
    "below is no longer of a name git reads as one" >&2
  failed=1
fi
expect refuses "${repare_tip}" \
  "${repare:0:12} says it takes back ${pared:0:12}, ${other} ${braced:0:12}" \
  "and one whose words name the merge in under seven, the folder left to another"
# A name git reads as one commit is still asked what else begins
# with it, so a git that fails listing that, or saying what one
# that does is, leaves the gate nothing to judge by there too.
cat > "${work}/failing-git/git" << EOF_GIT
#!${BASH}
if [[ " \$* " == *" rev-parse --disambiguate=${short} "* ]]; then
  echo "fatal: the objects can't be read" >&2
  exit 128
fi
exec "${real_git}" "\$@"
EOF_GIT
PATH="${work}/failing-git:${PATH}" expect "ends 4" "${repare_tip}" \
  "git couldn't list what begins with ${short}, which" \
  "a git that fails listing what begins with a name it reads as one commit is no yes"
cat > "${work}/failing-git/git" << EOF_GIT
#!${BASH}
if [[ " \$* " == *" rev-parse --verify ${snagged}^{} "* ]]; then
  echo "fatal: the objects can't be read" >&2
  exit 128
fi
exec "${real_git}" "\$@"
EOF_GIT
PATH="${work}/failing-git:${PATH}" expect "ends 4" "${repare_tip}" \
  "git couldn't say what ${snagged:0:12} is, one that begins with ${short}, which" \
  "nor one that fails saying what begins with such a name is"
# So does a name the merge shares with another commit, which git
# reads as none: the gate asks each commit that begins with it, and
# the merge among them counts. The merge of the snag is made over,
# its words alone differing, until two of its makings share four
# letters, and main is laid again on each of the two in turn, the
# one git lists first and the one it lists last, so that a gate
# that asked only one of those a name names is caught either way.
snag_tree=$(git merge-tree --write-tree --no-messages "${first}" "${snag}")
snag_tree=${snag_tree%%$'\n'*}
declare -A echoes=()
echo_of=""
lap=0
while [[ -z ${echo_of} ]]; do
  lap=$((lap + 1))
  echoed=$(git commit-tree "${snag_tree}" -p "${first}" -p "${snag}" -m "merge ${snag:0:12}, made ${lap} times")
  echo_of=${echoes[${echoed:0:4}]:-}
  echoes[${echoed:0:4}]=${echoed}
done
# Whether `$2` is the one commit `$1` holds that begins with its
# first four letters, left in `sole`. Where another does, and it
# changed the folder, the gate may name that one as the commit the
# letters found, rightly, so the words that name one are asked for
# only where it is the one: six runs in 65536 would fail otherwise.
sole=0
sole_of() {
  local listed one count=0
  listed=$(git rev-list "$1")
  while read -r one; do
    [[ ${one:0:4} != "${2:0:4}" ]] || count=$((count + 1))
  done <<< "${listed}"
  sole=0
  ((count != 1)) || sole=1
}
# The case, main laid on the merge `$1`, which shares its letters
# with the merge `$2`.
shared_refused() {
  local listed=first
  [[ $1 < $2 ]] || listed=last
  git push -q -f origin "$1:main"
  rebrace=$(head_on "$1" src/share/exchange.rs)
  tests_kept "${rebrace}"
  rebraced=$(lands "$1" "${rebrace}")
  git checkout -q -B head "${rebraced}"
  git revert --no-commit -m 1 "$1" > /dev/null
  git checkout -q HEAD -- src/share
  git commit -q -m "Take one back" -m "This reverts commit ${1:0:4}."
  git checkout -q "${unsnag}" -- src/share
  blur=$(commit "the snag out by hand, its merge named as another is")
  tests_kept "${blur}"
  blurred=$(lands "${rebraced}" "${blur}")
  reblur=$(taken_back "${blurred}" "${blurred}")
  reblur_tip=$(laid "${blurred}" "${reblur}")
  pass "${reblur_tip}"
  expect refuses "${reblur_tip}" \
    "${reblur:0:12} says it takes back ${blurred:0:12}, ${other} ${rebraced:0:12}" \
    "and one whose words name the merge by letters two commits share, git listing it ${listed}"
  expect refuses "${reblur_tip}" \
    "by letters another name shares, and what" \
    "and its refusal says the letters found a commit, git listing it ${listed}"
  sole_of "${reblur_tip}" "$1"
  if ((sole)); then
    expect refuses "${reblur_tip}" \
      "brought, which names ${1:0:12} by letters another name shares, and what" \
      "and its refusal says which commit those letters found, git listing it ${listed}"
  fi
}
shared_refused "${echo_of}" "${echoed}"
shared_refused "${echoed}" "${echo_of}"
# A git that fails listing what begins with those letters, or saying
# what one of them is, leaves the gate nothing to judge by.
cat > "${work}/failing-git/git" << EOF_GIT
#!${BASH}
if [[ " \$* " == *" rev-parse --disambiguate=${echoed:0:4} "* ]]; then
  echo "fatal: the objects can't be read" >&2
  exit 128
fi
exec "${real_git}" "\$@"
EOF_GIT
PATH="${work}/failing-git:${PATH}" expect "ends 4" "${reblur_tip}" \
  "git couldn't list what begins with ${echoed:0:4}, which" \
  "a git that fails listing what a shared name begins is no yes and no refusal"
cat > "${work}/failing-git/git" << EOF_GIT
#!${BASH}
if [[ " \$* " == *" rev-parse --verify ${echoed}^{} "* ]]; then
  echo "fatal: the objects can't be read" >&2
  exit 128
fi
exec "${real_git}" "\$@"
EOF_GIT
PATH="${work}/failing-git:${PATH}" expect "ends 4" "${reblur_tip}" \
  "git couldn't say what ${echoed:0:12} is, one that begins with ${echoed:0:4}, which" \
  "nor one that fails saying what one of them marks"
cat > "${work}/failing-git/git" << EOF_GIT
#!${BASH}
if [[ " \$* " == *" cat-file -t ${echo_of} "* ]]; then
  echo "fatal: the objects can't be read" >&2
  exit 128
fi
exec "${real_git}" "\$@"
EOF_GIT
PATH="${work}/failing-git:${PATH}" expect "ends 4" "${reblur_tip}" \
  "git couldn't say what ${echo_of:0:12} is, one that begins with ${echoed:0:4}, which" \
  "nor one that fails saying whether one of them is a commit"
# A tag that names a commit main held counts by its name as a sha
# does, the folder left to another commit.
git tag fade "${snagged}"
git checkout -q -B head "${braced}"
git revert --no-commit -m 1 "${snagged}" > /dev/null
git checkout -q HEAD -- src/share
git commit -q -m "Take one back" -m "This reverts commit fade."
git checkout -q "${unsnag}" -- src/share
tare=$(commit "the snag out by hand, its merge named by a tag")
tests_kept "${tare}"
tared=$(lands "${braced}" "${tare}")
retare=$(taken_back "${tared}" "${tared}")
retare_tip=$(laid "${tared}" "${retare}")
pass "${retare_tip}"
expect refuses "${retare_tip}" \
  "${retare:0:12} says it takes back ${tared:0:12}, ${other} ${braced:0:12}" \
  "and one whose words name the merge by a tag"
expect refuses "${retare_tip}" \
  "brought, and what main went back from" \
  "and its refusal names no commit found by shared letters, the tag read as one"
git tag -d fade > /dev/null
# A branch or a tag adds its commit to what a name names and hides
# none: one named by the merge's own letters, marking a commit main
# never held, leaves the merge those letters begin still asked.
# The case, of a `$1` so named, kept under refs/`$2`.
ref_ahead() {
  git update-ref "refs/$2/${snagged:0:4}" "${slither_of}"
  git checkout -q -B head "${braced}"
  git revert --no-commit -m 1 "${snagged}" > /dev/null
  git checkout -q HEAD -- src/share
  git commit -q -m "Take one back" -m "This reverts commit ${snagged:0:4}."
  git checkout -q "${unsnag}" -- src/share
  veil=$(commit "the snag out by hand, its merge's letters a $1's name too")
  tests_kept "${veil}"
  veiled=$(lands "${braced}" "${veil}")
  reveil=$(taken_back "${veiled}" "${veiled}")
  reveil_tip=$(laid "${veiled}" "${reveil}")
  pass "${reveil_tip}"
  expect refuses "${reveil_tip}" \
    "${reveil:0:12} says it takes back ${veiled:0:12}, ${other} ${braced:0:12}" \
    "and one whose words name the merge by letters that are a $1's name too"
  expect refuses "${reveil_tip}" \
    "by letters another name shares, and what" \
    "and its refusal says the letters found a commit, a $1 ahead of it"
  sole_of "${reveil_tip}" "${snagged}"
  if ((sole)); then
    expect refuses "${reveil_tip}" \
      "brought, which names ${snagged:0:12} by letters another name shares, and what" \
      "and its refusal says which commit those letters found, a $1 ahead of it"
  fi
  gits_words "${reveil_tip}" "of letters that are a $1's name too"
  git update-ref -d "refs/$2/${snagged:0:4}"
}
ref_ahead tag tags
ref_ahead branch heads
# Where git reads the name as a commit that counts, the refusal
# names none found by shared letters, though one of those counts
# too: a tag of the merge's letters marks the head main took after
# the merge, which changed the folder as the merge did.
git update-ref "refs/tags/${snagged:0:4}" "${brace}"
git checkout -q -B head "${braced}"
git revert --no-commit -m 1 "${snagged}" > /dev/null
git checkout -q HEAD -- src/share
git commit -q -m "Take one back" -m "This reverts commit ${snagged:0:4}."
git checkout -q "${unsnag}" -- src/share
pair=$(commit "the snag out by hand, its merge's letters a tag of a head main held")
tests_kept "${pair}"
paired=$(lands "${braced}" "${pair}")
repair=$(taken_back "${paired}" "${paired}")
repair_tip=$(laid "${paired}" "${repair}")
pass "${repair_tip}"
expect refuses "${repair_tip}" \
  "${repair:0:12} says it takes back ${paired:0:12}, ${other} ${braced:0:12}" \
  "and one whose words name by a tag a commit that counts, the merge sharing its letters"
expect refuses "${repair_tip}" \
  "brought, and what main went back from" \
  "and its refusal names no commit found by shared letters where the one read counts"
git update-ref -d "refs/tags/${snagged:0:4}"
# A tag that begins with the letters is asked by the commit it
# marks: a mark of the merge is made over until two of its makings
# share four letters, and a taking back that names those is one of
# the merge.
declare -A marks=()
mark_of=""
lap=0
while [[ -z ${mark_of} ]]; do
  lap=$((lap + 1))
  mark=$(printf 'object %s\ntype commit\ntag mark-%s\ntagger A Tester <a@example.test> 0 +0000\n\na mark\n' \
    "${snagged}" "${lap}" | git mktag)
  mark_of=${marks[${mark:0:4}]:-}
  marks[${mark:0:4}]=${mark}
done
# Those marks stay in the store, some three hundred of them, each
# marking the merge: a case below that names a commit by four
# letters and means to be spared must pass over the letters in
# `marks`, or one run in two hundred asks the merge by it.
git checkout -q -B head "${braced}"
git revert --no-commit -m 1 "${snagged}" > /dev/null
git checkout -q HEAD -- src/share
git commit -q -m "Take one back" -m "This reverts commit ${mark:0:4}."
git checkout -q "${unsnag}" -- src/share
score=$(commit "the snag out by hand, its merge named by a mark's letters")
tests_kept "${score}"
scored=$(lands "${braced}" "${score}")
rescore=$(taken_back "${scored}" "${scored}")
rescore_tip=$(laid "${scored}" "${rescore}")
pass "${rescore_tip}"
expect refuses "${rescore_tip}" \
  "${rescore:0:12} says it takes back ${scored:0:12}, ${other} ${braced:0:12}" \
  "and one whose words name the merge by letters two tags of it share"
# Every commit a taking back names is asked, not the first alone:
# one that names a commit main never held ahead of the break.
git checkout -q -B back "${both}"
git revert --no-commit -m 1 "${cracked}" > /dev/null
git commit -q -m "Take two back" \
  -m "This reverts commit 0123456789012345678901234567890123456789." \
  -m "This reverts commit ${cracked}."
twain=$(git rev-parse HEAD)
tests_kept "${twain}"
twained=$(lands "${both}" "${twain}")
retwain=$(taken_back "${twained}" "${twained}")
retwain_tip=$(laid "${twained}" "${retwain}")
pass "${retwain_tip}"
expect refuses "${retwain_tip}" \
  "${retwain:0:12} says it takes back ${twained:0:12}, ${other} ${both:0:12}" \
  "a taking back that names the break after a commit main never held counts"
# A taking back that changed the folder counts by what it undid,
# whatever commit it names. One that names a commit this checkout
# never held, as the tip a writer built and no train landed:
git checkout -q -B back "${both}"
git revert --no-commit -m 1 "${cracked}" > /dev/null
git commit -q -m "Take the tip back" \
  -m "This reverts commit 0123456789012345678901234567890123456789."
stray=$(git rev-parse HEAD)
tests_kept "${stray}"
strayed=$(lands "${both}" "${stray}")
restray=$(taken_back "${strayed}" "${strayed}")
restray_tip=$(laid "${strayed}" "${restray}")
pass "${restray_tip}"
expect refuses "${restray_tip}" \
  "${restray:0:12} says it takes back ${strayed:0:12}, ${other} ${both:0:12}" \
  "a taking back that names a commit no checkout holds counts by what it undid"
# One that names another merge of the break's head than the one main
# laid, which this checkout holds and main's line never did:
kin=$(git commit-tree "${cracked}^{tree}" -p "${first}" -p "${crack}" -m "a tip a writer built")
git checkout -q -B back "${both}"
git revert --no-edit -m 1 "${kin}" > /dev/null
unkin=$(git rev-parse HEAD)
tests_kept "${unkin}"
unkinned=$(lands "${both}" "${unkin}")
rekin=$(taken_back "${unkinned}" "${unkinned}")
rekin_tip=$(laid "${unkinned}" "${rekin}")
pass "${rekin_tip}"
expect refuses "${rekin_tip}" \
  "${rekin:0:12} says it takes back ${unkinned:0:12}, ${other} ${both:0:12}" \
  "a taking back that names a twin of the break main never held counts"
# Commits taken back as one by a list keep git's words for the last
# listed alone, here a commit of the head's own beside the break.
git checkout -q -B head "${both}"
echo "a whim" >> src/other.rs
git add src/other.rs
whim=$(commit "a whim")
git revert --no-commit "${crack}" "${whim}" > /dev/null
git commit -q --no-edit
dewhim=$(git rev-parse HEAD)
words=$(git log -1 --format=%B "${dewhim}")
if [[ ${words} != *"This reverts commit ${whim}"* || ${words} == *"${crack}"* ]]; then
  echo "FAIL the taking back of the case below names the head's own commit alone" >&2
  failed=1
fi
tests_kept "${dewhim}"
dewhimmed=$(lands "${both}" "${dewhim}")
rewhim=$(taken_back "${dewhimmed}" "${dewhimmed}")
rewhim_tip=$(laid "${dewhimmed}" "${rewhim}")
pass "${rewhim_tip}"
expect refuses "${rewhim_tip}" \
  "${rewhim:0:12} says it takes back ${dewhimmed:0:12}, ${other} ${both:0:12}" \
  "a taking back named for a commit of its own head, the break out beside, counts"
# A change laid since and the break taken back as one, named for the
# change: the break then comes again with its tests, and taking the
# change alone back after is no way back to the folder main left.
late=$(head_on "${both}" src/share/third.rs)
lated=$(lands "${both}" "${late}")
git checkout -q -B back "${lated}"
git revert --no-commit -m 1 "${cracked}" "${lated}" > /dev/null
git commit -q --no-edit
lump=$(git rev-parse HEAD)
words=$(git log -1 --format=%B "${lump}")
if [[ ${words} != *"This reverts commit ${lated}"* || ${words} == *"${cracked}"* ]]; then
  echo "FAIL the taking back of the case below names the later change alone" >&2
  failed=1
fi
tests_kept "${lump}"
lumped=$(lands "${lated}" "${lump}")
git checkout -q -B head "${lumped}"
git revert --no-edit "${lump}" > /dev/null
relump=$(git rev-parse HEAD)
tests_kept "${relump}"
relumped=$(lands "${lumped}" "${relump}")
unlate=$(taken_back "${relumped}" "${lated}")
unlate_tip=$(laid "${relumped}" "${unlate}")
pass "${unlate_tip}"
if ! git diff --quiet "${both}" "${unlate_tip}" -- src/share; then
  echo "FAIL the tip of the case below holds src/share as the break and the other did" >&2
  failed=1
fi
expect refuses "${unlate_tip}" \
  "${unlate:0:12} says it takes back ${lated:0:12}, ${other} ${both:0:12}" \
  "a taking back of the break and a later change as one, named for the later, counts"
# Git cuts a name as short as four where a writer's settings ask.
# This one changed the folder itself, so it counts whatever git
# reads its name as, and the name isn't asked again.
git checkout -q -B back "${both}"
git -c core.abbrev=4 -c revert.reference=true revert --no-edit -m 1 "${cracked}" > /dev/null
curt=$(git rev-parse HEAD)
words=$(git log -1 --format=%B "${curt}")
if [[ ${words} != *"This reverts commit ${cracked:0:4}"* || ${words} == *"${cracked:0:7}"* ]]; then
  echo "FAIL the taking back of the case below names its commit in under seven" >&2
  failed=1
fi
tests_kept "${curt}"
curted=$(lands "${both}" "${curt}")
recurt=$(taken_back "${curted}" "${curted}")
recurt_tip=$(laid "${curted}" "${recurt}")
pass "${recurt_tip}"
expect refuses "${recurt_tip}" \
  "${recurt:0:12} says it takes back ${curted:0:12}, ${other} ${both:0:12}" \
  "a taking back that names its commit in under seven counts"
# A head cut before the main the folder came to stand so at, which
# took back a commit of its own there, counts too: the gate can't tell
# it from one that took back a twin of a change main holds, so the
# way back from it pays the tests.
git checkout -q -B head "${cracked}"
echo "a lapse" >> src/share/third.rs
git add src/share/third.rs
lapse=$(commit "a lapse")
git revert --no-edit "${lapse}" > /dev/null
echo "and what was meant" >> src/share/ledger.rs
git add src/share/ledger.rs
lag=$(commit "what was meant, cut before")
tests_kept "${lag}"
lagged=$(lands "${both}" "${lag}")
relag=$(taken_back "${lagged}" "${lagged}")
relag_tip=$(laid "${lagged}" "${relag}")
pass "${relag_tip}"
expect refuses "${relag_tip}" \
  "${relag:0:12} says it takes back ${lagged:0:12}, ${other} ${both:0:12}" \
  "a head cut before the last main to hold the folder, taking back its own, counts"
# Nor is a taking back of a commit that never changed the folder,
# brought by a head that changed it otherwise.
git checkout -q -B head "${plinthed}"
git revert --no-edit "${hush}" > /dev/null
echo "and more" >> src/share/ledger.rs
git add src/share/ledger.rs
aside=$(commit "more, and other code taken back")
asided=$(lands "${plinthed}" "${aside}")
level=$(taken_back "${asided}" "${asided}")
level_tip=$(laid "${asided}" "${level}")
pass "${level_tip}"
expect merges "${level_tip}" \
  "${came} ${plinthed:0:12}, ${kept_at} ${plinth:0:12}, ${unleft} ${first:0:12}" \
  "a change there that took back other code beside went back from nothing of the folder"
cat > "${work}/failing-git/git" << EOF_GIT
#!${BASH}
if [[ " \$* " == *" --diff-merges=first-parent ${hush} -- src/share "* ]]; then
  echo "fatal: the objects can't be read" >&2
  exit 128
fi
exec "${real_git}" "\$@"
EOF_GIT
PATH="${work}/failing-git:${PATH}" expect "ends 4" "${level_tip}" \
  "git couldn't say whether ${hush:0:12}, which ${asided:0:12}" \
  "a git that fails saying whether what was taken back changed the folder is no yes"
# Made as one commit, though, that head counts: the gate can't tell
# a change there beside other code's taking back from a taking back
# of the folder's own, so the way back from it pays the tests.
git checkout -q -B head "${plinthed}"
git revert --no-commit "${hush}" > /dev/null
echo "and more" >> src/share/ledger.rs
git add src/share/ledger.rs
git commit -q --no-edit
meld=$(git rev-parse HEAD)
tests_kept "${meld}"
melded=$(lands "${plinthed}" "${meld}")
unmeld=$(taken_back "${melded}" "${melded}")
unmeld_tip=$(laid "${melded}" "${unmeld}")
pass "${unmeld_tip}"
expect refuses "${unmeld_tip}" \
  "${unmeld:0:12} says it takes back ${melded:0:12}, ${other} ${plinthed:0:12}" \
  "other code taken back and the folder changed in one commit count as a going back"
# A taking back of the very change that brought main to the folder,
# another change there beside it, is a going back from it.
git checkout -q -B head "${plinthed}"
git revert --no-edit "${plinth}" > /dev/null
echo "and more" >> src/share/ledger.rs
git add src/share/ledger.rs
gouge=$(commit "more, and the plinth taken back")
tests_kept "${gouge}"
gouged=$(lands "${plinthed}" "${gouge}")
ungouge=$(taken_back "${gouged}" "${gouged}")
ungouge_tip=$(laid "${gouged}" "${ungouge}")
pass "${ungouge_tip}"
expect refuses "${ungouge_tip}" \
  "${ungouge:0:12} says it takes back ${gouged:0:12}, ${other} ${plinthed:0:12}" \
  "a taking back of the change that brought main to the folder, another beside, counts"
# Nor one of a change laid after main came to the folder, which took
# nothing of it: of two changes taken back newest first, the second
# lands plain.
git push -q -f origin "${first}:main"
sill=$(head_on "${first}" src/share/exchange.rs)
tests_kept "${sill}"
silled=$(lands "${first}" "${sill}")
post=$(head_on "${silled}" src/share/ledger.rs)
posted=$(lands "${silled}" "${post}")
beam=$(head_on "${posted}" src/share/third.rs)
beamed=$(lands "${posted}" "${beam}")
unbeam=$(taken_back "${beamed}" "${beamed}")
unbeamed=$(lands "${beamed}" "${unbeam}")
unpost=$(taken_back "${unbeamed}" "${posted}")
unpost_tip=$(laid "${unbeamed}" "${unpost}")
pass "${unpost_tip}"
expect merges "${unpost_tip}" \
  "${came} ${silled:0:12}, ${kept_at} ${sill:0:12}, ${unleft} ${first:0:12}" \
  "a second change taken back, newest first, rests on the tests kept under both"
# A merge that joined its head to a change there the head didn't hold
# left a folder the tests ran on at neither: it doesn't count.
git push -q -f origin "${first}:main"
early=$(head_on "${first}" src/share/ledger.rs)
ahead=$(head_on "${first}" src/share/exchange.rs)
moved=$(lands "${first}" "${ahead}")
joined=$(lands "${moved}" "${early}")
if git diff --quiet "${early}" "${joined}" -- src/share; then
  echo "FAIL the merge of the case below holds another src/share than its head" >&2
  failed=1
fi
after=$(head_on "${joined}" src/share/exchange.rs)
fell=$(lands "${joined}" "${after}")
rise=$(taken_back "${fell}" "${fell}")
rise_tip=$(laid "${fell}" "${rise}")
pass "${rise_tip}"
expect refuses "${rise_tip}" \
  "${rise:0:12} says it takes back ${fell:0:12}, ${came_to} ${joined:0:12}, ${unkept} ${first:0:12}" \
  "a taking back to a folder a merge joined, which no head brought whole, owes the tests"
# Tests kept at the head it joined ran on another folder; kept at
# the merge itself, as a set of main's checks keeps them, they ran
# on exactly it.
tests_kept "${early}"
expect refuses "${rise_tip}" \
  "${rise:0:12} says it takes back ${fell:0:12}, ${came_to} ${joined:0:12}, ${unkept} ${first:0:12}" \
  "nor do tests kept at the head it joined answer for the folder"
tests_kept "${joined}"
expect merges "${rise_tip}" \
  "${came} ${joined:0:12}, ${kept_at} ${joined:0:12}, ${unleft} ${first:0:12}" \
  "tests kept at the merge itself do"
# A train tested at its tip alone, its second head building on its
# first: nothing ran the tests on what the inner merge holds, though
# it holds the folder as its head does.
git push -q -f origin "${first}:main"
lower=$(head_on "${first}" src/share/ledger.rs)
inside=$(lands "${first}" "${lower}")
pass "${lower}"
upper=$(head_on "${inside}" src/share/exchange.rs)
built=$(lands "${inside}" "${upper}")
pass "${upper}"
pass "${built}"
tests_kept "${built}"
down=$(taken_back "${built}" "${built}")
down_tip=$(laid "${built}" "${down}")
pass "${down_tip}"
expect refuses "${down_tip}" \
  "${down:0:12} says it takes back ${built:0:12}, ${came_to} ${inside:0:12}, ${unkept} ${first:0:12}" \
  "a taking back to the inner merge of a train tested at its tip alone owes the tests"
tests_kept "${lower}"
expect merges "${down_tip}" \
  "${came} ${inside:0:12}, ${kept_at} ${lower:0:12}, ${unleft} ${first:0:12}" \
  "and owes none once they are kept at the head that merge laid"
# Main gone back from that train's folder to green's in one commit,
# past the folder it held just before: taking that back lays the
# train's folder again, which main left, however its tests are kept.
git checkout -q -B head "${built}"
git checkout -q "${first}" -- src/share
git commit -q -m "src/share as green holds it"
bare=$(git rev-parse HEAD)
gone=$(lands "${built}" "${bare}")
regain=$(taken_back "${gone}" "${gone}")
regain_tip=$(laid "${gone}" "${regain}")
pass "${regain_tip}"
expect refuses "${regain_tip}" \
  "${regain:0:12} says it takes back ${gone:0:12}, ${other} ${built:0:12}" \
  "a taking back to a folder main left for one it held two before owes the tests"
# Nor one a merge of more than two brought, which this gate never
# lets land, so nothing asked the tests of it.
git push -q -f origin "${first}:main"
calm=$(head_on "${first}" src/other.rs)
tree=$(git merge-tree --write-tree --no-messages "${calm}" "${whole}")
three=$(git commit-tree "${tree%%$'\n'*}" -p "${first}" -p "${whole}" -p "${calm}" -m three)
git push -q -f origin "${three}:main"
sore=$(head_on "${three}" src/share/ledger.rs)
ache=$(lands "${three}" "${sore}")
ease=$(taken_back "${ache}" "${ache}")
ease_tip=$(laid "${ache}" "${ease}")
pass "${ease_tip}"
expect refuses "${ease_tip}" \
  "${ease:0:12} says it takes back ${ache:0:12}, ${came_to} ${three:0:12}, ${unkept} ${first:0:12}" \
  "a taking back to a folder a merge of three brought owes the tests"
# Nor a folder main held only under green, though a head that main
# holds off its own line since green holds the same.
git push -q -f origin "${hurt}:main"
git push -q -f origin "${hurt}:refs/heads/green"
aside=$(head_on "${stands}" src/other.rs)
beside=$(lands "${hurt}" "${aside}")
under=$(taken_back "${beside}" "${hurt}")
under_tip=$(laid "${beside}" "${under}")
pass "${under_tip}"
if ! git diff --quiet "${aside}" "${under_tip}" -- src/share; then
  echo "FAIL the head off main's line below holds src/share as the tip does" >&2
  failed=1
fi
expect refuses "${under_tip}" \
  "${under:0:12} says it takes back ${hurt:0:12}, yet that leaves ${named} other than main has held it since green, at ${hurt:0:12}" \
  "a taking back to a folder main held only under green owes the tests"
git push -q -f origin "${broke}:main"
git push -q -f origin "${first}:refs/heads/green"
# A git that fails reading what a commit holds there has said
# nothing of where main stood, so the gate judges nothing.
cat > "${work}/failing-git/git" << EOF_GIT
#!${BASH}
if [[ " \$* " == *" ls-tree ${broke} -- src/share "* ]]; then
  echo "fatal: the objects can't be read" >&2
  exit 128
fi
exec "${real_git}" "\$@"
EOF_GIT
git push -q -f origin "${undo}:main"
PATH="${work}/failing-git:${PATH}" expect "ends 4" "${forth_tip}" \
  "git couldn't read ${named} at ${broke:0:12}" \
  "a git that fails reading a folder main held is no yes and no refusal"
git push -q -f origin "${broke}:main"
# The id git gives a patch is blind to where its lines lie, so a
# break's own lines laid a second time elsewhere, between the same
# lines, read as the break: a head that lays such a copy and takes
# the break itself out by hand, under the copy's name, went back
# from the break, and the way back to it pays.
git checkout -q -B head "${plinthed}"
printf '%s\n' a b c d e f a b c d e f > src/share/rows.rs
git add src/share/rows.rs
rows=$(commit "rows, twice over")
rowed=$(lands "${plinthed}" "${rows}")
git checkout -q -B head "${rowed}"
printf '%s\n' a b c snag d e f a b c d e f > src/share/rows.rs
git add src/share/rows.rs
gap=$(commit "a snag among the first rows")
tests_kept "${gap}"
gapped=$(lands "${rowed}" "${gap}")
git checkout -q -B head "${gapped}"
printf '%s\n' a b c snag d e f a b c snag d e f > src/share/rows.rs
git add src/share/rows.rs
twin=$(commit "a snag among the second rows")
printf '%s\n' a b c d e f a b c snag d e f > src/share/rows.rs
git add src/share/rows.rs
git commit -q -m "Take the first snag out" -m "This reverts commit ${twin}."
drift=$(git rev-parse HEAD)
its=$(git diff-tree -p "${rowed}" "${gap}" -- src/share | git patch-id --verbatim)
copy=$(git diff-tree -p "${gapped}" "${twin}" -- src/share | git patch-id --verbatim)
if [[ ${its%% *} != "${copy%% *}" ]]; then
  echo "FAIL the copy of the cases below has the id git gives the break's patch" >&2
  failed=1
fi
tests_kept "${drift}"
drifted=$(lands "${gapped}" "${drift}")
undrift=$(taken_back "${drifted}" "${drifted}")
undrift_tip=$(laid "${drifted}" "${undrift}")
pass "${undrift_tip}"
expect refuses "${undrift_tip}" \
  "${undrift:0:12} says it takes back ${drifted:0:12}, ${other} ${gapped:0:12}" \
  "a break taken out by hand under the name of its lines laid again elsewhere counts"
git checkout -q -B head "${twin}"
printf '%s\n' a b c d e f a b c snag d e f > src/share/rows.rs
git add src/share/rows.rs
git commit -q -m "Take the first snag out" \
  -m "This reverts commit 0123456789012345678901234567890123456789."
waft=$(git rev-parse HEAD)
tests_kept "${waft}"
wafted=$(lands "${gapped}" "${waft}")
unwaft=$(taken_back "${wafted}" "${wafted}")
unwaft_tip=$(laid "${wafted}" "${unwaft}")
pass "${unwaft_tip}"
expect refuses "${unwaft_tip}" \
  "${unwaft:0:12} says it takes back ${wafted:0:12}, ${other} ${gapped:0:12}" \
  "and so does one under a name no commit bears"
# A slip taken back after a line six lines off changed is its
# commit's undoing by the three lines git keeps either side, and
# is spared; a shell that has git keep ten changes nothing of it.
git checkout -q -B head "${gapped}"
echo "a slip" >> src/share/rows.rs
git add src/share/rows.rs
ten_slip=$(commit "a slip, six lines after a line about to change")
printf '%s\n' a b c snag d e f A b c d e f "a slip" > src/share/rows.rs
git add src/share/rows.rs
git commit -q -m "a line six lines before the slip, changed"
git revert --no-edit "${ten_slip}" > /dev/null
echo "and what was meant" >> src/share/exchange.rs
git add src/share/exchange.rs
ten=$(commit "what was meant, after a slip far from a line that changed")
ten_in=$(lands "${gapped}" "${ten}")
unten=$(taken_back "${ten_in}" "${ten_in}")
unten_tip=$(laid "${ten_in}" "${unten}")
pass "${unten_tip}"
words="${came} ${gapped:0:12}, ${kept_at} ${gap:0:12}, ${unleft} ${first:0:12}"
expect merges "${unten_tip}" "${words}" \
  "a slip taken back after a line six lines off changed is spared"
GIT_DIFF_OPTS=--unified=10 expect merges "${unten_tip}" "${words}" \
  "and is where the shell has git keep ten lines beside a change"
# Nor do attributes that have git merge no file by its lines, in
# the checkout or in the seat's own file, nor a seat that signs
# each commit by a key it hasn't, nor one with no name to commit
# by: nothing made to judge an undoing bears a seat's settings.
echo "*.rs -merge" > .gitattributes
expect merges "${unten_tip}" "${words}" \
  "and is where the checkout's attributes have git merge no file by its lines"
rm .gitattributes
echo "*.rs -merge" > "${work}/attributes"
printf '%s\n' '[core]' "  attributesFile = ${work}/attributes" > "${work}/unmerged"
GIT_CONFIG_GLOBAL="${work}/unmerged" expect merges "${unten_tip}" "${words}" \
  "and where the seat's own attributes do"
printf '%s\n' '[commit]' '  gpgSign = true' '[gpg]' '  program = false' \
  > "${work}/signs"
GIT_CONFIG_GLOBAL="${work}/signs" expect merges "${unten_tip}" "${words}" \
  "and on a seat that signs each commit by a key it hasn't"
GIT_AUTHOR_NAME="" GIT_COMMITTER_NAME="" expect merges "${unten_tip}" "${words}" \
  "and on a seat with no name to commit by"
# Nor is the driver git merges by the seat's to name: one that has
# git merge every file as bytes, where a file both sides changed
# clashes whatever its lines, changes nothing of it.
printf '%s\n' '[merge]' '  default = binary' > "${work}/bytes"
GIT_CONFIG_GLOBAL="${work}/bytes" expect merges "${unten_tip}" "${words}" \
  "and on a seat that has git merge every file as bytes"
# A slip taken back after a line two lines off changed counts,
# whether that line's letters changed or only its spaces: git's id
# of a patch is asked of the lines kept beside a change as they
# stand. The merge of three alone would spare both, since a change
# two lines off clashes with nothing; an id that left spaces out
# would spare the second, and one of no kept lines the first.
near_in=""
near_un=""
near_tip=""
# A head on `gapped` that lays a slip under its rows, lays the rows
# as `$2` on hold them with the slip under, takes the slip back by
# git's own line and lands, `$1` saying what changed: main's taking
# back of that landing is left in `near_un`, laid as `near_tip` on
# the landing, `near_in`.
slip_near() {
  local slip meant
  git checkout -q -B head "${gapped}"
  echo "a slip" >> src/share/rows.rs
  git add src/share/rows.rs
  slip=$(commit "a slip, two lines after $1")
  printf '%s\n' "${@:2}" "a slip" > src/share/rows.rs
  git add src/share/rows.rs
  git commit -q -m "$1"
  git revert --no-edit "${slip}" > /dev/null
  echo "and what was meant, after $1" >> src/share/exchange.rs
  git add src/share/exchange.rs
  meant=$(commit "what was meant, after $1")
  near_in=$(lands "${gapped}" "${meant}")
  near_un=$(taken_back "${near_in}" "${near_in}")
  near_tip=$(laid "${near_in}" "${near_un}")
  pass "${near_tip}"
}
slip_near "a line whose letters changed" a b c snag d e f a b c d E f
expect refuses "${near_tip}" \
  "${near_un:0:12} says it takes back ${near_in:0:12}, ${other} ${gapped:0:12}" \
  "a slip taken back after the letters of a line two lines off changed counts"
GIT_DIFF_OPTS=--unified=0 expect refuses "${near_tip}" \
  "${near_un:0:12} says it takes back ${near_in:0:12}, ${other} ${gapped:0:12}" \
  "and does where the shell has git keep no line beside a change"
slip_near "a line whose spaces changed" a b c snag d e f a b c d "  e" f
expect refuses "${near_tip}" \
  "${near_un:0:12} says it takes back ${near_in:0:12}, ${other} ${gapped:0:12}" \
  "and so does one taken back after only the spaces of that line changed"
# Nor does the copy come out of the break's place once the line
# after the copy has changed: a patch lays wherever its lines fit,
# and the copy's fit only where the break lies, but the copy is
# taken out where it was made, which clashes, so it counts.
git checkout -q -B head "${twin}"
printf '%s\n' a b c snag d e f a b c snag D e f > src/share/rows.rs
git add src/share/rows.rs
git commit -q -m "the line after the copy, changed"
printf '%s\n' a b c d e f a b c snag D e f > src/share/rows.rs
git add src/share/rows.rs
git commit -q -m "Take the first snag out" -m "This reverts commit ${twin}."
nigh=$(git rev-parse HEAD)
copy=$(git diff-tree -p "${nigh}" "${nigh}^" -- src/share | git patch-id --verbatim)
if [[ ${its%% *} != "${copy%% *}" ]]; then
  echo "FAIL the taking out of the case below has the id git gives the break's patch" >&2
  failed=1
fi
tests_kept "${nigh}"
nighed=$(lands "${gapped}" "${nigh}")
unnigh=$(taken_back "${nighed}" "${nighed}")
unnigh_tip=$(laid "${nighed}" "${unnigh}")
pass "${unnigh_tip}"
expect refuses "${unnigh_tip}" \
  "${unnigh:0:12} says it takes back ${nighed:0:12}, ${other} ${gapped:0:12}" \
  "a break taken out under the name of a copy whose own neighbour changed counts"
# And a patch that strays counts what it shouldn't: a slip whose
# lines, with those beside them, a later commit laid a second time
# nearer the line the patch names comes out of the copy as a
# patch, which leaves no undoing, though git took it back where
# it was made. That is the commit's exact undoing, and is spared.
git checkout -q -B head "${gapped}"
printf '%s\n' a b c snag d e f a b "a slip" c d e f > src/share/rows.rs
git add src/share/rows.rs
rhyme_slip=$(commit "a slip, between lines about to lie elsewhere too")
printf '%s\n' f a b "a slip" c d e a b c snag d e f a b "a slip" c d e f \
  > src/share/rows.rs
git add src/share/rows.rs
git commit -q -m "the slip and the lines beside it, laid above as well"
git revert --no-edit "${rhyme_slip}" > /dev/null
printf '%s\n' f a b "a slip" c d e a b c snag d e f a b c d e f > "${work}/rhymed"
if ! cmp -s src/share/rows.rs "${work}/rhymed"; then
  echo "FAIL the taking back of the case below leaves the copy laid above alone" >&2
  failed=1
fi
echo "and what was meant" >> src/share/exchange.rs
git add src/share/exchange.rs
rhyme=$(commit "what was meant, after a slip whose lines lie twice")
rhymed=$(lands "${gapped}" "${rhyme}")
unrhyme=$(taken_back "${rhymed}" "${rhymed}")
unrhyme_tip=$(laid "${rhymed}" "${unrhyme}")
pass "${unrhyme_tip}"
expect merges "${unrhyme_tip}" \
  "${came} ${gapped:0:12}, ${kept_at} ${gap:0:12}, ${unleft} ${first:0:12}" \
  "a slip taken back by git where a copy of its lines lies nearer is spared"
# Nor is a slip spared that its head took out by hand, another
# line changed beside, where a later commit of the head takes a
# copy of its lines out under its name. The two patches are alike;
# but the slip taken out of the folder as that commit's parent
# holds it, where it lies no more, leaves that folder as it is,
# which isn't what the commit leaves, so it counts.
git checkout -q -B head "${gapped}"
printf '%s\n' a b c snag d e f a b "a slip" c d e f > src/share/rows.rs
git add src/share/rows.rs
twice_slip=$(commit "a slip, about to lie twice and come out by hand")
printf '%s\n' f a b "a slip" c d e a b c snag d e f a b "a slip" c d e f \
  > src/share/rows.rs
git add src/share/rows.rs
git commit -q -m "the slip and the lines beside it, laid above as well"
printf '%s\n' f a b "a slip" c d e a b c snag d e f a b c d e f > src/share/rows.rs
echo "and a line beside" >> src/share/exchange.rs
git add src/share/rows.rs src/share/exchange.rs
git commit -q -m "the slip out by hand, a line changed beside"
printf '%s\n' f a b c d e a b c snag d e f a b c d e f > src/share/rows.rs
git add src/share/rows.rs
git commit -q -m "Take the slip out" -m "This reverts commit ${twice_slip}."
untwice=$(git rev-parse HEAD)
slipped=$(git diff-tree -p "${twice_slip}^" "${twice_slip}" -- src/share |
  git patch-id --verbatim)
copy=$(git diff-tree -p "${untwice}" "${untwice}^" -- src/share | git patch-id --verbatim)
if [[ ${slipped%% *} != "${copy%% *}" ]]; then
  echo "FAIL the taking out of the case below has the id git gives the slip's patch" >&2
  failed=1
fi
echo "and what was meant" >> src/share/exchange.rs
git add src/share/exchange.rs
twice=$(commit "what was meant, after a slip out by hand and its copy")
twiced=$(lands "${gapped}" "${twice}")
untwiced=$(taken_back "${twiced}" "${twiced}")
untwiced_tip=$(laid "${twiced}" "${untwiced}")
pass "${untwiced_tip}"
expect refuses "${untwiced_tip}" \
  "${untwiced:0:12} says it takes back ${twiced:0:12}, ${other} ${gapped:0:12}" \
  "a slip out by hand, then a copy of it out under its name, counts"
# Lines a head takes out by hand and lays again by git's own line
# were the folder's before the head: the laying is spared, having
# taken nothing, but a later head that takes the laying back takes
# them out of the folder, and is no change laid since.
git checkout -q -B head "${chipped}"
echo "an exchange" > src/share/exchange.rs
git add src/share/exchange.rs
git commit -q -m "a line out by hand"
hewn=$(git rev-parse HEAD)
git revert --no-edit "${hewn}" > /dev/null
rehewn=$(git rev-parse HEAD)
echo "and other code" >> src/other.rs
git add src/other.rs
pore=$(commit "other code, beside a line out by hand and laid again")
pored=$(lands "${chipped}" "${pore}")
if ! git diff --quiet "${chipped}" "${pored}" -- src/share; then
  echo "FAIL the merge of the case below leaves src/share as main held it" >&2
  failed=1
fi
git checkout -q -B head "${pored}"
git revert --no-edit "${rehewn}" > /dev/null
shear=$(git rev-parse HEAD)
sheared=$(lands "${pored}" "${shear}")
remend=$(head_on "${sheared}" src/share/exchange.rs)
remendn=$(lands "${sheared}" "${remend}")
unhew=$(taken_back "${remendn}" "${chipped}")
unhew_tip=$(laid "${remendn}" "${unhew}")
pass "${unhew_tip}"
words="${unhew:0:12} says it takes back ${chipped:0:12}, ${other} ${plinthed:0:12},"
words+=" by ${shear:0:12}, a taking back ${sheared:0:12} brought,"
expect refuses "${unhew_tip}" "${words}" \
  "a line out by hand, laid again, and the laying taken back is main going back from it"
# The laying may be by hand, with a line two off spaced anew before
# it: the laying is found by its lines as they stand, spaces and
# all, but the taking out before it is known by its letters alone,
# so the laying taken back counts all the same, whatever a seat
# has git make its ids of.
seam=$(head_on "${gapped}" src/share/ledger.rs)
seamed=$(lands "${gapped}" "${seam}")
git checkout -q -B head "${seamed}"
printf '%s\n' a b c d e f a b c d e f > src/share/rows.rs
git add src/share/rows.rs
git commit -q -m "a row out by hand"
printf '%s\n' a b c d "  e" f a b c d e f > src/share/rows.rs
git add src/share/rows.rs
git commit -q -m "a row two off spaced anew"
printf '%s\n' a b c snag d "  e" f a b c d e f > src/share/rows.rs
git add src/share/rows.rs
git commit -q -m "the row laid again by hand"
restitch=$(git rev-parse HEAD)
echo "and other code" >> src/other.rs
git add src/other.rs
strew=$(commit "other code, beside a row out by hand and laid again")
strewn=$(lands "${seamed}" "${strew}")
git checkout -q -B head "${strewn}"
git revert --no-edit "${restitch}" > /dev/null
reap=$(git rev-parse HEAD)
reaped=$(lands "${strewn}" "${reap}")
git checkout -q -B head "${reaped}"
printf '%s\n' a b c snag d e f a b c d e f > src/share/rows.rs
git add src/share/rows.rs
resow=$(commit "the rows as they stood")
resown=$(lands "${reaped}" "${resow}")
if ! git diff --quiet "${seamed}" "${resown}" -- src/share; then
  echo "FAIL the merge of the case below leaves src/share as main held it" >&2
  failed=1
fi
unseam=$(taken_back "${resown}" "${seamed}")
unseam_tip=$(laid "${resown}" "${unseam}")
pass "${unseam_tip}"
words="${unseam:0:12} says it takes back ${seamed:0:12}, ${other} ${gapped:0:12},"
words+=" by ${reap:0:12}, a taking back ${reaped:0:12} brought,"
expect refuses "${unseam_tip}" "${words}" \
  "a line out by hand, laid again by hand past one spaced anew, and that taken back counts"
GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=patchid.verbatim GIT_CONFIG_VALUE_0=true \
  expect refuses "${unseam_tip}" "${words}" \
  "and does where a seat has git make every id of a patch as it stands"
# It is the commits' own order that says which is the older, not
# their clocks: a line taken out by hand by a clock years ahead of
# the commit that laid it again, on another line of the head's, is
# found under it all the same, and the laying taken back counts.
git checkout -q -B head "${chipped}"
echo "an exchange" > src/share/exchange.rs
git add src/share/exchange.rs
GIT_COMMITTER_DATE=2030-01-01T00:00:00Z git commit -q -m "a line out by hand, by a clock ahead"
fore=$(git rev-parse HEAD)
GIT_COMMITTER_DATE=2001-01-01T00:00:00Z git revert --no-edit "${fore}" > /dev/null
aft=$(git rev-parse HEAD)
git checkout -q -B head "${fore}"
echo "and other code" >> src/other.rs
git add src/other.rs
GIT_COMMITTER_DATE=2031-01-01T00:00:00Z git commit -q -m "other code, by a clock further ahead"
GIT_COMMITTER_DATE=2032-01-01T00:00:00Z git merge -q --no-edit "${aft}"
clocks=$(git rev-parse HEAD)
clocked=$(lands "${chipped}" "${clocks}")
if ! git diff --quiet "${chipped}" "${clocked}" -- src/share; then
  echo "FAIL the merge of the case below leaves src/share as main held it" >&2
  failed=1
fi
git checkout -q -B head "${clocked}"
git revert --no-edit "${aft}" > /dev/null
tick=$(git rev-parse HEAD)
ticked=$(lands "${clocked}" "${tick}")
retick=$(head_on "${ticked}" src/share/exchange.rs)
reticked=$(lands "${ticked}" "${retick}")
untick=$(taken_back "${reticked}" "${chipped}")
untick_tip=$(laid "${reticked}" "${untick}")
pass "${untick_tip}"
words="${untick:0:12} says it takes back ${chipped:0:12}, ${other} ${plinthed:0:12},"
words+=" by ${tick:0:12}, a taking back ${ticked:0:12} brought,"
expect refuses "${untick_tip}" "${words}" \
  "a line out by hand by a clock ahead of its laying again is found under it"
# A merge that leaves the folder as main held it is read all the
# same: a head cut before the folder came to stand so, which took
# back a commit of its own there, can't be told from one that took
# back a twin of a change main holds, whatever its merge left.
git checkout -q -B head "${hushed}"
echo "a lapse" >> src/share/ledger.rs
git add src/share/ledger.rs
stroll=$(commit "a lapse, cut before")
git revert --no-edit "${stroll}" > /dev/null
unstroll=$(git rev-parse HEAD)
echo "and other code" >> src/other.rs
git add src/other.rs
roam=$(commit "other code, beside a lapse taken back, cut before")
roamed=$(lands "${chipped}" "${roam}")
if ! git diff --quiet "${chipped}" "${roamed}" -- src/share; then
  echo "FAIL the merge of the case below leaves src/share as main held it" >&2
  failed=1
fi
unroam=$(taken_back "${roamed}" "${chipped}")
unroam_tip=$(laid "${roamed}" "${unroam}")
pass "${unroam_tip}"
words="${unroam:0:12} says it takes back ${chipped:0:12}, ${other} ${plinthed:0:12},"
words+=" by ${unstroll:0:12}, a taking back ${roamed:0:12} brought,"
expect refuses "${unroam_tip}" "${words}" \
  "a merge that left the folder be, from a head cut before it came, is read all the same"
# A taking back that lands while main still holds the folder as it
# came is held against the last main to hold it so, not the first:
# a break taken back and laid again in one head, and the laying
# taken back by the next, is main going back from the folder the
# first head left as it was.
tests_kept "${chip}"
git push -q -f origin "${culled}:main"
recull=$(taken_back "${culled}" "${culled}")
recull_tip=$(laid "${culled}" "${recull}")
pass "${recull_tip}"
words="${recull:0:12} says it takes back ${culled:0:12}, ${other} ${chipped:0:12},"
words+=" by ${cull:0:12}, a taking back ${culled:0:12} brought,"
expect refuses "${recull_tip}" "${words}" \
  "a laying taken back that the last main to hold the folder held counts by its name"
# A slip taken back after the line beside it changed is held
# against its commit with those lines beside both, so it isn't
# found, and counts.
git checkout -q -B head "${plinthed}"
echo "a slip" >> src/share/ledger.rs
git add src/share/ledger.rs
slid=$(commit "a slip, beside a line about to change")
printf '%s\n' "a ledger, said anew" "a slip" > src/share/ledger.rs
git add src/share/ledger.rs
commit "the ledger said anew" > /dev/null
echo "a ledger, said anew" > src/share/ledger.rs
git add src/share/ledger.rs
git commit -q -m "Take a slip back" -m "This reverts commit ${slid}."
echo "and what was meant" >> src/share/exchange.rs
git add src/share/exchange.rs
shuffle=$(commit "what was meant, after a slip beside a line that changed")
tests_kept "${shuffle}"
shuffled=$(lands "${plinthed}" "${shuffle}")
settle=$(taken_back "${shuffled}" "${shuffled}")
settle_tip=$(laid "${shuffled}" "${settle}")
pass "${settle_tip}"
expect refuses "${settle_tip}" \
  "${settle:0:12} says it takes back ${shuffled:0:12}, ${other} ${plinthed:0:12}" \
  "a slip taken back after the line beside it changed counts"
# It counts the same where the shell has git keep no lines beside
# a change, which makes the two patches read alike.
GIT_DIFF_OPTS=--unified=0 expect refuses "${settle_tip}" \
  "${settle:0:12} says it takes back ${shuffled:0:12}, ${other} ${plinthed:0:12}" \
  "and does where the shell has git keep no lines beside a change"
# The id git gives a patch where it isn't asked for the lines as
# they stand leaves spaces out, so a slip taken back after its
# spaces changed reads as its undoing by that id; but it doesn't
# come out of the folder as the taking back's parent holds it, so
# it counts.
git checkout -q -B head "${plinthed}"
echo "a slip" >> src/share/ledger.rs
git add src/share/ledger.rs
dent=$(commit "a slip, about to be spaced")
printf '%s\n' "a ledger" "    a  slip" > src/share/ledger.rs
git add src/share/ledger.rs
commit "the slip spaced" > /dev/null
echo "a ledger" > src/share/ledger.rs
git add src/share/ledger.rs
git commit -q -m "Take a slip back" -m "This reverts commit ${dent}."
undent=$(git rev-parse HEAD)
its=$(git diff-tree -p "${plinthed}" "${dent}" -- src/share | git patch-id --stable)
copy=$(git diff-tree -p "${undent}" "${undent}^" -- src/share | git patch-id --stable)
if [[ ${its%% *} != "${copy%% *}" ]]; then
  echo "FAIL the slip of the case below has one id by git, spaced or not" >&2
  failed=1
fi
echo "and what was meant" >> src/share/exchange.rs
git add src/share/exchange.rs
spaced=$(commit "what was meant, after a slip whose spaces changed")
tests_kept "${spaced}"
spaced_in=$(lands "${plinthed}" "${spaced}")
unspace=$(taken_back "${spaced_in}" "${spaced_in}")
unspace_tip=$(laid "${spaced_in}" "${unspace}")
pass "${unspace_tip}"
expect refuses "${unspace_tip}" \
  "${unspace:0:12} says it takes back ${spaced_in:0:12}, ${other} ${plinthed:0:12}" \
  "a slip taken back after its spaces changed counts"
# And it counts on a seat whose git is set to lay a patch whatever
# its spaces, which no taking out here reads.
printf '%s\n' '[apply]' '  ignoreWhitespace = change' '  whitespace = fix' \
  > "${work}/spaces"
GIT_CONFIG_GLOBAL="${work}/spaces" expect refuses "${unspace_tip}" \
  "${unspace:0:12} says it takes back ${spaced_in:0:12}, ${other} ${plinthed:0:12}" \
  "and does on a seat whose git lays a patch whatever its spaces"
# What the shell tells git of the lines a patch keeps, or of how a
# path is matched, changes nothing of a slip spared.
git push -q -f origin "${wobbled}:main"
spared="${came} ${plinthed:0:12}, ${kept_at} ${plinth:0:12}, ${unleft} ${first:0:12}"
GIT_DIFF_OPTS=--unified=0 expect merges "${steady_tip}" "${spared}" \
  "a head's own slip taken back is spared whatever lines the shell has git keep"
GIT_LITERAL_PATHSPECS=1 expect merges "${steady_tip}" "${spared}" \
  "and where the shell has git match a path by its letters alone"
GIT_NOGLOB_PATHSPECS=1 expect merges "${steady_tip}" "${spared}" \
  "or read no pattern"
GIT_GLOB_PATHSPECS=1 expect merges "${steady_tip}" "${spared}" \
  "or stop a star at a folder's edge"
GIT_ICASE_PATHSPECS=1 expect merges "${steady_tip}" "${spared}" \
  "or match a path whatever its case"
git push -q -f origin "${broke}:main"
# A git that fails reading green has said neither, so the gate judges
# nothing.
cat > "${work}/failing-git/git" << EOF_GIT
#!${BASH}
if [[ " \$* " == *" ls-remote "* ]]; then
  echo "fatal: the remote can't be read" >&2
  exit 128
fi
exec "${real_git}" "\$@"
EOF_GIT
PATH="${work}/failing-git:${PATH}" expect "ends 4" "${back_tip}" \
  "git couldn't read origin's branch green" \
  "a git that fails reading green is no yes and no refusal"

finish
