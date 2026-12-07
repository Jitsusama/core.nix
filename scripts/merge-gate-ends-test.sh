#!/usr/bin/env bash
# The merge gate's cases for how it ends, in a repository of its own
# made here: 0 with its yes, 1 or 3 with a refusal it chose, and with
# none of those where it judged nothing, since whatever asked reads
# the end as the gate's answer.
#
#   merge-gate-ends-test.sh GATE COUNTS
set -euo pipefail

usage="merge-gate-ends-test.sh GATE COUNTS"
gate=$(realpath "${1:?Name the gate: ${usage}}")
counts=$(realpath "${2:?Name the counts: ${usage}}")
# shellcheck source=scripts/gate-test-kit.sh
source "$(dirname "${BASH_SOURCE[0]}")/gate-test-kit.sh"

git init -q --bare -b main "${work}/origin.git"
git clone -q "${work}/origin.git" "${work}/tree" 2> /dev/null
cd "${work}/tree"
mkdir nix
cp "${counts}" nix/counts.sh
git add nix
first=$(commit first)
git push -q origin HEAD:main
head=$(commit head)
pass "${head}"

# Whether the gate, asked with what follows `why`, ended `want` and
# said `words`.
ends() {
  local want=$1 words=$2 why=$3 said code=0
  shift 3
  said=$(bash "${gate}" "$@" 2>&1) || code=$?
  said_last=${said}
  if ((code != want)) || [[ ${said} != *"${words}"* ]]; then
    echo "FAIL ${why}: it ended ${code}, saying: ${said}" >&2
    failed=1
  fi
}
# What the gate said when last asked so.
said_last=""

# Its yes ends 0, of a head and of a main, and so does the naming of
# its checks.
ends 0 "holds main and every check a merge waits for passed there" \
  "the gate's yes to a head ends 0" "${head}"
pass_as_main "${first}"
ends 0 "passed every Linux check" "its yes to a main ends 0" --after "${first}"
ends 0 "checks.x86_64-linux.merge-gate-holds" "naming its checks ends 0" --asks
# A refusal it chose ends 1.
ends 1 "Name the commit by its whole sha" "a commit not named whole ends 1" "${head:0:12}"
ends 1 "isn't on main" "a head asked of as a landing ends 1" --after "${head}"
ends 1 "both whole" "a passed tip not named whole ends 1" --remade "${head:0:12}" "${head}"
ends 1 "and no commit" "the checks asked for with a commit ends 1" --asks "${head}"
# A list left empty names nothing, and that ends 1 too.
sed '/^after=(/,/^)/{/^  /d;}' "${gate}" > "${work}/emptied.sh"
gate="${work}/emptied.sh" ends 1 "the gate names no check there" \
  "a list with nothing in it ends 1" --asks --after
unbuilt=$(commit unbuilt)
ends 1 "nothing kept in" "a head no check passed at ends 1" "${unbuilt}"
git checkout -q -b aside "${first}^{commit}"
git commit -q --allow-empty -m "main moves"
git push -q origin HEAD:main
ends 1 "doesn't hold main as it is now" "a head that doesn't hold main ends 1" "${head}"
# And 3 where all it refuses is that a pass carries.
onto=$(git rev-parse HEAD)
git checkout -q -b again "${onto}"
remade=$(commit remade)
ends 3 "so no pass at it carries" \
  "a tip that is no line of merges, asked of as one made again, ends 3" \
  --remade "${head}" "${remade}"

# A git that fails under the gate with an end of its own stops the gate
# with that end and git's words: 2 is no answer of the gate's.
real_git=$(command -v git)
mkdir "${work}/failing-git"
cat > "${work}/failing-git/git" << EOF_GIT
#!${BASH}
if [[ \$1 == ls-tree ]]; then
  echo "fatal: the tree can't be listed" >&2
  exit "\${GIT_ENDS}"
fi
exec "${real_git}" "\$@"
EOF_GIT
chmod +x "${work}/failing-git/git"
pass "${remade}"
PATH="${work}/failing-git:${PATH}" GIT_ENDS=2 ends 2 "the tree can't be listed" \
  "a git that ends 2 under the gate stops it with 2 and git's words" "${remade}"

