#!/usr/bin/env bash
# The merge gate's cases, each in a repository of its own made here: a
# head that holds main merges once every check a merge waits for passed
# at it, and one that doesn't hold main, or lacks such a check there, or
# raises a count that only falls, is refused, saying why; and main may be
# taken once the checks left for it passed there too. A rise in what
# waits has cases of its own, in merge-gate-rise-test.sh, and the merge
# train its own, in merge-train-test.sh. Long because the cases of
# a tip made again, and of the tips that ride with one, stand on the
# mains, heads and kept passes the cases before them made: split,
# the second file would make each of them again.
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
into "${work}/tree"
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
expect merges "${head}" "by what ${kept_said} keeps. No Mac built it" \
  "a head on main with every check passed there merges, the folder read named"
echo '{"check":"checks.aarch64-darwin.mycelium","dir":null}' \
  >> "${MERGE_GATE_PASSED}/${head}"
expect merges "${head}" "by what ${kept_said} keeps, and a Mac built it" "a Mac's build is said"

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
expect refuses "${head}" "nothing kept in ${kept_said} says" \
  "what passed at another commit doesn't count"

# Main as it landed may be taken, by a lock or a node, only once the checks
# left for it passed there too.
gate_flag=--after expect merges "${first}" \
  "by what ${kept_said} keeps, so a lock or a node may take it. No Mac built it, so no Mac takes it until" \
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
  if ((code != 1)) ||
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
asked_as "--remade alone asks nothing" --remade
asked_as "--remade of one commit is refused, not read as a merge" --remade "${first}"
asked_as "--remade of a tip not named whole is refused" --remade "${first:0:12}" "${head}"
asked_as "--remade as a tip not named whole is refused" --remade "${first}" "${head:0:12}"
asked_as "a tip that rides not named whole is refused" --remade "${first}" "${head}" "${head:0:12}"
asked_as "as is a word among those that ride" --remade "${first}" "${head}" "${head}" --after
asked_as "--remade behind --after is refused" --after --remade "${first}" "${head}"
asked_as "--remade behind --asks is refused" --asks --remade "${first}" "${head}"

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
if ((code != 1)) || [[ ${said} != *"merge-gate: the gate names no check"* ]]; then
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
MERGE_GATE_PASSED="../../${crate_ups}kept here" expect merges "${fine}" \
  "passed there, by what ${PWD// /\\ }/../../${crate_ups}kept\\ here keeps" \
  "the kept checks named from a folder below the top are read from there, and said so"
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
git show "${first}:./nix/suppressions-waiting.txt" > "${outside}/list"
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
said=$(GIT_CEILING_DIRECTORIES=${work} LC_ALL=C bash "${gate}" "${head}" 2>&1) || code=$?
if ((code != 128)) || [[ ${said} != *"not a git repository"* ]]; then
  echo "FAIL the gate run outside any checkout stops with git's status and words:" \
    "it ended ${code}, saying: ${said}" >&2
  failed=1
fi
into "${work}/tree"

# A main without the rule, as before it first came in or were it taken
# off: a head's own rule would judge the head by whatever it brought, so a
# head is refused, with the rule or without.
git init -q --bare -b main "${work}/bare.git"
git clone -q "${work}/bare.git" "${work}/bare" 2> /dev/null
into "${work}/bare"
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
into "${work}/tree"

# Main keeping a list as a folder, which is no list: git would show the
# names it holds, and one named as a head's list line would let that line
# pass.
git init -q --bare -b main "${work}/folded.git"
git clone -q "${work}/folded.git" "${work}/folded" 2> /dev/null
into "${work}/folded"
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
into "${work}/tree"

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
gate_flag=--after expect refuses "${inner}" "nothing kept in ${kept_said} says" \
  "a train's inner merge, which nothing was built at, is no landing to take"
pass_as_main "${inner}"
gate_flag=--after expect merges "${inner}" "${inner:0:12} is on main's line" \
  "though one every check passed at holds all that the yes says"

