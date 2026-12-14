#!/usr/bin/env bash
# The writers' gate's cases of the address a head's commits bear, in
# repositories made here: a head is run only where its commits bear
# one address, author's and committer's alike, and that one is the
# address most of main's last commits bear; a run that can't tell
# which that is, or can't read either, says so, passes nothing on a
# guess and runs no step. Every refusal is read whole, and none says
# an address. The rule that judges it is a file main keeps, and so
# is the watch a step of tests is run under: the cases of how each
# is read from origin's main are here too. The rest of the gate's
# cases are in writers-gate-test.sh, which is long and makes its own
# repository.
#
#   writers-gate-address-test.sh RUN
set -euo pipefail

usage="writers-gate-address-test.sh RUN"
gate=$(realpath "${1:?Name the run: ${usage}}")
# A shell that names a main or a cargo to red-first, or a place to
# fetch main from, names none to these cases.
unset RED_FIRST_MAIN RED_FIRST_CARGO WRITERS_GATE_FROM
# shellcheck source=scripts/gate-test-kit.sh
source "$(dirname "${BASH_SOURCE[0]}")/gate-test-kit.sh"
# shellcheck source=scripts/writers-gate-stand-ins.sh
source "$(dirname "${BASH_SOURCE[0]}")/writers-gate-stand-ins.sh"

# Git stood in for where a case orders it: with `unread-head` among
# the orders the read of a head's addresses ends as a broken git's
# would, with `unread-main` the read of main's, with `unread-rule`
# the read of a file by its id and with `unread-watch` that of the
# one file main keeps as its watch of a step of tests, each saying a
# word of its own first; with `shown-otherwise` a `git show` of the
# rule's path gives a rule that judges nothing and says it judged;
# every other call is git's own.
real=$(command -v git)
watch_at=refs/remotes/origin/main:${crate_under:+${crate_under}/}scripts/writers-gate-watched.sh
cat > "${work}/bin/git" << EOF
#!${BASH}
if [[ -f \${STUB}/unread-head && \$* == *--format=a%ae%nc%ce*..* ]]; then
  echo "fatal: no stand-in reads the head's commits" >&2
  exit 128
fi
if [[ -f \${STUB}/unread-main && \$* == *--format=%ae%n%ce*refs/remotes/origin/main ]]; then
  echo "fatal: no stand-in reads main's commits" >&2
  exit 128
fi
if [[ -f \${STUB}/unread-rule && \$1 == cat-file && \$2 == blob ]]; then
  printf 'fatal: no stand-in reads the rule\n\nrc=0\n' >&2
  exit 128
fi
if [[ -f \${STUB}/unread-watch && \$1 == cat-file && \$2 == blob ]]; then
  watch=\$(${real} rev-parse "${watch_at}")
  if [[ \$3 == "\${watch}" ]]; then
    echo "fatal: no stand-in reads the watch" >&2
    exit 128
  fi
fi
if [[ -f \${STUB}/shown-otherwise && \$1 == show && \$* == *writers-gate-address.sh ]]; then
  echo 'address_judged "\${H}"'
  exit 0
fi
exec ${real} "\$@"
EOF
chmod +x "${work}/bin/git"

# The kit's address, which main bears here, and two that are not it:
# another's, and the kit's own written with a capital.
ours=${GIT_AUTHOR_EMAIL}
theirs=other@example.org
capital=Gate@example.org
# A commit under the author's and the committer's address named,
# said as its sha.
by() {
  GIT_AUTHOR_EMAIL=$1 GIT_COMMITTER_EMAIL=$2 commit "$3"
}
# As many commits as named, one after another, each under the one
# address named both ways.
run_of() {
  local nth
  for ((nth = 1; nth <= $1; nth++)); do
    by "$2" "$2" "$3, ${nth}" > /dev/null
  done
}
# Main's gate, which the run reads before it lays a head, staged for
# the commit after: one that names no check.
gate_laid() {
  mkdir -p scripts
  echo 'exit 0' > scripts/merge-gate.sh
  git add scripts
}
# A branch cut at main, to lay a head on.
cut() {
  git checkout -q -b "$1" main
}