# One that ends as the gate's own answers do is no answer of the
# gate's: it ends 4, saying it judged nothing, under git's words.
# Until the change after 7 December 2026 it ended as git did, and the
# train read a git that ended 1 as the gate's considered no.
# The gate's scratch folder is made under the folder named here, so a
# case can see that none is left.
mkdir "${work}/scratch"
for as_git in 1 3; do
  TMPDIR="${work}/scratch" PATH="${work}/failing-git:${PATH}" GIT_ENDS=${as_git} \
    ends 4 "so it judged nothing" \
    "a git that ends ${as_git} under the gate is no refusal of the gate's" "${remade}"
  # In that one run, and above: what failed is read before the gate's
  # word that something did.
  above=${said_last%%merge-gate: the gate ended*}
  if [[ ${above} == "${said_last}" || ${above} != *"the tree can't be listed"* ]]; then
    echo "FAIL and git's own words stand above the gate's, not: ${said_last}" >&2
    failed=1
  fi
  left=$(ls -A "${work}/scratch")
  if [[ -n ${left} ]]; then
    echo "FAIL and the gate's scratch folder is gone after an end it didn't" \
      "choose, not left as ${left}" >&2
    failed=1
  fi
done
# The same after an end it chose, a head refused once its tree was
# written out.
unpassed=$(commit unpassed)
TMPDIR="${work}/scratch" ends 1 "nothing kept in" \
  "a head on main no check passed at is refused, its tree written out" "${unpassed}"
left=$(ls -A "${work}/scratch")
if [[ -n ${left} ]]; then
  echo "FAIL and the gate's scratch folder is gone after a refusal, not left" \
    "as ${left}" >&2
  failed=1
fi
# Nor is the end of a copy cut short, which runs out having said
# nothing and, until that change, ended well.
sed '/^# The lists themselves, asked for by name/q' "${gate}" > "${work}/cut-short.sh"
if cmp -s "${gate}" "${work}/cut-short.sh"; then
  echo "FAIL the gate holds no line to cut its copy short at, so the case" \
    "below shows nothing" >&2
  failed=1
fi
gate="${work}/cut-short.sh" ends 4 "so it judged nothing" \
  "a copy of the gate cut short ends 4, not well" --asks
# The same read off a pipe, as the train reads main's copy.
code=0
said=$(bash -s -- --asks < "${work}/cut-short.sh" 2>&1) || code=$?
if ((code != 4)) || [[ ${said} != *"so it judged nothing"* ]]; then
  echo "FAIL a copy cut short and read off a pipe ends 4, not well: it ended" \
    "${code}, saying: ${said}" >&2
  failed=1
fi
# A name never set stops the gate as bash stops it, which ends 1 and is
# no refusal either.
sed "/^# The lists themselves, asked for by name/i\\
: \"\${never_named}\"" "${gate}" > "${work}/unnamed.sh"
gate="${work}/unnamed.sh" ends 4 "so it judged nothing" \
  "a name never set under the gate ends 4, not as a refusal does" --asks
if [[ ${said_last} != *"never_named"* ]]; then
  echo "FAIL and bash's own words name it above the gate's, not: ${said_last}" >&2
  failed=1
fi
# A gate that is killed ends as whatever killed it left it, which is no
# answer of its own, and leaves no scratch folder. The stand-in git
# kills the gate that runs it, where the gate lists a tree.
cat > "${work}/failing-git/git" << EOF_GIT
#!${BASH}
if [[ \$1 == ls-tree ]]; then
  if [[ -n \${GIT_KILLS:-} ]]; then
    kill -TERM "\${GIT_KILLS}"
    exit 0
  fi
  echo "fatal: the tree can't be listed" >&2
  exit "\${GIT_ENDS}"
fi
exec "${real_git}" "\$@"
EOF_GIT
code=0
said=$(TMPDIR="${work}/scratch" PATH="${work}/failing-git:${PATH}" \
  bash -c 'GIT_KILLS=$$ exec bash "$@"' killed "${gate}" "${remade}" 2>&1) || code=$?
if ((code == 0 || code == 1 || code == 3)); then
  echo "FAIL a gate that is killed ends as no answer of its own: it ended" \
    "${code}, saying: ${said}" >&2
  failed=1
fi
left=$(ls -A "${work}/scratch")
if [[ -n ${left} ]]; then
  echo "FAIL and a gate that is killed leaves no scratch folder, not ${left}" >&2
  failed=1
fi
# A head whose tree git can't write out is refused, as no asking again
# would change it: until that change the gate ended as git did, and
# the train told its writer to land it again, each time.
long=$(printf 'x%.0s' {1..300})
GIT_INDEX_FILE="${work}/long-index" git read-tree "${remade}"
blob=$(git hash-object -w said)
GIT_INDEX_FILE="${work}/long-index" git update-index --add \
  --cacheinfo "100644,${blob},${long}"
tree=$(GIT_INDEX_FILE="${work}/long-index" git write-tree)
unwritable=$(git commit-tree "${tree}" -p "${remade}" -m "a name too long to write")
pass "${unwritable}"
ends 1 "git can't write ${unwritable:0:12}'s tree out" \
  "a head whose tree can't be written out is refused by the gate itself" "${unwritable}"

finish