# A tip main moved under after its checks passed isn't sent back to build
# them again: made again on the newest main, of the same heads in the
# same order, each merge the tree git itself makes of it, it merges on
# the pass kept at the tip it was, where that is no older than thirty
# minutes. On 7 December 2026 a main every three minutes sent one
# writer's passed tip back three times running.
# The merge of head `$2` onto `$1` as git makes it and as the making
# of a train words and dates it, authored and committed at one time,
# now or as GIT_COMMITTER_DATE says, said as its commit.
laid() {
  local tree stamp
  stamp=${GIT_COMMITTER_DATE:-$(date +%s) +0000}
  tree=$(git merge-tree --write-tree --no-messages "$1" "$2")
  GIT_AUTHOR_DATE="${stamp}" GIT_COMMITTER_DATE="${stamp}" \
    git commit-tree "${tree%%$'\n'*}" -p "$1" -p "$2" \
    -m "Merge ${2:0:12} on the merge train"
}
# A head off `$1` adding a file named `$2`, said as its commit.
adds() {
  git checkout -q -B "$2" "$1"
  echo "$2" > "$2"
  git add "$2"
  git commit -q -m "$2"
  git rev-parse HEAD
}
# Whether the gate let `new` merge as `old` made again, and said `words`.
remade() {
  local meant=$1 old=$2 new=$3 words=$4 why=$5 said code=0
  said=$(bash "${gate}" --remade "${old}" "${new}" ${rides[@]+"${rides[@]}"} 2>&1) ||
    code=$?
  said_last=${said} ended_last=${code}
  local did=merges
  ((code == 0)) || did=refuses
  ((code == 0 || code == 1 || code == 3)) || did="ends ${code}"
  if [[ ${did} != "${meant}" || ${said} != *"${words}"* ]]; then
    echo "FAIL ${why}: it ${did}, saying: ${said}" >&2
    failed=1
  fi
}
# The passed tips named to the gate as riding with the one made again.
rides=()
# What the gate said when last asked so, and how it ended.
said_last=""
ended_last=""
# Whether the gate, last asked so, ended `$1`, as `$2` says it should.
ended() {
  if [[ ${ended_last} != "$1" ]]; then
    echo "FAIL $2: it ended ${ended_last}, saying: ${said_last}" >&2
    failed=1
  fi
}
was=$(git rev-parse HEAD)
carried=$(adds "${was}" carried)
beside=$(adds "${was}" beside)
old=$(laid "${was}" "${carried}")
old=$(laid "${old}" "${beside}")
pass "${old}"
git checkout -q -B trunk "${was}"
onward=$(commit onward)
git push -q origin HEAD:main
new=$(laid "${onward}" "${carried}")
new=$(laid "${new}" "${beside}")
expect refuses "${old}" "doesn't hold main as it is now" \
  "a passed tip main moved under still doesn't merge as it is"
expect refuses "${old}" \
  "lands by merge-train.sh land, which lays its heads onto main again" \
  "and is sent to the landing that makes it again"
expect refuses "${new}" "nothing kept in" \
  "nor does the tip made again, asked of as any head is"
remade merges "${old}" "${new}" \
  "${new:0:12} holds main and is ${old:0:12} made again there: the same 2 heads" \
  "a passed tip made again on a main that moved merges on the pass kept at it"
every=$(printf ' checks.x86_64-linux.%s' "${waited_for[@]}" "${left_for_main[@]}")
remade merges "${old}" "${new}" "once it's main, build${every} there" \
  "and names every check to build at main, since none was built at the tip made again"
remade merges "${old}" "${new}" "No Mac built it" \
  "and says no Mac built it"
echo '{"check":"checks.aarch64-darwin.mycelium","dir":null}' \
  >> "${MERGE_GATE_PASSED}/${old}"
remade merges "${old}" "${new}" "No Mac built it" \
  "a Mac's build of the tip it was is no Mac's build of the tip made again"
remade refuses "${old}" "${old}" "doesn't hold main as it is now" \
  "a tip named as itself made again still has to hold main"
ended 1 "a tip that doesn't hold main ends as any refusal does, no build at it being asked for"
# The pass carries only while it is fresh, as the keeper's record is dated.
touch -d '31 minutes ago' "${MERGE_GATE_PASSED}/${old}"
remade refuses "${old}" "${new}" "more than the thirty minutes a pass carries for" \
  "a pass older than thirty minutes doesn't carry"
