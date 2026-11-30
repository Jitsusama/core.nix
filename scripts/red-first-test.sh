#!/usr/bin/env bash
# The red-first check's cases, each a branch off one main in a repository
# made here: a test that fails on main's code passes the check, one that
# passes there fails it, and a change it can't judge (a merge, a commit
# that won't revert, a tree that won't compile, a test never run) fails it
# saying why. A stand-in cargo passes a test only where src/lib.rs names
# it, and reads the code as it stands in the tree it's run in.
#
#   red-first-test.sh RED_FIRST
set -euo pipefail

usage="red-first-test.sh RED_FIRST"
check=$(realpath "${1:?Name the check: ${usage}}")
work=$(mktemp -d)
trap 'rm -rf "${work}"' EXIT
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1
export GIT_AUTHOR_NAME=red GIT_AUTHOR_EMAIL=red@example.org
export GIT_COMMITTER_NAME=red GIT_COMMITTER_EMAIL=red@example.org
failed=0

# As cargo says a run: each filter after `--` a test, `ok` where the code
# names it, else FAILED, beside a longer test the same filter matches that
# always passes; a file `broken` stops it compiling, and a test listed in
# `ignored` goes unnamed. It runs under the shell running this, as a
# build's sandbox has no /usr/bin/env.
printf '#!%s\n' "${BASH}" > "${work}/cargo"
cat >> "${work}/cargo" << 'EOF'
if [[ -e broken ]]; then
  echo 'error[E0425]: cannot find value `gone` in this scope'
  echo 'error: could not compile `mycelium` (lib test) due to 1 previous error'
  exit 101
fi
[[ $1 == test ]] && shift
[[ $1 == --no-fail-fast ]] && shift
[[ $1 == -- ]] && shift
code=0
for name in "$@"; do
  echo "test tests::${name}_and_more ... ok"
  if [[ -e ignored ]] && grep -qx "${name}" ignored; then
    continue
  fi
  if grep -qw "${name}" src/lib.rs; then
    echo "test tests::${name} ... ok"
  else
    echo "test tests::${name} ... FAILED"
    code=101
  fi
done
exit "${code}"
EOF
chmod +x "${work}/cargo"
export RED_FIRST_CARGO="${work}/cargo"

git init -q -b main "${work}/tree"
cd "${work}/tree"
mkdir src
echo 'plain weak' > src/lib.rs
echo '// tests' > src/tests.rs
git add src
git commit -q -m 'feat: start'

# Commits what's staged under a subject.
commit() {
  git add -A
  git commit -q -m "$1"
}

# A test file holding one more test, under the attributes given.
add_test() {
  local name=$1
  shift
  printf '%s\n' "$@" "fn ${name}() {}" >> src/tests.rs
}

# Whether the check, run over BASE..BRANCH, exits `code` and says `words`.
expect() {
  local code=$1 base=$2 branch=$3 words=$4 why=$5 said got=0
  said=$(bash "${check}" "${base}" "${branch}" 2>&1) || got=$?
  if ((got != code)) || [[ ${said} != *"${words}"* ]]; then
    echo "FAIL ${why}: it exited ${got}, saying: ${said}" >&2
    failed=1
  fi
}

git checkout -q -b red main
add_test holds '#[test]'
commit 'test(src): hold it'
echo 'plain weak holds' > src/lib.rs
commit 'fix(src): make it hold'
expect 0 main red "red: holds" "a test its fix makes pass is red on main's code"
RED_FIRST_CARGO="${work}/no-such-cargo" expect 2 main red "said no test's result" \
  "a cargo that never runs can't be judged"

git checkout -q -b green main
add_test weak '#[test]'
commit 'test(src): a weak test'
echo 'other' > src/other.rs
commit 'fix(src): change something else'
expect 1 main green "prove nothing of HEAD's change: weak" \
  "a test main's code already passes fails the check"

git checkout -q -b paused main
add_test paused '#[tokio::test(start_paused = true)]' '#[cfg(unix)]'
printf '%s\n' '#[test]' '#[ignore]' 'const NOT_A_TEST: u8 = 0;' >> src/tests.rs
commit 'test(src): a paused test'
echo 'plain weak paused' > src/lib.rs
commit 'fix(src): unpause'
expect 0 main paused "red: paused" "an async test under two attributes is named"

git checkout -q -b none main
echo 'plain weak more' > src/lib.rs
commit 'fix(src): no test'
expect 0 main none "adds no test" "a change adding no test has nothing to judge"

git checkout -q -b tangled main
echo 'plain weak tangled' > src/lib.rs
commit 'fix(src): the fix'
add_test tangled '#[test]'
echo 'plain weak tangled again' > src/lib.rs
commit 'test(src): a test that moves the fix'
expect 2 main tangled "doesn't revert cleanly" \
  "a fix the test commit after it rewrote can't be laid back"

git checkout -q -b compiles main
touch broken
commit 'feat: broken on its base'
git checkout -q -b fixed-build compiles
add_test builds '#[test]'
commit 'test(src): it builds'
rm broken
echo 'plain weak builds' > src/lib.rs
commit 'fix(src): mend the build'
expect 2 compiles fixed-build "doesn't compile" \
  "a tree that doesn't compile without the fix can't be judged"

git checkout -q -b unnamed main
add_test skipped '#[test]'
echo skipped > ignored
commit 'test(src): a skipped test'
echo 'plain weak skipped' > src/lib.rs
commit 'fix(src): pass it'
expect 2 main unnamed "named no result for skipped" "a test the run never names can't be judged"

git checkout -q -b merged main
git checkout -q -b side main
echo 'side' > src/side.rs
commit 'fix(src): beside'
git checkout -q merged
add_test joined '#[test]'
commit 'test(src): joined'
git merge -q --no-edit side
expect 2 main merged "holds merges" "a range holding a merge can't be judged"

exit "${failed}"