# A main whose every commit bears the kit's address, and the heads
# cut on it.
seasoned_at "${work}/origin"
gate_laid
main=$(by "${ours}" "${ours}" "a main that holds a gate")
cut alike
by "${ours}" "${ours}" "a head's first commit under main's address" > /dev/null
alike=$(by "${ours}" "${ours}" "and its second")
cut single
single=$(by "${ours}" "${ours}" "a head of one commit under main's address")
cut halved
halved=$(by "${theirs}" "${ours}" "a head written under one address and committed under another")
cut turned
by "${ours}" "${ours}" "a head's first commit under main's address" > /dev/null
turned=$(by "${theirs}" "${theirs}" "and its second under another")
cut stranger
stranger=$(by "${theirs}" "${theirs}" "a head under another address both ways")
cut cased
cased=$(by "${capital}" "${capital}" "a head under main's address written with a capital")
cut bare
bare=$(by "" "" "a head under no address either way")
cut unwritten
by "${ours}" "${ours}" "a head's first commit under main's address" > /dev/null
unwritten=$(by "${ours}" "" "and its second committed under none")
# A head under another address that brings a rule of its own: the
# last line of main's alone, which judges nothing and says it judged.
cut lenient
tail -n 1 "${rule_beside}" > scripts/writers-gate-address.sh
git add scripts
lenient=$(by "${theirs}" "${theirs}" "a head under another address with a rule of its own")
git checkout -q main
# A main of nineteen commits that are not merges and one that is.
git init -q -b main "${work}/few-origin"
into "${work}/few-origin"
gate_laid
rule_laid
run_of 18 "${ours}" "a short main"
git checkout -q -b side
by "${ours}" "${ours}" "a commit beside a short main" > /dev/null
git checkout -q main
git merge -q --no-ff -m "a merge on a short main" side
cut few
few=$(by "${ours}" "${ours}" "a head on a short main")
git checkout -q main
# A main half of whose twenty commits bear one address and half
# another.
git init -q -b main "${work}/split-origin"
into "${work}/split-origin"
gate_laid
rule_laid
run_of 10 "${ours}" "a main of two addresses, the one"
run_of 10 "${theirs}" "a main of two addresses, the other"
cut split
split=$(by "${ours}" "${ours}" "a head on a main of two addresses")
git checkout -q main
# A main whose five newest commits bear another address than the
# twenty under them.
seasoned_at "${work}/newer-origin"
gate_laid
run_of 5 "${theirs}" "a main's newest under another address"
newer_main=$(git rev-parse HEAD)
cut settled
settled=$(by "${ours}" "${ours}" "a head under the address most of main bears")
cut newest
newest=$(by "${theirs}" "${theirs}" "a head under the address main's newest bear")
git checkout -q main