# A refusal that says only that the pass doesn't carry ends 3, apart
# from every other: checks built at the tip made again would answer it,
# and whatever lands a train reads that end rather than the words.
ended 3 "a pass too old to carry is one a build at the tip made again would answer"
touch -d '29 minutes ago' "${MERGE_GATE_PASSED}/${old}"
remade merges "${old}" "${new}" "passed at ${old:0:12}, by what ${kept_said} kept " \
  "one a little younger does, and its yes names the folder that pass was read from"
touch -d '5 minutes' "${MERGE_GATE_PASSED}/${old}"
remade refuses "${old}" "${new}" "is dated ahead of this machine's clock" \
  "a record dated ahead of the clock says nothing of its age"
ended 3 "as is a record dated ahead of the clock"
for check in "${waited_for[@]}"; do
  pass "${old}" "${check}"
  remade refuses "${old}" "${new}" \
    "says these passed at ${old:0:12}: checks.x86_64-linux.${check}. Build" \
    "a tip that lacked ${check} alone carries no pass, naming it"
  ended 3 "a pass lacking ${check} is one a build would answer"
done
rm "${MERGE_GATE_PASSED}/${old}"
remade refuses "${old}" "${new}" "nothing kept in ${kept_said} says these passed at ${old:0:12}" \
  "a tip nothing passed at carries no pass"
remade refuses "${old}" "${new}" \
  "as nix-offload there github:Jitsusama/mycelium/${new} checks." \
  "and the refusal names the tip made again as the commit to build"
pass "${new}"
remade refuses "${old}" "${new}" "says these passed at ${old:0:12}" \
  "what passed at the tip made again isn't what the tip it was is asked for"
rm "${MERGE_GATE_PASSED}/${new}"
pass "${old}"
# The same heads, in the same order, and nothing else.
swapped=$(laid "${onward}" "${beside}")
swapped=$(laid "${swapped}" "${carried}")
remade refuses "${old}" "${swapped}" "doesn't lay the heads ${old:0:12} laid, in their order" \
  "a tip laying the same heads in another order is no remaking"
ended 3 "a tip laying other heads may still merge on checks of its own"
short=$(laid "${onward}" "${carried}")
remade refuses "${old}" "${short}" "doesn't lay the heads ${old:0:12} laid, in their order" \
  "nor is one laying fewer"
stray=$(adds "${was}" stray)
longer=$(laid "${new}" "${stray}")
remade refuses "${old}" "${longer}" "doesn't lay the heads ${old:0:12} laid, in their order" \
  "nor one laying a head more"
# But for a head more that another landing answers for: the tip made
# again may lay, after its own, the heads of another passed tip named
# to the gate, where origin's branch landing/TIP stands at that tip,
# which its own landing pushes once its own gate has read its own
# pass. On 11 December 2026 each main that landed stopped every other
# landing's type-check, and two landings were made again six times.
# Nothing is kept here as passed at the tip that rides, and the yes
# says so.
rode=$(laid "${was}" "${stray}")
rides=("${rode}")
remade refuses "${old}" "${longer}" \
  "origin's branch landing/${rode} doesn't stand at ${rode:0:12}" \
  "a tip named as riding whose landing origin doesn't say rides on nothing"
ended 3 "and the tip is left to be laid again without it"
git push -q origin "${rode}:refs/heads/landing/${rode}"
remade merges "${old}" "${longer}" \
  "${longer:0:12} holds main and is ${old:0:12} made again there: the same 2 heads" \
  "a tip made again that also lays the head of a landing origin says has begun merges"
remade merges "${old}" "${longer}" \
  "After them it lays 1 more, the heads of 1 passed tips whose own landings origin says have begun" \
  "and its yes counts what rides"
remade merges "${old}" "${longer}" \
  ": ${rode}. Their passes are said on origin, not kept in ${kept_said}, and none was read here." \
  "names the tip whole and says its pass was not read"
remade refuses "${old}" "${new}" \
  "and after them those of each tip named as riding, whole, in theirs" \
  "a tip named as riding that the tip made again doesn't lay is refused"
ended 3 "as a pass that doesn't carry is"
rides=("${rode}" "${rode}")
remade refuses "${old}" "${longer}" \
  "and after them those of each tip named as riding, whole, in theirs" \
  "nor does one named twice ride once"
