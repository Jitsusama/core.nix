#!/usr/bin/env bash
# The red-first check's cases, each a branch off one main in a repository
# made here: a test that fails on main's code passes the check, one that
# passes there fails it, and a change it can't judge (a base not its own,
# an attribute over no function, a merge, a commit that won't revert, a
# tree that won't compile, a test ignored or never named) fails it saying
# why. A stand-in cargo passes a test only where src/lib.rs names
# it, and reads the code as it stands in the tree it's run in. A build
# folder the caller shares with other trees is never the one main's
# code is built into.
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
unset CARGO_TARGET_DIR
failed=0

# As cargo says a run: each filter after `--` a test, `ok` where the code
# names it, else FAILED, beside a longer test the same filter matches that
# always passes; where `BUILT_INTO` names a file it writes the build
# folder it was given there; a file `broken` stops it compiling, a test listed in
# `ignored` is said ignored, one in `unbuilt` goes unnamed, and one in
# `panicking` is said as a `#[should_panic]` test, and one in `twin` has a
# passing namesake in another module. It runs under the shell
# running this, as a build's sandbox has no /usr/bin/env.
printf '#!%s\n' "${BASH}" > "${work}/cargo"
cat >> "${work}/cargo" << 'EOF'
if [[ -n ${BUILT_INTO:-} ]]; then
  echo "${CARGO_TARGET_DIR:-none}" > "${BUILT_INTO}"
fi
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
  if [[ -e twin ]] && grep -qx "${name}" twin; then
    echo "test other::${name} ... ok"
  fi
  if [[ -e unbuilt ]] && grep -qx "${name}" unbuilt; then
    continue
  fi
  if [[ -e ignored ]] && grep -qx "${name}" ignored; then
    echo "test tests::${name} ... ignored"
    continue
  fi
  said="tests::${name}"
  if [[ -e panicking ]] && grep -qx "${name}" panicking; then
    said="${said} - should panic"
  fi
  if grep -qw "${name}" src/lib.rs; then
    echo "test ${said} ... ok"
  else
    echo "test ${said} ... FAILED"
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

# Whether main's code was built into a folder under the shared one that
# names this tree, never the shared one itself, whose next reader would
# be another tree running this build as its own.
built_apart() {
  local why=$1 into
  into=$(< "${work}/built-into")
  if [[ ${into} != "${work}/shared/red-first-"?* ]]; then
    echo "FAIL ${why}: main's code was built into ${into}" >&2
    failed=1
  fi
}
BUILT_INTO="${work}/built-into" CARGO_TARGET_DIR="${work}/shared" \
  expect 0 main red "red: holds" "a shared build folder changes no verdict"
built_apart "a shared build folder is never built into"
first=$(< "${work}/built-into")
BUILT_INTO="${work}/built-into" CARGO_TARGET_DIR="${work}/shared" \
  expect 0 main red "red: holds" "a second run changes no verdict"
if [[ $(< "${work}/built-into") != "${first}" ]]; then
  echo "FAIL a tree's second run builds where its first did: ${first}" >&2
  failed=1
fi
BUILT_INTO="${work}/built-into" expect 0 main red "red: holds" \
  "no shared build folder changes no verdict"
if [[ $(< "${work}/built-into") != none ]]; then
  echo "FAIL with no shared build folder none is named: $(< "${work}/built-into")" >&2
  failed=1
fi

git checkout -q -b green main
add_test weak '#[test]'
commit 'test(src): a weak test'
echo 'other' > src/other.rs
commit 'fix(src): change something else'
expect 1 main green "prove nothing of HEAD's change: weak" \
  "a test main's code already passes fails the check"

git checkout -q -b paused main
printf '%s\n' '#[tokio::test(start_paused = true)]' '#[expect(' \
  '    clippy::unused_async,' '    reason = "it awaits nothing"' ')]' '#[cfg(unix)]' \
  'async fn paused() {}' >> src/tests.rs
commit 'test(src): a paused test'
echo 'plain weak paused' > src/lib.rs
commit 'fix(src): unpause'
expect 0 main paused "red: paused" \
  "an async test under attributes spanning lines is named"

git checkout -q -b stray main
add_test real '#[test]'
printf '%s\n' '#[test]' '#[ignore]' 'const NOT_A_TEST: u8 = 0;' >> src/tests.rs
commit 'test(src): a stray attribute'
echo 'plain weak real' > src/lib.rs
commit 'fix(src): pass the real one'
expect 2 main stray "over no function" "a test attribute over no function can't be judged"

git checkout -q -b panics main
add_test panics '#[test]' '#[should_panic]'
echo panics > panicking
commit 'test(src): it panics'
echo 'plain weak panics' > src/lib.rs
commit 'fix(src): panic'
expect 0 main panics "red: panics" "a should_panic test is read"

git checkout -q -b twins main
add_test twinned '#[test]'
echo twinned > twin
commit 'test(src): a test with a namesake'
echo 'plain weak twinned' > src/lib.rs
commit 'fix(src): pass it'
expect 2 main twins "disagree with twinned" \
  "a namesake elsewhere that passes can't make a red test green"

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
expect 2 main unnamed "skipped is ignored" "an ignored test can't be judged"

git checkout -q -b unbuilt main
add_test lost '#[test]'
echo lost > unbuilt
commit 'test(src): a test never built'
echo 'plain weak lost' > src/lib.rs
commit 'fix(src): pass it'
expect 2 main unbuilt "named no result for lost" "a test the run never names can't be judged"

git checkout -q -b merged main
git checkout -q -b side main
echo 'side' > src/side.rs
commit 'fix(src): beside'
git checkout -q merged
add_test joined '#[test]'
commit 'test(src): joined'
git merge -q --no-edit side
expect 2 main merged "holds merges" "a range holding a merge can't be judged"
expect 2 side red "isn't an ancestor" "a base HEAD doesn't hold can't be judged"

exit "${failed}"