# Which of the two files of the run that main keeps the cases after
# it are of, the `rule` of a head's address or the `watch` of a step
# of tests: `part` is its name under scripts, `beside` the whole
# copy beside these cases, `opens` the word its refusals open with,
# `what` their name for it, `unread_so` and `lacks` what they say is
# so without it of the head written here as HEAD, and `call` the
# call that shows it.
of_part() {
  if [[ $1 == rule ]]; then
    part=writers-gate-address.sh beside=${rule_beside} opens=ADDRESS
    what="the rule of a head's address"
    unread_so="nothing reads what address the commits of HEAD bear"
    lacks="the address the commits of HEAD bear is judged by nothing"
  else
    part=writers-gate-watched.sh beside=${watch_beside} opens=WATCHED
    what="the watch of a step of tests"
    unread_so="no step of the tests of HEAD would be watched"
    lacks=${unread_so}
  fi
  call="git show 'refs/remotes/origin/main:${crate_under:+${crate_under}/}"
  call="\`${call}scripts/${part}'\`"
}
of_part rule
# The run of the head `$2` in a checkout cloned of `$1` and standing
# on no branch, with the order `$3` laid where one is named: `code`
# is how it ended, `log` what it said and its log after it, and
# `red` the line of that log that opens as a refusal of the part
# these cases are of.
code=0
log=
red=
ran() {
  rm -rf "${work}/run" "${work}/out"
  orders
  [[ -z ${3-} ]] || : > "${STUB}/$3"
  git clone -q "$1" "${work}/run" 2> /dev/null
  git -C "${work}/run" checkout -q --detach
  code=0
  cd "${work}/run"
  WRITERS_GATE_OUT="${work}/out" CARGO_TARGET_DIR="${work}/target" \
    bash "${gate}" "$2" > "${work}/said" 2>&1 || code=$?
  cd "${work}"
  log=$(< "${work}/said")
  [[ ! -f ${work}/out/gate-${2:0:8}.log ]] || log+=$(< "${work}/out/gate-${2:0:8}.log")
  red=$(grep "^${opens} IS RED: " <<< "${log}") || red=
}
# Whether the run refused the head in the words named, whole, before
# any step: it ended 1 and says so in its file, one line opens as a
# refusal and is those words, no line says an address, and neither
# cargo nor nix-offload was asked for anything.
refused() {
  local words=$1 why=$2 ended="no rc file"
  [[ ! -f ${work}/out/rc ]] || ended=$(< "${work}/out/rc")
  if [[ "${code} ${ended}" != "1 rc=1" || ${red} != "${opens} IS RED: ${words}" ||
    ${log} == *@example.org* || -e ${STUB}/cargo || -e ${STUB}/offload ]]; then
    echo "FAIL ${why}: it ended ${code} and ${ended}, and its log: ${log}" >&2
    failed=1
  fi
}
# Whether the run said the line named of the head's address, refused
# nothing for it, and went on to its steps, whose first asks cargo.
passed() {
  local words=$1 why=$2
  if [[ ${log} != *$'\n'"${words}"$'\n'* || -n ${red} || ! -e ${STUB}/cargo ]]; then
    echo "FAIL ${why}: it ended ${code}, and its log: ${log}" >&2
    failed=1
  fi
}

# The two calls a refusal names, as it says them: `names`, the one
# that names each commit's addresses, of the head `$2` over the main
# `$1`, and `count`, the one that counts main's.
names=
named() {
  names="\`git log --format='%h %ae %ce' $1..$2\`"
}
count="git log --no-merges -200 --format='%ae%n%ce' refs/remotes/origin/main"
count="\`${count} | sort | uniq -c | sort -rn\`"
# What each refusal ends in.
again="Nothing was run: write the head's commits again under that one, then run this again."
mend="in this checkout says it again: mend what it names, then run this again."
unread="so nothing reads what address they bear and nothing was run; what git said stands"
unread+=" above this line."
keeper="and whoever keeps main's merge rules says which address a head is written under."
tells="names each commit's, and ${count} counts main's, its first line the one main bears."
# A refusal of more than one address, and one of another than
# main's, of the head `$2` over the main `$1`, left in `want`.
want=
several() {
  named "$1" "$2"
  want="the commits of ${2:0:12} bear more than one address, author's and committer's"
  want+=" together, and main takes a head under one. ${names} ${tells} ${again}"
}
another() {
  named "$1" "$2"
  want="the commits of ${2:0:12} bear another address than main's own, which is the one most"
  want+=" of the last 200 commits under origin's main that are not merges bear, author's and"
  want+=" committer's each counted. ${names} ${tells} ${again}"
}

# A head whose commits bear the one address main does is run, and
# the line says how many it brings and no address.
ran "${work}/origin" "${alike}"
passed "the head's 2 commits bear the one address main does" \
  "a head under main's address is run, its commits counted"
[[ ${log} != *@example.org*"the head's 2 commits"* ]] || {
  echo "FAIL no address is said before a head's address is judged: ${log}" >&2
  failed=1
}
# The log names the rule that judged, by the id git gives main's copy.
rule_id=$(git hash-object "${rule_beside}")
[[ ${log} == *$'\n'"rule ${rule_id}"$'\n'*"the head's 2 commits"* ]] || {
  echo "FAIL the log names the rule that judged a head, above what it judged: ${log}" >&2
  failed=1
}
ran "${work}/origin" "${single}"
passed "the head's one commit bears the one address main does" \
  "a head of one commit under main's address is run, and said as one"