rides=("${rode}")
git push -q --force origin "${old}:refs/heads/landing/${rode}"
remade refuses "${old}" "${longer}" \
  "origin's branch landing/${rode} doesn't stand at ${rode:0:12}" \
  "a branch named for the tip that stands at another commit says nothing of it"
git push -q origin --delete "refs/heads/landing/${rode}"
# A branch whose name only ends as the word's does is none.
git push -q origin "${rode}:refs/heads/a/refs/heads/landing/${rode}"
remade refuses "${old}" "${longer}" \
  "origin's branch landing/${rode} doesn't stand at ${rode:0:12}" \
  "nor does a branch whose name ends as the word's does"
git push -q origin --delete "refs/heads/a/refs/heads/landing/${rode}"
# The tip that rides is held to the thirty minutes by its own date,
# which no pass of it comes before, and is a line of merges onto a
# main of main's own line, as the passed tip is.
rode_at=$(date +%s)
rode_old=$(GIT_COMMITTER_DATE="$((rode_at - 1860)) +0000" laid "${was}" "${stray}")
git push -q origin "${rode_old}:refs/heads/landing/${rode_old}"
rides=("${rode_old}")
remade refuses "${old}" "${longer}" \
  "${rode_old:0:12}, named as riding, is dated" \
  "a tip that rides made over thirty minutes ago rides on no pass"
ended 3 "and the tip is left to be laid again without it"
rode_ahead=$(GIT_COMMITTER_DATE="$((rode_at + 600)) +0000" laid "${was}" "${stray}")
git push -q origin "${rode_ahead}:refs/heads/landing/${rode_ahead}"
rides=("${rode_ahead}")
remade refuses "${old}" "${longer}" \
  "${rode_ahead:0:12}, named as riding, is dated" \
  "nor does one dated ahead of the clock"
rode_forged=$(git commit-tree "${carried}^{tree}" -p "${was}" -p "${stray}" -m forged)
git push -q origin "${rode_forged}:refs/heads/landing/${rode_forged}"
rides=("${rode_forged}")
remade refuses "${old}" "${longer}" \
  "${rode_forged:0:12}, named as riding, isn't a line of merges" \
  "a tip that rides holding another tree than git's merge rides on nothing"
rode_under=$(laid "${rider}" "${stray}")
git push -q origin "${rode_under}:refs/heads/landing/${rode_under}"
rides=("${rode_under}")
remade refuses "${old}" "${longer}" \
  "${rode_under:0:12}, named as riding, isn't a line of merges" \
  "nor does one made on a commit main's own line never held"
rides=("${was}")
git push -q origin "${was}:refs/heads/landing/${was}"
remade refuses "${old}" "${longer}" "or lays no head there" \
  "a main named as riding lays nothing to ride"
rides=(0123456789012345678901234567890123456789)
remade refuses "${old}" "${longer}" "is no commit this checkout has or origin gives" \
  "a tip named as riding that nobody has is refused, and no end of git's"
ended 3 "and the tip is left to be laid again without it"
# A tip that rides is held to the main it was made on: one made on a
# main that main's line no longer holds, main having been set back
# since, reads as laying that main's head and then its own, and
# until the change after 11 December 2026's seventh a tip made
# again that laid both had the gate's yes, so what was taken out of
# main was put back by a landing that named none of it.
taken=$(adds "${was}" taken-out)
taken_main=$(GIT_COMMITTER_DATE="$((rode_at - 120)) +0000" laid "${was}" "${taken}")
rode_back=$(laid "${taken_main}" "${stray}")
git push -q origin "${rode_back}:refs/heads/landing/${rode_back}"
puts_back=$(laid "${new}" "${taken}")
puts_back=$(laid "${puts_back}" "${stray}")
rides=("${rode_back}")
remade refuses "${old}" "${puts_back}" \
  "${rode_back:0:12}, named as riding, meets main's line at ${was:0:12} through a merge that isn't of its own making" \
  "a tip that rides made on a main since taken out puts nothing back"
ended 3 "and the tip is left to be laid again without it"
git push -q origin --delete "refs/heads/landing/${rode_back}"
# Nor is one whose merge isn't worded as a making words it, and of
# it the gate says main was set back only as one of two causes,
# since nothing shows which: until the change after 11 December
# 2026's eighth it said that one alone.
rode_odd=$(git commit-tree "${rode}^{tree}" -p "${was}" -p "${stray}" -m odd)
git push -q origin "${rode_odd}:refs/heads/landing/${rode_odd}"
rides=("${rode_odd}")
remade refuses "${old}" "${longer}" \
  "was taken out would ride with its heads, or it is no making of a train." \
  "nor does a tip ride whose merge no making worded"
