#!/usr/bin/env bash
# The merge gate's cases, each in a repository of its own made here: a
# head that holds main merges once every check a merge waits for passed
# at it, and one that doesn't hold main, or lacks such a check there, or
# raises a count that only falls, is refused, saying why; and main may be
# taken once the checks left for it passed there too. A rise in what
# waits has cases of its own, in merge-gate-rise-test.sh, and the merge
# train its own, in merge-train-test.sh.
#
#   merge-gate-test.sh GATE COUNTS
set -euo pipefail

usage="merge-gate-test.sh GATE COUNTS"
gate=$(realpath "${1:?Name the gate: ${usage}}")
counts=$(realpath "${2:?Name the counts: ${usage}}")
# shellcheck source=scripts/gate-test-kit.sh
source "$(dirname "${BASH_SOURCE[0]}")/gate-test-kit.sh"

git init -q --bare -b main "${work}/origin.git"
git clone -q "${work}/origin.git" "${work}/tree" 2> /dev/null
cd "${work}/tree"
# Main holds the counts' rule and a list with one suppression waiting.
mkdir nix src
cp "${counts}" nix/counts.sh
echo '#[allow(dead_code)]' > src/old.rs
printf '%s\n' "# Waiting." "src/old.rs 1" > nix/suppressions-waiting.txt
git add nix src
first=$(commit first)
git push -q origin HEAD:main
head=$(commit head)

pass_as_main "${head}"
expect merges "${head}" "No Mac built it" \
  "a head on main with every check passed there merges"
echo '{"check":"checks.aarch64-darwin.mycelium","dir":null}' \
  >> "${MERGE_GATE_PASSED}/${head}"
expect merges "${head}" "a Mac built it" "a Mac's build is said"