# A head that is main brings no commit, so it has no address to judge.
ran "${work}/origin" "${main}"
passed "the head brings no commit over main, so it bears no address to judge" \
  "a head that brings no commit over main is run"

# More than one address among a head's commits is refused, whether
# one commit bears two or two commits one each.
ran "${work}/origin" "${halved}"
several "${main}" "${halved}"
refused "${want}" \
  "a head whose one commit is written under one address and committed under another is refused"
ran "${work}/origin" "${turned}"
several "${main}" "${turned}"
refused "${want}" \
  "a head whose two commits bear an address each is refused"

# A commit that bears no address is refused, where every field of
# the head is empty and where its last one alone is: neither is read
# as a head that brings no commit, or as one field fewer.
unaddressed() {
  named "$1" "$2"
  want="a commit of ${2:0:12} bears no address, as its author's or as its committer's, and"
  want+=" main takes a head under one. ${names} ${tells} ${again}"
}
ran "${work}/origin" "${bare}"
unaddressed "${main}" "${bare}"
refused "${want}" "a head whose one commit bears no address either way is refused"
ran "${work}/origin" "${unwritten}"
unaddressed "${main}" "${unwritten}"
refused "${want}" "a head whose last commit is committed under no address is refused"

# One address that is not main's is refused, and an address is
# compared as written.
ran "${work}/origin" "${stranger}"
another "${main}" "${stranger}"
refused "${want}" "a head under another address than main's is refused"
ran "${work}/origin" "${cased}"
another "${main}" "${cased}"
refused "${want}" \
  "a head under main's address written with a capital is refused"
# A head is held to main's rule and never to the one it brings.
ran "${work}/origin" "${lenient}"
another "${main}" "${lenient}"
refused "${want}" \
  "a head under another address that brings a rule judging nothing is refused by main's"

# Main's address is the one most of its last commits bear, not the
# one its newest do.
ran "${work}/newer-origin" "${settled}"
passed "the head's one commit bears the one address main does" \
  "a head under the address most of main bears is run, though main's newest bear another"
ran "${work}/newer-origin" "${newest}"
another "${newer_main}" "${newest}"
refused "${want}" \
  "a head under the address only main's newest bear is refused"

# A main the run can't tell an address by passes nothing: one with
# fewer than twenty commits that are not merges, a merge not counted,
# and one where no address stands in more than half of the fields.
ran "${work}/few-origin" "${few}"
refused "this run can't tell which address main bears: 19 commits that are not merges stand\
 under origin's main, and it takes 20 to tell. Nothing is passed on a guess and nothing was\
 run: ${count} counts what stands, ${keeper}" \
  "a main of nineteen commits and a merge tells no address, and the head is refused"
ran "${work}/split-origin" "${split}"
refused "this run can't tell which address main bears: of the last 20 commits under origin's\
 main that are not merges, no one address stands in more than half of the author's and\
 committer's fields. Nothing is passed on a guess and nothing was run: ${count} counts them,\
 ${keeper}" \
  "a main half under one address and half under another tells none, and the head is refused"

# A main that holds no rule of a head's address judges no head: git's
# words stand above the refusal, which names the call that says them.
git init -q -b main "${work}/ruleless-origin"
into "${work}/ruleless-origin"
gate_laid
run_of 20 "${ours}" "a main that holds no rule of an address"
cut ruleless
ruleless=$(by "${ours}" "${ours}" "a head on a main that holds no rule of an address")
# What a head, named whole, is refused in where git can't read the
# part these cases are of, left in `want`.
unread_to() {
  want="git could not read ${what} under origin's main, so ${unread_so/HEAD/${1:0:12}} and\
 nothing was run; what git said stands above this line. ${call} in this checkout says it\
 again: where main holds no such file, whoever keeps main's merge rules says how it is\
 mended; else mend what git names, then run this again."
}
ran "${work}/ruleless-origin" "${ruleless}"
unread_to "${ruleless}"
refused "${want}" \
  "a main that holds no rule of a head's address is refused as unread"