git push -q origin --delete "refs/heads/landing/${rode_odd}"
# Two that ride, each whole and in the order named.
second_stray=$(adds "${was}" second-stray)
rode_two=$(laid "${was}" "${second_stray}")
git push -q origin "${rode}:refs/heads/landing/${rode}" \
  "${rode_two}:refs/heads/landing/${rode_two}"
longest=$(laid "${longer}" "${second_stray}")
rides=("${rode}" "${rode_two}")
remade merges "${old}" "${longest}" \
  "After them it lays 2 more, the heads of 2 passed tips" \
  "two tips that ride are each laid after the heads before them"
rides=("${rode_two}" "${rode}")
remade refuses "${old}" "${longest}" \
  "and after them those of each tip named as riding, whole, in theirs" \
  "and not in another order than they are named in"
for spent in "${rode}" "${rode_two}" "${rode_old}" "${rode_ahead}" "${rode_forged}" \
  "${rode_under}" "${was}"; do
  git push -q origin --delete "refs/heads/landing/${spent}"
done
rides=()
# Each merge is the tree git itself makes of it: one holding anything
# else carries what no check ever read.
extra=$(git rev-parse "${stray}^{tree}")
below=$(git rev-parse "${new}^1")
forged=$(git commit-tree "${extra}" -p "${below}" -p "${beside}" -m forged)
onto_main="isn't a line of merges, each the tree git itself makes of the one"
onto_main+=" before and a head, onto main as it is now"
remade refuses "${old}" "${forged}" "${forged:0:12} ${onto_main}" \
  "a tip made again holding another tree than git's merge is refused"
ended 3 "a tip that is no remaking may still merge on checks of its own"
inner=$(git commit-tree "${extra}" -p "${onward}" -p "${carried}" -m forged)
forged=$(laid "${inner}" "${beside}")
remade refuses "${old}" "${forged}" "${forged:0:12} ${onto_main}" \
  "as is one whose first merge holds another tree"
whole=$(git rev-parse "${new}^{tree}")
one=$(git commit-tree "${whole}" -p "${onward}" -m one)
remade refuses "${old}" "${one}" "${one:0:12} ${onto_main}" \
  "a tip made again that is no merge is refused"
# The tip it was is held to the same, since a merge that held more than
# git's passed its checks with it.
below=$(git rev-parse "${old}^1")
mended=$(git commit-tree "${extra}" -p "${below}" -p "${beside}" -m mended)
pass "${mended}"
remade refuses "${mended}" "${new}" \
  "${mended:0:12} isn't a line of merges, each the tree git itself makes" \
  "a passed tip holding another tree than git's merge carries no pass"
ended 3 "a passed tip that was no line of merges leaves the tip made again to its own checks"
# Made on a main of main's own line, as every train is: a commit a merge
# put under main never was main.
aside=$(adds "${rider}" aside)
under=$(laid "${rider}" "${aside}")
pass "${under}"
lone=$(laid "${onward}" "${aside}")
remade refuses "${under}" "${lone}" \
  "${under:0:12} isn't a line of merges, each the tree git itself makes" \
  "a passed tip made on a commit main's own line never held carries no pass"
lone=$(laid "${onward}" "${carried}")
# The tip made again is laid onto main itself: one laid onto an older
# main, holding the newest only through a head, would take that main
# off main's own line.
later=$(adds "${onward}" later)
through=$(laid "${was}" "${later}")
pass "${through}"
remade refuses "${through}" "${through}" \
  "${through:0:12} ${onto_main}" \
  "a tip holding main only through a head isn't laid onto main"
# A merge of three brings a parent no head named.
whole=$(git rev-parse "${lone}^{tree}")
three=$(git commit-tree "${whole}" -p "${onward}" -p "${carried}" -p "${stray}" -m three)
single=$(laid "${was}" "${carried}")
pass "${single}"
remade merges "${single}" "${lone}" "the same 1 head in" \
  "a tip of one head made again merges"
