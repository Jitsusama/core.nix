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
  if ((code != want)) || [[ ${said} != *"${words}"* ]]; then
    echo "FAIL ${why}: it ended ${code}, saying: ${said}" >&2
    failed=1
  fi
}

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

finish