[[ ${log%%ADDRESS IS RED*} == *$'\n'"git said: fatal: "*"writers-gate-address.sh"* ]] || {
  echo "FAIL what git said of the rule it couldn't read stands above the refusal: ${log}" >&2
  failed=1
}
# Nor does a main whose rule git lists and then can't read by its
# id: what git said stands above the same refusal.
ran "${work}/origin" "${alike}" unread-rule
unread_to "${alike}"
refused "${want}" \
  "a rule git lists and can't read by its id is refused as unread"
[[ ${log%%ADDRESS IS RED*} == *$'\n'"git said: fatal: no stand-in reads the rule"* ]] || {
  echo "FAIL what git said of the rule it couldn't read by its id stands above: ${log}" >&2
  failed=1
}
[[ ${log} != *$'\n'"rc=0"$'\n'* && ${log} != *$'\n'"git said: "$'\n'* &&
  ${log%%ADDRESS IS RED*} == *$'\n'"git said: rc=0"$'\n'* ]] || {
  echo "FAIL a line of git's that reads as a run's end is said as git's, no empty one: ${log}" >&2
  failed=1
}
# Nor does a main whose rule isn't whole. `unwhole WHY SED...` makes
# a main where the part these cases are of is what that sed leaves
# of the one beside them, and asks that a head under main's address,
# left in `on_it`, is refused on it.
on_it=
unwhole() {
  local why=$1
  shift
  rm -rf "${work}/unwhole-origin"
  seasoned_at "${work}/unwhole-origin"
  gate_laid
  sed "$@" "${beside}" > "scripts/${part}"
  git add scripts
  by "${ours}" "${ours}" "a main where ${what} isn't whole" > /dev/null
  cut unwhole
  on_it=$(by "${ours}" "${ours}" "a head on a main where ${what} isn't whole")
  ran "${work}/unwhole-origin" "${on_it}"
  refused "${what} under origin's main is not whole, as bash reads it or by its last line, so\
 ${lacks/HEAD/${on_it:0:12}} and nothing was run; what bash said of it, if anything, stands\
 above this line. ${call} in this checkout shows that copy, and whoever keeps main's merge\
 rules says how it is mended." "${why}"
}
unwhole "a rule cut short inside its judging, which is no script to bash, judges no head" \
  -n '1,/^if /p'
[[ ${log%%ADDRESS IS RED*} == *$'\n'"bash said: "*"syntax error"* ]] || {
  echo "FAIL what bash said of a rule cut short stands above the refusal: ${log}" >&2
  failed=1
}
# No line of it is run: its first reads the head's commits, and a git
# that can't read them is not what the head is refused for.
ran "${work}/unwhole-origin" "${on_it}" unread-head
[[ ${red} == *"is not whole"* && ${log} != *"no stand-in reads the head's commits"* ]] || {
  echo "FAIL no line of a rule cut short is run: ${log}" >&2
  failed=1
}
unwhole "a rule that ends before its last line has judged no head" "\$d"
unwhole "a rule that holds nothing judges no head" -n ''
# Nor one whose rule is no plain file, whose words as git shows them
# are no rule: a link's are where it points and a folder's the names
# of what it holds, and bash would run either as commands; another
# repository's commit, listed where the rule was, has no words here
# at all. `planted` stands on the path for the first two and leaves
# a file where it is run. `unplain WHY WHAT` makes a main where a
# link to `planted`, a folder that holds a file of that name, or
# else such a commit stands in the place of the part these cases
# are of, and asks that a head on it is refused and `planted` never
# run.
cat > "${work}/bin/planted" << EOF
#!${BASH}
: > "${work}/planted-ran"
EOF
chmod +x "${work}/bin/planted"
unplain() {
  local why=$1 shows at under
  rm -rf "${work}/unplain-origin" "${work}/planted-ran"
  seasoned_at "${work}/unplain-origin"
  gate_laid
  git rm -q "scripts/${part}"
  case $2 in
    link) ln -s planted "scripts/${part}" ;;
    folder)
      mkdir "scripts/${part}"
      : > "scripts/${part}/planted"
      ;;
    *)
      at=$(git rev-parse HEAD)
      under=$(git rev-parse --show-prefix)
      git update-index --add --cacheinfo "160000,${at},${under}scripts/${part}"
      ;;
  esac
  [[ $2 == commit ]] || git add scripts
  by "${ours}" "${ours}" "a main where ${what} is no plain file" > /dev/null
  cut unplain
  on_it=$(by "${ours}" "${ours}" "a head on a main where ${what} is no plain file")
  ran "${work}/unplain-origin" "${on_it}"
  shows="git ls-tree --full-tree 'refs/remotes/origin/main' --"
  shows="\`${shows} '${crate_under:+${crate_under}/}scripts/${part}'\`"
  refused "${what} under origin's main is no plain file as git lists it, so\
 ${lacks/HEAD/${on_it:0:12}} and nothing was run. ${shows} in this checkout shows what stands\
 there, and whoever keeps main's merge rules says how it is mended." "${why}"
  [[ ! -e ${work}/planted-ran ]] || {
    echo "FAIL no word of a file of main's that is no plain file is run: ${why}" >&2
    failed=1
  }
}
unplain "a rule that is a link judges no head, and where it points is not run" link
unplain "a rule that is a folder judges no head, and what it holds is not run" folder
unplain "another repository's commit where the rule was judges no head" commit
# The rule that is run is the file git lists on main, taken by its
# id: what a `git show` of that path would give is asked of nothing.
ran "${work}/origin" "${stranger}" shown-otherwise
another "${main}" "${stranger}"
refused "${want}" \
  "a head under another address is refused by the rule git lists, whatever git shows there"