remade refuses "${single}" "${three}" "${three:0:12} ${onto_main}" \
  "a tip made again with a third parent is refused"
# A record is written again by any later build at its tip, so the tip's
# own date, which no pass comes before, is held to the thirty minutes.
# The gate's clock is held still here, at the second the tips are
# dated from, by a `date` that says that second for `+%s` and is the
# machine's own for all else; the record kept is dated at it too. So
# each tip's age is its own to the second whatever the room's load,
# and the bound itself is held: 1800 seconds carry, 1801 don't, and
# one second ahead doesn't. Before, the gate read the machine's
# clock, and the one that must merge, dated 1740 seconds back, went
# red by a room's load alone where 60 seconds passed after the
# read it was dated from.
mkdir "${work}/still-clock"
real_date=$(command -v date)
cat > "${work}/still-clock/date" << EOF
#!${BASH}
if [[ "\$*" == +%s ]]; then echo "\${STILL_AT}"; else exec "${real_date}" "\$@"; fi
EOF
chmod +x "${work}/still-clock/date"
# Whether the gate, its clock still at `now`, let `$3` merge as `$2`
# made again, as `remade` asks; the record kept for `$2` is dated `now`.
remade_still() {
  touch -d "@${now}" "${MERGE_GATE_PASSED}/$2"
  PATH="${work}/still-clock:${PATH}" STILL_AT=${now} remade "$@"
}
now=$(date +%s)
aged=$(GIT_COMMITTER_DATE="$((now - 1801)) +0000" laid "${was}" "${carried}")
pass "${aged}"
remade_still refuses "${aged}" "${lone}" "not within the thirty minutes a pass carries for" \
  "a tip made over thirty minutes ago carries no pass, however lately its record was written"
ended 3 "a tip too old for its pass to carry is one a build would answer"
young=$(GIT_COMMITTER_DATE="$((now - 1800)) +0000" laid "${was}" "${carried}")
pass "${young}"
remade_still merges "${young}" "${lone}" "made again there: the same 1 head in" \
  "one made thirty minutes ago to the second does"
ahead=$(GIT_COMMITTER_DATE="$((now + 1)) +0000" laid "${was}" "${carried}")
pass "${ahead}"
remade_still refuses "${ahead}" "${lone}" "not within the thirty minutes a pass carries for" \
  "nor does a tip dated ahead of the clock"
pass "${was}"
remade refuses "${was}" "${onward}" "lays no head" \
  "a main named as a passed tip lays nothing to make again"
ended 3 "a passed tip that laid nothing leaves the commit asked of to its own checks"
# A head that clashes with what main gained can't be made again by git.
git checkout -q -B clashing "${was}"
clashing=$(commit clashing)
clashed=$(laid "${was}" "${clashing}")
pass "${clashed}"
taken=$(git commit-tree "${clashing}^{tree}" -p "${onward}" -p "${clashing}" -m taken)
remade refuses "${clashed}" "${taken}" "${taken:0:12} ${onto_main}" \
  "a head that clashes with the newest main has no merge git makes, whatever tree is offered"
# Git writes a tree of a clash too, its marks in the file: that one is
# no merge either, though it is the tree git itself made.
if marked=$(git merge-tree --write-tree --no-messages "${onward}" "${clashing}"); then
  echo "FAIL the head meant to clash with main merges cleanly, so the case" \
    "after it shows nothing" >&2
  failed=1
fi
marked=$(git commit-tree "${marked%%$'\n'*}" -p "${onward}" -p "${clashing}" -m marked)
remade refuses "${clashed}" "${marked}" "${marked:0:12} ${onto_main}" \
  "nor is the tree git leaves its marks of the clash in"
# A count a head raises by a reader of its own is judged by building
# from the head's flake, which passed only at the tip it was.
git checkout -q -B rising "${was}"
echo 'exit 0' > nix/counts.sh
printf '%s\n' "# Waiting." "src/old.rs 2" > nix/suppressions-waiting.txt
git add nix
git commit -q -m rising
rising=$(git rev-parse HEAD)
rose=$(laid "${was}" "${rising}")
pass "${rose}"
risen=$(laid "${onward}" "${rising}")
remade refuses "${rose}" "${risen}" "raises a count above main's as it is now" \
  "a tip made again that raises a count is sent to build its checks"
