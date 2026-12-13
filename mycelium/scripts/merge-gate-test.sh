#!/usr/bin/env bash
# The merge gate's cases, each in a repository of its own made here: a
# head that holds main and raises no count that only falls is told so,
# and one that doesn't hold main, or raises such a count, is refused,
# saying why; and main may be taken once every check passed there,
# those left for it among them. A rise in what waits has cases of its
# own, in merge-gate-rise-test.sh.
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

expect merges "${head}" "holds main, ${first:0:12}, and keeps the counts that only fall" \
  "a head on main that raises no count has the gate's yes, naming the main it judged by"
said=$(bash "${gate}" --lists "${head}" 2>&1) || true
if [[ ${said} != *"That is no yes to a merge." ]]; then
  echo "FAIL and the yes ends by saying it is none to a merge: ${said}" >&2
  failed=1
fi
# The counts read no pass, so the yes says nothing of the folder
# passes are kept in, named here as it is for every case, and stands
# where no such folder can be named at all.
if [[ ${said} == *MERGE_GATE_PASSED* || ${said} == *"${kept_said}"* ]]; then
  echo "FAIL a yes of a head's counts says nothing of where passes are kept: ${said}" >&2
  failed=1
fi
code=0
said=$(env -u MERGE_GATE_PASSED -u XDG_STATE_HOME -u HOME \
  bash "${gate}" --lists "${head}" 2>&1) || code=$?
if ((code)) || [[ ${said} != *"holds main, ${first:0:12}, and keeps"* ]]; then
  echo "FAIL the counts are judged where no folder of passes can be named:" \
    "it ended ${code}, saying: ${said}" >&2
  failed=1
fi
# The machine's name as the gate says it, where it says whose a fault
# is that judged nothing.
here=$(uname -n)
# What the shell tells git of how a path is matched changes nothing
# of the answer.
GIT_LITERAL_PATHSPECS=1 expect merges "${head}" "holds main" \
  "the yes stands where the shell has git match a path by its letters alone"
GIT_NOGLOB_PATHSPECS=1 expect merges "${head}" "holds main" "or read no pattern"
GIT_GLOB_PATHSPECS=1 expect merges "${head}" "holds main" "or stop a star at a folder's edge"
GIT_ICASE_PATHSPECS=1 expect merges "${head}" "holds main" "or match a path whatever its case"

# The checks left for main, each by its whole name.
left=$(printf ' checks.x86_64-linux.%s' "${left_for_main[@]}")
left=${left# }
pass_as_main "${first}"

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
  "main on the checks a merge waits for alone is no landing to take until those left for it ran"
# A check counts only as built from the flake at the commit's root: a
# commit may bring a flake in a folder beside that names every check
# and builds nothing, so a check kept as built from one is none, nor
# is a Mac's build from one a Mac's build of main.
beside_record() {
  printf '{"check":"checks.%s","dir":"beside"}\n' "$2" >> "${MERGE_GATE_PASSED}/$1"
}
pass_as_main "${first}" mycelium
beside_record "${first}" x86_64-linux.mycelium
gate_flag=--after expect refuses "${first}" \
  "passed at ${first:0:12}: checks.x86_64-linux.mycelium. Build" \
  "a check left for main, kept as built from a flake in a folder, is none"
pass_as_main "${first}" counts-only-fall
beside_record "${first}" x86_64-linux.counts-only-fall
gate_flag=--after expect refuses "${first}" \
  "passed at ${first:0:12}: checks.x86_64-linux.counts-only-fall. Build" \
  "nor is one a merge waits for"
pass_as_main "${first}"
beside_record "${first}" aarch64-darwin.mycelium
gate_flag=--after expect merges "${first}" "No Mac built it" \
  "nor is a Mac's build from a flake in a folder a Mac's build of main"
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
    [[ ${said} != *"merge-gate.sh --after SHA, or merge-gate.sh --lists SHA; or ask for the checks by"* ]]; then
    echo "FAIL ${why}: it said, with ${code}: ${said}" >&2
    failed=1
  fi
}
asked_as "--after behind the commit is refused" "${first}" --after
asked_as "a word past the commit is refused" --after "${first}" "${head}"
asked_as "a commit not named whole is refused" --after "${first:0:12}"
asked_as "nor is one whose counts are asked of" --lists "${first:0:12}"
asked_as "nothing named asks nothing"
asked_as "--after alone asks nothing" --after
asked_as "--after said twice is refused" --after --after "${first}"
asked_as "a name longer than a sha is refused" --after "${first}0"
asked_as "a sha in capitals is refused, since the keeper keeps none so" --after "${first^^}"
# A commit named alone asks nothing either, and is told the two
# questions a commit is asked, each as a call of that commit.
code=0
said=$(bash "${gate}" "${first}" 2>&1) || code=$?
alone="Say what is asked of the commit: merge-gate.sh --after ${first}, or"
alone+=" merge-gate.sh --lists ${first}"
if ((code != 1)) || [[ ${said} != *"${alone}" ]]; then
  echo "FAIL a commit with no word of what is asked of it is refused, and told what to ask:" \
    "it said, with ${code}: ${said}" >&2
  failed=1