# The id the log names is git's own of main's file, whatever ends
# it: a rule with blank lines after its last judges as main's does.
seasoned_at "${work}/trailing-origin"
gate_laid
printf '\n\n' >> scripts/writers-gate-address.sh
git add scripts
by "${ours}" "${ours}" "a main whose rule ends in blank lines" > /dev/null
rule_id=$(git rev-parse "HEAD:${crate_under:+${crate_under}/}scripts/writers-gate-address.sh")
cut trailing
trailing=$(by "${ours}" "${ours}" "a head on a main whose rule ends in blank lines")
ran "${work}/trailing-origin" "${trailing}"
passed "the head's one commit bears the one address main does" \
  "a rule with blank lines after its last line judges a head"
[[ ${log} == *$'\n'"rule ${rule_id}"$'\n'* ]] || {
  echo "FAIL the log names a rule by the id git gives main's file: ${log}" >&2
  failed=1
}
# A rule git lists as a program is a plain file all the same, and
# judges as main's does.
seasoned_at "${work}/program-origin"
gate_laid
git update-index --chmod=+x scripts/writers-gate-address.sh
by "${ours}" "${ours}" "a main whose rule is listed as a program" > /dev/null
listed=$(git ls-tree HEAD scripts/writers-gate-address.sh)
[[ ${listed} == "100755 "* ]] || {
  echo "FAIL the case's main lists its rule as a program" >&2
  failed=1
}
cut program
program=$(by "${ours}" "${ours}" "a head on a main whose rule is listed as a program")
ran "${work}/program-origin" "${program}"
passed "the head's one commit bears the one address main does" \
  "a rule git lists as a program judges a head"

# A git that can't read the head's commits, or main's, is its own
# refusal, and what git said stands in the log above it.
ran "${work}/origin" "${alike}" unread-head
named "${main}" "${alike}"
refused "git could not read the commits of ${alike:0:12} over main, ${unread} ${names} ${mend}" \
  "a head whose commits git can't read is refused as unread"
[[ ${log%%ADDRESS IS RED*} == *$'\n'"git said: fatal: no stand-in reads the head's commits"* ]] || {
  echo "FAIL what git said of the head's commits stands above the refusal: ${log}" >&2
  failed=1
}
ran "${work}/origin" "${alike}" unread-main
refused "git could not read the last commits under origin's main, ${unread} ${count} ${mend}" \
  "a main whose commits git can't read is refused as unread"
[[ ${log%%ADDRESS IS RED*} == *$'\n'"git said: fatal: no stand-in reads main's commits"* ]] || {
  echo "FAIL what git said of main's commits stands above the refusal: ${log}" >&2
  failed=1
}