ended 3 "a count raised by a reader the tip brings is judged once its checks are built"
# Main's counts judge the tree of the tip made again, the one reading of
# the join with what main gained that is kept: a count raised there
# under main's own reader is refused too, and isn't said to be a
# reader's doing.
git checkout -q -B listing "${was}"
echo '#[allow(unused)]' >> src/old.rs
printf '%s\n' "# Waiting." "src/old.rs 2" > nix/suppressions-waiting.txt
git add nix src
git commit -q -m listing
listing=$(git rev-parse HEAD)
listed_at=$(laid "${was}" "${listing}")
pass "${listed_at}"
listed_again=$(laid "${onward}" "${listing}")
remade refuses "${listed_at}" "${listed_again}" \
  "with main's own reader: fix the code the line names rather than listing it" \
  "a tip made again raising a count under main's own reader is refused outright"
ended 1 "and ends as a refusal no build would change"
if [[ ${said_last} == *"build the checks"* ]]; then
  echo "FAIL and isn't sent to build checks that would only be refused" \
    "the same: ${said_last}" >&2
  failed=1
fi
if [[ ${said_last} == *"by a reader it brings"* ]]; then
  echo "FAIL a count raised under main's own reader isn't laid to a reader" \
    "the head brings: ${said_last}" >&2
  failed=1
fi
# The same where its pass is too old to carry as well: a build would
# answer the pass and not the count, and until the change after 7
# December 2026 the gate read the pass first and ended 3, so the
# writer built checks that ended refused.
touch -d '31 minutes ago' "${MERGE_GATE_PASSED}/${listed_at}"
remade refuses "${listed_at}" "${listed_again}" \
  "with main's own reader: fix the code the line names rather than listing it" \
  "a tip made again raising a count under main's own reader, its pass too old too, is refused for the count"
ended 1 "and ends as a refusal no build would change, whatever its pass"
touch "${MERGE_GATE_PASSED}/${listed_at}"

# Main is the remote's branch, whatever else in the checkout shares its
# name: a tag named origin/main outranks the branch when asked for so.
git tag origin/main "${first}"
gate_flag=--after expect merges "${moved}" "${moved:0:12} is on main's line" \
  "a tag named as main's branch is named doesn't stand in for main"
git tag -d origin/main > /dev/null
# Nor does a tag the remote itself names main: fetched by the short name
# it is taken for the branch, which is left as it was last read, and
# until 7 December 2026 the gate fetched main so.
read_last=$(git rev-parse refs/remotes/origin/main)
git push -q origin "${first}:refs/tags/main"
git update-ref refs/remotes/origin/main "${first}"
gate_flag=--after expect merges "${moved}" "${moved:0:12} is on main's line" \
  "a tag the remote names main doesn't stand in for its branch"
# And the remote's tags stay the remote's: fetched into a name, main
# brought every tag on its line with it until the change after 7
# December 2026, so a tag pushed as origin/main would have stood in
# for the branch wherever a checkout the gate ran in asks by that name.
if git rev-parse -q --verify refs/tags/main > /dev/null; then
  echo "FAIL the gate's reading of main brings none of the remote's tags into" \
    "the checkout" >&2
  failed=1
  git tag -d main > /dev/null
fi
git push -q origin --delete refs/tags/main
git update-ref refs/remotes/origin/main "${read_last}"

# Main is read into the checkout's own name for it whatever the checkout
# is set to fetch: one cloned to follow another branch alone maps no
# main, so fetching main there writes nothing the gate then reads, and
# until 7 December 2026 it judged by main as that checkout last had it.
at=$(git ls-remote origin refs/heads/main)
at=${at%%$'\t'*}
git checkout -q -B narrow-head "${at}"
held=$(commit "held main")
pass "${held}"
expect merges "${held}" "holds main" "a head on main as the remote has it merges"
git config remote.origin.fetch '+refs/heads/other:refs/remotes/origin/other'
git checkout -q -B narrow-main "${at}"
beyond=$(commit "main beyond")
git push -q origin "${beyond}:refs/heads/main"
expect refuses "${held}" "doesn't hold main as it is now, ${beyond:0:12}" \
  "a checkout set to fetch another branch alone still judges by main as the remote has it"
git config remote.origin.fetch '+refs/heads/*:refs/remotes/origin/*'

finish