fi
asked_as "--lists alone asks nothing" --lists
asked_as "--lists behind the commit is refused" "${first}" --lists
asked_as "a word past the commit whose counts are asked of is refused" --lists "${first}" "${head}"
asked_as "--lists said twice is refused" --lists --lists "${first}"
asked_as "--lists behind --after is refused" --after --lists "${first}"
asked_as "--lists behind --asks is refused" --asks --lists "${first}"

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

# A head off main holding each `path=text` named.
counted() {
  git checkout -q -B counted "${first}"
  local pair
  for pair in "$@"; do
    mkdir -p "$(dirname "${pair%%=*}")"
    printf '%s\n' "${pair#*=}" > "${pair%%=*}"
    git add "${pair%%=*}"
  done
  git commit -q -m counted
  git rev-parse HEAD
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
expect refuses "${sha}" "doesn't keep nix/counts.sh as a file" \
  "a head that takes the counts' rule away is refused"
ln -s ../said nix/counts.sh
git add nix/counts.sh
git commit -q -m linked
sha=$(git rev-parse HEAD)
expect refuses "${sha}" "doesn't keep nix/counts.sh as a file" \
  "a head that turns the counts' rule into a link is refused"
git rm -q nix/counts.sh
mkdir nix/counts.sh
echo 'exit 0' > nix/counts.sh/rule
git add nix/counts.sh
git commit -q -m folder
sha=$(git rev-parse HEAD)
expect refuses "${sha}" "doesn't keep nix/counts.sh as a file" \
  "a head that puts a folder where the counts' rule was is refused"
# The gate run from a folder below the top reads the rule and the whole
# tree where they are, and the kept checks where it was told.
fine=$(counted 'src/fine.rs=fn fine() {}')
elsewhere=$(counted 'tools/loose.rs=#[allow(dead_code)]')
cd src
expect merges "${fine}" "holds main" "the gate run from a folder below the top finds the rule"
MERGE_GATE_PASSED="../../${crate_ups}kept here" gate_flag=--after expect merges "${first}" \
  "by what ${PWD// /\\ }/../../${crate_ups}kept\\ here keeps" \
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
  "a head that fixes a suppression and takes its line off has the gate's yes"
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
expect refuses "${sha}" "nix/long-files-waiting.txt: src/long.rs 1, main has 0" \
  "a list main lacks, once main has the rule, is an empty one"
echo "src/long.rs 1" > nix/long-files-waiting.txt
git commit -q -am "long, counted"
sha=$(git rev-parse HEAD)
expect refuses "${sha}" "nix/long-files-waiting.txt: src/long.rs 1 1, main has 0" \
  "a long-files line is one path, read whole as the counts read it"
echo "src/long.rs " > nix/long-files-waiting.txt
git commit -q -am "long, padded"
sha=$(git rev-parse HEAD)
expect refuses "${sha}" "\"src/long.rs \" begins or ends with a space" \
  "a list line with a space at an end is refused, not keyed as its trim"
printf 'src/long.rs\t\n' > nix/long-files-waiting.txt
git commit -q -am "long, ending in a tab"
sha=$(git rev-parse HEAD)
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
expect refuses "${sha}" "is not a path and a count above 0" \
  "a link is read as the path it holds, not followed"
rm -r "${outside}"
git checkout -q -f "${first}"

# A git that can't read a tree without its own attributes is the
# machine's to mend and says nothing of the head.
mkdir "${work}/old-git"
real_git=$(command -v git)
cat > "${work}/old-git/git" << EOF
#!${BASH}
if [[ \$1 == version ]]; then echo "git version 2.41.0"; else exec "${real_git}" "\$@"; fi
EOF
chmod +x "${work}/old-git/git"
PATH="${work}/old-git:${PATH}" expect "ends 4" "${head}" \
  "git 2.41 on ${here} can't read a tree without its own attributes: whoever keeps ${here}\
 puts git 2.42 or later on its path. The gate judged nothing." \
  "a git before 2.42 is its machine's keeper's to mend, and the gate judges nothing by it"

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
for broken in "${first} -- nix/counts.sh" "${head} -- nix/counts.sh" \
  "${first} -- nix/long-files-waiting.txt" "${first} -- nix/suppressions-waiting.txt"; do
  code=0
  said=$(BROKEN_ENTRY=${broken} PATH="${work}/broken-git:${PATH}" \
    bash "${gate}" --lists "${head}" 2>&1) || code=$?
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
said=$(GIT_CEILING_DIRECTORIES=${work} LC_ALL=C bash "${gate}" --lists "${head}" 2>&1) || code=$?
if ((code != 128)) || [[ ${said} != *"not a git repository"* ]]; then
  echo "FAIL the gate run outside any checkout stops with git's status and words:" \
    "it ended ${code}, saying: ${said}" >&2
  failed=1
fi
into "${work}/tree"

# A main without the rule, as before it first came in or were it taken
# off: a head's own rule would judge the head by whatever it brought, so
# nothing is judged of a head, with the rule or without, until main has
# one.
git init -q --bare -b main "${work}/bare.git"
git clone -q "${work}/bare.git" "${work}/bare" 2> /dev/null
into "${work}/bare"
commit bare > /dev/null
git push -q origin HEAD:main
ruleless=$(commit ruleless)
no_rule="has no nix/counts.sh, so nothing of main's can judge"
expect "ends 4" "${ruleless}" \
  "${no_rule} ${ruleless:0:12}'s counts: whoever keeps main puts the rule back there first. The\
 gate judged nothing." \
  "nothing is judged of a head without the rule where main has none"
# A head bringing a rule that passes anything, and a lint turned off with
# no list, which its own rule would let merge.
mkdir nix src
echo 'exit 0' > nix/counts.sh
echo '#[allow(dead_code)]' > src/loose.rs
git add nix src
git commit -q -m ruled
ruled=$(git rev-parse HEAD)
expect "ends 4" "${ruled}" "${no_rule} ${ruled:0:12}'s counts" \
  "nor of a head bringing its own rule, which gets no yes by it"
into "${work}/tree"

# A main whose rule can't run, as where the machine lacks a program it
# needs, says nothing of a head; one that runs and ends badly refuses
# the head, saying that what the rule said is what to mend.
git init -q --bare -b main "${work}/stops.git"
git clone -q "${work}/stops.git" "${work}/stops" 2> /dev/null
into "${work}/stops"
mkdir nix
cat > nix/counts.sh << 'EOF'
echo "counts: stopped" >&2
exit "$(< ending)"
EOF
echo 0 > ending
git add nix ending
commit stops > /dev/null
git push -q origin HEAD:main
echo 127 > ending
git add ending
lacking=$(commit lacking)
expect "ends 4" "${lacking}" \
  "main's nix/counts.sh couldn't run on ${here} to say what ${lacking:0:12} adds to a list,\
 ending 127 as said above: whoever keeps ${here} puts what it lacks on its path, or sees what\
 stopped it. The gate judged nothing." \
  "a rule that can't run is the machine's keeper's to mend, and judges nothing of the head"
echo 1 > ending
git add ending
unsaid=$(commit unsaid)
expect refuses "${unsaid}" \
  "main's nix/counts.sh can't say what ${unsaid:0:12} adds to a list, ending 1 as it says\
 above, so the gate refuses ${unsaid:0:12}: what counts.sh says above is what to mend." \
  "a rule that ends badly of a head refuses it, pointing at what the rule said"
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
expect refuses "${listed}" "loose.rs 1, main has 0" \
  "a list main keeps as a folder is no list, not the names it holds"
into "${work}/tree"

# Main moves on past the head, as another change merges first.
git checkout -q -b other "${first}"
moved=$(commit moved)
git push -q origin HEAD:main
behind="doesn't hold main as it is now, ${moved:0:12}, so its lists can't be read against"
behind+=" main's and the gate judged nothing."
expect "ends 4" "${head}" "${head:0:12} ${behind}" \
  "nothing is judged of a head that doesn't hold main"
asks_again="The head's writer asks: \`WRITERS_GATE_OUT=FOLDER merge-net ready ${head}\`"
expect "ends 4" "${head}" "${asks_again}" \
  "and its last words say who asks again, and the call, of the head itself"
# What merges that head onto the main it was made on names the head
# in that call, not itself: the head is what is asked again.
git checkout -q -B landing "${first}"
git merge -q --no-ff -m landing "${head}"
landing=$(git rev-parse HEAD)
expect "ends 4" "${landing}" "${landing:0:12} ${behind}" \
  "nor of the commit that merges it onto a main that has since moved"
expect "ends 4" "${landing}" "${asks_again}" \
  "which names the head it merges as the one its writer asks again"

# Rebased onto main, it has the gate's yes.
git checkout -q -b rebased "${moved}"
again=$(commit head)
expect merges "${again}" "holds main" "a head rebased onto main has the gate's yes"

# A main since moved past may still be taken, with all it held; a
# head a merge put under main isn't on main's line. Two merges, one
# after the other, leave the first on that line, where main never
# stood: the yes says the line, which is what the gate can read.
git checkout -q -b rider "${moved}"
rider=$(commit rider)
git checkout -q -b second "${moved}"
git commit -q --allow-empty -m second
git checkout -q -B trunk "${moved}"
git merge -q --no-ff -m "a first merge" rider
inner=$(git rev-parse HEAD)
git merge -q --no-ff -m "a second merge" second
git push -q origin HEAD:main
pass_as_main "${moved}"
gate_flag=--after expect merges "${moved}" \
  "${moved:0:12} is on main's line, and it, with all it held, passed" \
  "a main since moved past may be taken"
pass_as_main "${rider}"
gate_flag=--after expect refuses "${rider}" "${rider:0:12} isn't on main's own line" \
  "a head a merge put under main is no landing to take"
gate_flag=--after expect refuses "${inner}" "nothing kept in ${kept_said} says" \
  "the first of two merges, which nothing was built at, is no landing to take"
pass_as_main "${inner}"
gate_flag=--after expect merges "${inner}" "${inner:0:12} is on main's line" \
  "though one every check passed at holds all that the yes says"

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
# main, so fetching main there writes nothing the gate then reads,
# which would judge by main as that checkout last had it.
at=$(git ls-remote origin refs/heads/main)
at=${at%%$'\t'*}
git checkout -q -B narrow-head "${at}"
held=$(commit "held main")
expect merges "${held}" "holds main" \
  "a head on main as the remote has it has the gate's yes"
git config remote.origin.fetch '+refs/heads/other:refs/remotes/origin/other'
git checkout -q -B narrow-main "${at}"
beyond=$(commit "main beyond")
git push -q origin "${beyond}:refs/heads/main"
expect "ends 4" "${held}" "doesn't hold main as it is now, ${beyond:0:12}" \
  "a checkout set to fetch another branch alone still reads main as the remote has it"
git config remote.origin.fetch '+refs/heads/*:refs/remotes/origin/*'

finish