# The watch a step of tests is run under is read as the rule is and
# after it, and the log names it by the id git gives main's copy, in
# the first line that opens with its word.
of_part watch
ran "${work}/origin" "${alike}"
passed "the head's 2 commits bear the one address main does" \
  "a head on a main that holds a whole watch of a step is run"
rule_id=$(git hash-object "${rule_beside}")
watch_id=$(git hash-object "${watch_beside}")
first=$(grep -m 1 '^watched ' <<< "${log}") || first="no such line"
under=${log#*$'\n'"rule ${rule_id}"$'\n'}
[[ ${first} == "watched ${watch_id}" && ${under} != "${log}" &&
  ${under} == *"${first}"$'\n'* ]] || {
  echo "FAIL the log names the watch that was read, under the rule and once: ${log}" >&2
  failed=1
}
# A head's steps are watched by main's copy and never by the one it
# brings: its own, which would leave a file where it is run, isn't.
into "${work}/origin"
cut brought
printf '%s\n' ": > '${work}/planted-ran'" "watch_held \"\${H}\"" > "scripts/${part}"
git add scripts
brought=$(by "${ours}" "${ours}" "a head that brings a watch of a step of its own")
git checkout -q main
rm -f "${work}/planted-ran"
ran "${work}/origin" "${brought}"
passed "the head's one commit bears the one address main does" \
  "a head that brings a watch of its own is run"
[[ ! -e ${work}/planted-ran ]] || {
  echo "FAIL a head's steps are watched by main's copy, never by the head's own: ${log}" >&2
  failed=1
}
# A main that holds no watch of a step runs no step: git's words
# stand above the refusal, which names the call that says them.
seasoned_at "${work}/watchless-origin"
gate_laid
git rm -q "scripts/${part}"
by "${ours}" "${ours}" "a main that holds no watch of a step of tests" > /dev/null
cut watchless
watchless=$(by "${ours}" "${ours}" "a head on a main that holds no watch of a step")
ran "${work}/watchless-origin" "${watchless}"
unread_to "${watchless}"
refused "${want}" \
  "a main that holds no watch of a step of tests is refused as unread"
[[ ${log%%WATCHED IS RED*} == *$'\n'"git said: fatal: "*"${part}"* ]] || {
  echo "FAIL what git said of the watch it couldn't read stands above the refusal: ${log}" >&2
  failed=1
}
# Nor does one whose watch git lists and then can't read by its id,
# where the rule was read by its own.
ran "${work}/origin" "${alike}" unread-watch
unread_to "${alike}"
refused "${want}" \
  "a watch git lists and can't read by its id is refused as unread"
[[ ${log%%WATCHED IS RED*} == *$'\n'"git said: fatal: no stand-in reads the watch"* ]] || {
  echo "FAIL what git said of the watch it couldn't read by its id stands above: ${log}" >&2
  failed=1
}
# Nor one whose watch isn't whole, and no line of one that is no
# script to bash is run: its first here would leave a file.
rm -f "${work}/planted-ran"
unwhole "a watch cut short inside a function, which is no script to bash, watches no step" \
  -n -e "1i : > '${work}/planted-ran'" -e '1,/^threads() {/p'
[[ ${log%%WATCHED IS RED*} == *$'\n'"bash said: "*"syntax error"* &&
  ! -e ${work}/planted-ran ]] || {
  echo "FAIL what bash said of a watch cut short stands above, and none of it is run: ${log}" >&2
  failed=1
}
unwhole "a watch that ends before its last line watches no step" "\$d"
unwhole "a watch that holds nothing watches no step" -n ''
# Nor one whose watch is no plain file.
unplain "a watch that is a link watches no step, and where it points is not run" link
unplain "a watch that is a folder watches no step, and what it holds is not run" folder
unplain "another repository's commit where the watch was watches no step" commit
# Neither file passes in the other's place, since each ends in a
# word of its own: the rule laid where the watch was watches no
# step, and the watch laid where the rule was judges no head.
unwhole "the rule laid where the watch was watches no step" -n "1r ${rule_beside}"
of_part rule
unwhole "the watch laid where the rule was judges no head" -n "1r ${watch_beside}"
finish