# A merge waits for every check but the tests in a debug build and the
# release builds with theirs, which are left for main, and named so they
# aren't forgotten.
left=$(printf ' checks.x86_64-linux.%s' "${left_for_main[@]}")
left=${left# }
code=0
said=$(bash "${gate}" "${head}" 2>&1) || code=$?
if ((code != 0)) || [[ ${said} == *"once it's main"* ]]; then
  echo "FAIL a head with every check passed merges, asked for nothing more: ${said}" >&2
  failed=1
fi
# As a head arrives: a train's tip is built on the checks a merge waits
# for and no others.
pass "${head}"
expect merges "${head}" "once it's main, build ${left} there" \
  "a head lacking only the checks left for main merges, naming them"
for check in "${waited_for[@]}"; do
  pass "${head}" "${check}"
  expect refuses "${head}" "checks.x86_64-linux.${check}. Build" \
    "a head lacking ${check} alone, which a merge waits for, is refused, naming it"
done
for check in "${left_for_main[@]}"; do
  pass_as_main "${head}" "${check}"
  expect merges "${head}" "once it's main, build checks.x86_64-linux.${check} there" \
    "a head lacking ${check} alone, which is left for main, merges, naming it"
done
rm "${MERGE_GATE_PASSED}/${head}"
expect refuses "${head}" "checks.x86_64-linux.mycelium-passes-clippy " \
  "a head nothing passed at is refused"
expect refuses "${head}" "as nix-offload there github:Jitsusama/mycelium/${head} checks." \
  "and the refusal names the commit to build, not the checkout"
pass_as_main "${first}"
expect refuses "${head}" "nothing kept in ${MERGE_GATE_PASSED} says" \
  "what passed at another commit doesn't count"

# Main as it landed may be taken, by a lock or a node, only once the checks
# left for it passed there too.
gate_flag=--after expect merges "${first}" \
  "a lock or a node may take it. No Mac built it, so no Mac takes it until" \
  "main with every check passed there may be taken, though by no Mac yet"
echo '{"check":"checks.aarch64-darwin.mycelium","dir":null}' \
  >> "${MERGE_GATE_PASSED}/${first}"
gate_flag=--after expect merges "${first}" "may take it, and a Mac built it" \
  "a Mac's build of main is said"
pass_as_main "${first}" mycelium-needs-no-libraries
gate_flag=--after expect refuses "${first}" \
  "checks.x86_64-linux.mycelium-needs-no-libraries. Build them at that commit, as nix-offload there github:Jitsusama/mycelium/${first} checks." \
  "main lacking a check left for it isn't to be taken, naming it and the commit to build"
for check in "${left_for_main[@]}"; do
  pass_as_main "${first}" "${check}"
  gate_flag=--after expect refuses "${first}" \
    "passed at ${first:0:12}: checks.x86_64-linux.${check}. Build" \
    "main lacking ${check} alone, which is left for it, isn't to be taken, naming it and no other"
  said=$(bash "${gate}" --after "${first}" 2>&1) || true
  if [[ ${said} != *"/${first} checks.x86_64-linux.${check}" ]]; then
    echo "FAIL main lacking ${check} alone is told to build that check and no other: ${said}" >&2
    failed=1
  fi
done
pass_as_main "${first}" mycelium-passes-clippy
gate_flag=--after expect refuses "${first}" "checks.x86_64-linux.mycelium-passes-clippy. Build" \
  "nor is main lacking a check its merge waited for"
# Main as it landed, on the checks a merge waits for alone, isn't to be
# taken yet, and the refusal names the four left for it and no other.
pass "${first}"
gate_flag=--after expect refuses "${first}" \
  "says these passed at ${first:0:12}: ${left}. Build them at that commit" \
  "main as a train lands it is no landing to take until the checks left for it ran there"
pass_as_main "${first}"
pass_as_main "${head}"
gate_flag=--after expect refuses "${head}" "isn't on main" \
  "a commit main doesn't hold is no landing to take"
rm "${MERGE_GATE_PASSED}/${head}"

# What is asked is said one way only, so a word out of place asks nothing
# rather than the weaker question.
asked_as() {
  local why=$1 said code=0
  shift
  said=$(bash "${gate}" "$@" 2>&1) || code=$?
  if ((code == 0)) ||
    [[ ${said} != *"merge-gate.sh SHA, or merge-gate.sh --after SHA; or ask for the checks by"* ]]; then
    echo "FAIL ${why}: it said, with ${code}: ${said}" >&2
    failed=1
  fi
}
asked_as "--after behind the commit is refused, not read as a merge" "${first}" --after
asked_as "a word past the commit is refused" --after "${first}" "${head}"
asked_as "a commit not named whole is refused" --after "${first:0:12}"
asked_as "nor is one to merge" "${first:0:12}"
asked_as "nothing named asks nothing"
asked_as "--after alone asks nothing" --after
asked_as "--after said twice is refused" --after --after "${first}"
asked_as "a name longer than a sha is refused" --after "${first}0"
asked_as "a sha in capitals is refused, since the keeper keeps none so" "${first^^}"

# The gate says its own lists, each check by its whole name, a line
# each, so whatever builds a tip or a main asks for what the gate asks
# and keeps no list of its own to fall behind. It reads no checkout to
# say them, so it answers from any folder, and says them where a
# builder reads them, with nothing said aside.
listed() {
  local why=$1 want=$2 said code=0
  shift 2
  said=$(cd / && bash "${gate}" "$@" 2> "${work}/listed-aside") || code=$?
  if ((code != 0)) || [[ ${said} != "${want}" || -s ${work}/listed-aside ]]; then
    echo "FAIL ${why}: it said, with ${code}: ${said} $(< "${work}/listed-aside")" >&2
    failed=1
  fi
}
waits=$(printf 'checks.x86_64-linux.%s\n' "${waited_for[@]}")
listed "--asks names each check a merge waits for and no other" "${waits}" --asks
listed "--asks --after names each check left for main and no other" "${left// /$'\n'}" \
  --asks --after
asked_as "--asks takes no commit" --asks "${first}"
asked_as "nor does --asks --after" --asks --after "${first}"
asked_as "--after ahead of --asks is refused" --after --asks
asked_as "--asks said twice is refused" --asks --asks
asked_as "--after said twice behind --asks is refused" --asks --after --after
asked_as "--asks behind its own --after is refused" --asks --after --asks
# A list left empty is no answer: ending well having named nothing is
# the end a builder would take for nothing to build.
sed '/^after=(/,/^)/{/^  /d;}' "${gate}" > "${work}/emptied.sh"
code=0
said=$(bash "${work}/emptied.sh" --asks --after 2>&1) || code=$?
if ((code == 0)) || [[ ${said} != *"merge-gate: the gate names no check"* ]]; then
  echo "FAIL a gate whose list is empty says so rather than name nothing:" \
    "it said, with ${code}: ${said}" >&2
  failed=1
fi

# A Mac asks the gate too, with the bash it ships, 3.2, which lacks what
# these name; on 5 December 2026 the gate's Mac line used one of them.
newer='\$\{[A-Za-z_]+(\^|,)|mapfile|readarray|declare -A|local -n|\|&|&>>'
if grep -nE "${newer}" "${gate}" >&2; then
  echo "FAIL the gate runs under the bash a Mac ships" >&2
  failed=1
fi

# A head off main holding each `path=text` named, with every check a
# merge waits for passed there, so only the counts can refuse it.
counted() {
  git checkout -q -B counted "${first}"
  local pair
  for pair in "$@"; do
    mkdir -p "$(dirname "${pair%%=*}")"
    printf '%s\n' "${pair#*=}" > "${pair%%=*}"
    git add "${pair%%=*}"
  done
  git commit -q -m counted
  local sha
  sha=$(git rev-parse HEAD)
  pass "${sha}"
  echo "${sha}"
}
loose='src/loose.rs=#[allow(dead_code)]'
sha=$(counted "${loose}")
expect refuses "${sha}" "src/loose.rs: 1, listed 0" \
  "a head that turns a lint off is refused by main's counts"
sha=$(counted "${loose}" "nix/suppressions-waiting.txt=src/loose.rs 1")
expect refuses "${sha}" "src/loose.rs 1, main has 0" \
  "a head that lists its own new suppression is refused"
sha=$(counted "${loose}" "nix/counts.sh=exit 0")
expect refuses "${sha}" "src/loose.rs: 1, listed 0" \
  "a head that loosens the counts' rule is judged by main's"
# A head that takes the rule away, or leaves a link or a folder in its
# place, which merged would leave main with no rule to judge the next head
# by.
git checkout -q -B counted "${first}"
git rm -q nix/counts.sh
git commit -q -m dropped
sha=$(git rev-parse HEAD)
pass "${sha}"
expect refuses "${sha}" "doesn't keep nix/counts.sh as a file" \
  "a head that takes the counts' rule away is refused"
ln -s ../said nix/counts.sh
git add nix/counts.sh
git commit -q -m linked
sha=$(git rev-parse HEAD)
pass "${sha}"
expect refuses "${sha}" "doesn't keep nix/counts.sh as a file" \
  "a head that turns the counts' rule into a link is refused"
git rm -q nix/counts.sh
mkdir nix/counts.sh
echo 'exit 0' > nix/counts.sh/rule
git add nix/counts.sh
git commit -q -m folder
sha=$(git rev-parse HEAD)
pass "${sha}"
expect refuses "${sha}" "doesn't keep nix/counts.sh as a file" \
  "a head that puts a folder where the counts' rule was is refused"
# The gate run from a folder below the top reads the rule and the whole
# tree where they are, and the kept checks where it was told.
fine=$(counted 'src/fine.rs=fn fine() {}')
elsewhere=$(counted 'tools/loose.rs=#[allow(dead_code)]')
cd src
expect merges "${fine}" "holds main" "the gate run from a folder below the top finds the rule"
MERGE_GATE_PASSED=../../passed expect merges "${fine}" "holds main" \
  "the kept checks named from a folder below the top are read from there"
expect refuses "${elsewhere}" "tools/loose.rs: 1, listed 0" \
  "the gate run from a folder below the top counts the whole tree"
cd ..
sha=$(counted "nix/suppressions-waiting.txt=src/main.rs many")
expect refuses "${sha}" "is not a path and a count above 0" \
  "a list line whose count isn't a number is refused"
sha=$(counted "nix/suppressions-waiting.txt=src/old.rs")
expect refuses "${sha}" "is not a path and a count above 0" \
  "a suppression line with no count is refused, as the counts refuse it"
sha=$(counted "nix/suppressions-waiting.txt=src/old.rs 1 2")
expect refuses "${sha}" "is not a path and a count above 0" \
  "a suppression line of three fields is refused"
sha=$(counted $'src/old.rs=#[allow(dead_code)]\n#[allow(unused)]' \
  "nix/suppressions-waiting.txt=src/old.rs 2")
expect refuses "${sha}" "src/old.rs 2, main has 1" \
  "a count raised above main's own is refused"
sha=$(counted $'nix/suppressions-waiting.txt=src/old.rs 1\n  # It waits on its owner.')
expect merges "${sha}" "holds main" \
  "an indented comment in a list is skipped, as the counts skip it"
sha=$(counted "src/old.rs=fn old() {}" "nix/suppressions-waiting.txt=# Waiting.")
expect merges "${sha}" "holds main" \
  "a head that fixes a suppression and takes its line off merges"
sha=$(counted "${loose}" ".gitattributes=*.rs working-tree-encoding=UTF-16LE")
expect refuses "${sha}" "src/loose.rs: 1, listed 0" \
  "a file is read as its blob, whatever encoding the head asks"
# Under that encoding git takes the file for changed, so it's left by force.
git checkout -q -f "${first}"
# A long file its head lists in a list main lacks, which main's counts
# alone would pass.
git checkout -q -B counted "${first}"
mkdir -p src
awk 'BEGIN { for (n = 1; n <= 801; n++) print "// line " n }' > src/long.rs
echo src/long.rs > nix/long-files-waiting.txt
git add src/long.rs nix/long-files-waiting.txt
git commit -q -m long
sha=$(git rev-parse HEAD)
pass "${sha}"
expect refuses "${sha}" "nix/long-files-waiting.txt: src/long.rs 1, main has 0" \
  "a list main lacks, once main has the rule, is an empty one"
echo "src/long.rs 1" > nix/long-files-waiting.txt
git commit -q -am "long, counted"
sha=$(git rev-parse HEAD)
pass "${sha}"
expect refuses "${sha}" "nix/long-files-waiting.txt: src/long.rs 1 1, main has 0" \
  "a long-files line is one path, read whole as the counts read it"
echo "src/long.rs " > nix/long-files-waiting.txt
git commit -q -am "long, padded"
sha=$(git rev-parse HEAD)
pass "${sha}"
expect refuses "${sha}" "\"src/long.rs \" begins or ends with a space" \
  "a list line with a space at an end is refused, not keyed as its trim"
printf 'src/long.rs\t\n' > nix/long-files-waiting.txt
git commit -q -am "long, ending in a tab"
sha=$(git rev-parse HEAD)
pass "${sha}"
expect refuses "${sha}" "begins or ends with a space" \
  "a list line ending in a tab is refused, as one ending in a space is"
# A crowded folder named from a space outside ASCII and a hash, listed so:
# a comment to an awk reading UTF-8, but an entry to the counts, which
# would take the folder as listed and let it merge. A Mac's awk reads a
# no-break space as a space, and gawk an ideographic one. Without the UTF-8
# locale, or with an awk that reads no multibyte classes, as mawk and
# BusyBox's don't, the awk on the path would read neither so, and both
# cases would pass whether or not the gate reads under C, so that fails
# here first.
spaced=$(LC_ALL=en_US.UTF-8 awk '/^[[:space:]]+#/ { n++ } END { print n + 0 }' \
  <<< $'\302\240#\n\343\200\200#')
if [[ ${spaced} == 0 ]]; then
  echo "FAIL the crowd cases can't run: this awk reads neither space as one under" \
    "en_US.UTF-8 (no UTF-8 locale, or an awk without multibyte classes)" >&2
  failed=1
fi
for named in no-break=$'\302\240' ideographic=$'\343\200\200'; do
  git checkout -q -B counted "${first}"
  crowd="${named#*=}#crowd"
  mkdir "${crowd}"
  for n in $(seq 41); do : > "${crowd}/${n}.rs"; done
  printf '%s\n' "${crowd}" > nix/long-files-waiting.txt
  git add "${crowd}" nix/long-files-waiting.txt
  git commit -q -m "crowded, past a space outside ASCII"
  sha=$(git rev-parse HEAD)
  pass "${sha}"
  LC_ALL=en_US.UTF-8 expect refuses "${sha}" "#crowd 1, main has 0" \
    "a line opening with a space outside ASCII (${named%%=*}) is no comment, as the counts read it"
  git checkout -q -f "${first}"
  rm -rf "${crowd}"
done
# A list linked to a copy of main's outside the tree, which would merge
# were the link followed; read as the path it holds, it's no list line.
outside=$(mktemp -d)
git show "${first}:nix/suppressions-waiting.txt" > "${outside}/list"
git checkout -q -B counted "${first}"
ln -sf "${outside}/list" nix/suppressions-waiting.txt
git add nix/suppressions-waiting.txt
git commit -q -m linked
sha=$(git rev-parse HEAD)
pass "${sha}"
expect refuses "${sha}" "is not a path and a count above 0" \
  "a link is read as the path it holds, not followed"
rm -r "${outside}"
git checkout -q -f "${first}"

# A git that can't read a tree without its own attributes is refused.
mkdir "${work}/old-git"
real_git=$(command -v git)
cat > "${work}/old-git/git" << EOF
#!${BASH}
if [[ \$1 == version ]]; then echo "git version 2.41.0"; else exec "${real_git}" "\$@"; fi
EOF
chmod +x "${work}/old-git/git"
PATH="${work}/old-git:${PATH}" expect refuses "${head}" "run the gate with git 2.42 or later" \
  "a git before 2.42 is refused"

# A git that can't read one entry, main's rule, the head's or one of main's
# lists, stops the gate with its own status and words, rather than the gate
# reading it as a commit holding no such entry and refusing with its own.
# Each entry fails alone, so a read of any one put back in a condition
# shows.
mkdir "${work}/broken-git"
cat > "${work}/broken-git/git" << EOF
#!${BASH}
if [[ "\$*" == "ls-tree \${BROKEN_ENTRY}" ]]; then
  echo "fatal: the tree can't be read" >&2
  exit 128
fi
exec "${real_git}" "\$@"
EOF
chmod +x "${work}/broken-git/git"
pass "${head}"
for broken in "${first} -- nix/counts.sh" "${head} -- nix/counts.sh" \
  "${first} -- nix/long-files-waiting.txt" "${first} -- nix/suppressions-waiting.txt"; do
  code=0
  said=$(BROKEN_ENTRY=${broken} PATH="${work}/broken-git:${PATH}" \
    bash "${gate}" "${head}" 2>&1) || code=$?
  if ((code != 128)) || [[ ${said} != *"the tree can't be read"* ]]; then
    echo "FAIL a git error reading ${broken#* -- } at ${broken:0:12} stops the gate" \
      "with git's status and words: it ended ${code}, saying: ${said}" >&2
    failed=1
  fi
done

# Run outside any checkout, the gate stops with git's status and words.
# The ceiling keeps git from looking above ${work}, so a checkout holding
# the temporary folder can't stand in for the one the gate needs.
mkdir "${work}/outside"
cd "${work}/outside"
code=0
said=$(GIT_CEILING_DIRECTORIES=${work} bash "${gate}" "${head}" 2>&1) || code=$?
if ((code != 128)) || [[ ${said} != *"not a git repository"* ]]; then
  echo "FAIL the gate run outside any checkout stops with git's status and words:" \
    "it ended ${code}, saying: ${said}" >&2
  failed=1
fi
cd "${work}/tree"

# A main without the rule, as before it first came in or were it taken
# off: a head's own rule would judge the head by whatever it brought, so a
# head is refused, with the rule or without.
git init -q --bare -b main "${work}/bare.git"
git clone -q "${work}/bare.git" "${work}/bare" 2> /dev/null
cd "${work}/bare"
commit bare > /dev/null
git push -q origin HEAD:main
ruleless=$(commit ruleless)
pass "${ruleless}"
expect refuses "${ruleless}" "main has no nix/counts.sh" \
  "a head without the rule is refused where main has none"
# A head bringing a rule that passes anything, and a lint turned off with
# no list, which its own rule would let merge.
mkdir nix src
echo 'exit 0' > nix/counts.sh
echo '#[allow(dead_code)]' > src/loose.rs
git add nix src
git commit -q -m ruled
ruled=$(git rev-parse HEAD)
pass "${ruled}"
expect refuses "${ruled}" "main has no nix/counts.sh" \
  "a head bringing its own rule is refused where main has none"
cd "${work}/tree"

# Main keeping a list as a folder, which is no list: git would show the
# names it holds, and one named as a head's list line would let that line
# pass.
git init -q --bare -b main "${work}/folded.git"
git clone -q "${work}/folded.git" "${work}/folded" 2> /dev/null
cd "${work}/folded"
mkdir -p nix/suppressions-waiting.txt
cp "${counts}" nix/counts.sh
: > "nix/suppressions-waiting.txt/loose.rs 1"
git add nix
commit folded > /dev/null
git push -q origin HEAD:main
git rm -q -r nix/suppressions-waiting.txt
echo '#[allow(dead_code)]' > loose.rs
echo 'loose.rs 1' > nix/suppressions-waiting.txt
git add loose.rs nix
git commit -q -m listed
listed=$(git rev-parse HEAD)
pass "${listed}"
expect refuses "${listed}" "loose.rs 1, main has 0" \
  "a list main keeps as a folder is no list, not the names it holds"
cd "${work}/tree"

# Main moves on past the head, as another change merges first.
git checkout -q -b other "${first}"
moved=$(commit moved)
git push -q origin HEAD:main
pass "${head}"
expect refuses "${head}" "doesn't hold main as it is now, ${moved:0:12}" \
  "a head that doesn't hold main is refused, however its checks went"

# Rebased onto main and checked again there, it merges.
git checkout -q -b rebased "${moved}"
again=$(commit head)
pass "${again}"
expect merges "${again}" "holds main" "a head rebased onto main merges"

# A main since moved past may still be taken, with all it held; a rider's
# own head, which a train's merge puts under main, isn't on main's line.
# A train of two leaves its first merge on that line, where main never
# stood: the yes says the line, which is what the gate can read.
git checkout -q -b rider "${moved}"
rider=$(commit rider)
git checkout -q -b second "${moved}"
git commit -q --allow-empty -m second
git checkout -q -B trunk "${moved}"
git merge -q --no-ff -m "train of one" rider
inner=$(git rev-parse HEAD)
git merge -q --no-ff -m "train of two" second
git push -q origin HEAD:main
pass_as_main "${moved}"
gate_flag=--after expect merges "${moved}" \
  "${moved:0:12} is on main's line, and it, with all it held, passed" \
  "a main since moved past may be taken"
pass_as_main "${rider}"
gate_flag=--after expect refuses "${rider}" "${rider:0:12} isn't on main's own line" \
  "a rider's own head under main is no landing to take"
gate_flag=--after expect refuses "${inner}" "nothing kept in" \
  "a train's inner merge, which nothing was built at, is no landing to take"
pass_as_main "${inner}"
gate_flag=--after expect merges "${inner}" "${inner:0:12} is on main's line" \
  "though one every check passed at holds all that the yes says"

# Main is the remote's branch, whatever else in the checkout shares its
# name: a tag named origin/main outranks the branch when asked for so.
git tag origin/main "${first}"
gate_flag=--after expect merges "${moved}" "${moved:0:12} is on main's line" \
  "a tag named as main's branch is named doesn't stand in for main"
git tag -d origin/main > /dev/null

finish
