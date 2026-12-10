#!/usr/bin/env bash
# The red-first check's cases of a test whose function's line alone is
# new: git lays a new test's lines over those of one cut beside it, so
# the test attribute above reads as unchanged. Each is a branch off
# one main in a repository made here, with a stand-in cargo that
# passes a test only where src/lib.rs names it. A test laid over a
# cut one is judged as any test added is, red or weak or pinned; a
# test whose words alone changed, one whose function's line changed
# under the same name, and one that stood and was laid over a
# neighbour's line are no tests added; the attribute is seen however
# far above its function it stands, over more attributes, comments
# and empty lines, and waits for no function past any other line or
# its file's end; and only the target that holds such a test is
# built.
#
#   red-first-names-test.sh RED_FIRST
set -euo pipefail

usage="red-first-names-test.sh RED_FIRST"
check=$(realpath "${1:?Name the check: ${usage}}")
work=$(mktemp -d)
trap 'rm -rf "${work}"' EXIT
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1
export GIT_AUTHOR_NAME=red GIT_AUTHOR_EMAIL=red@example.org
export GIT_COMMITTER_NAME=red GIT_COMMITTER_EMAIL=red@example.org

# What a shell may hold of where a repository lies, as git gives a
# hook, is set aside before the repository below is made.
git_own=$(git rev-parse --local-env-vars)
while IFS= read -r git_name; do
  [[ -z ${git_name} ]] || unset "${git_name}"
done <<< "${git_own}"
unset git_own git_name
unset CARGO_TARGET_DIR RUSTC_WORKSPACE_WRAPPER RED_FIRST_THREADS CARGO_BUILD_JOBS CARGO_TERM_COLOR
failed=0

# As cargo says a run: it compiled the tree it ran in, then each
# filter after `--` a test, `ok` where the code names it, else FAILED
# and said again as libtest says a failure; where `BUILT_FOR` names a
# file it writes the targets it was asked there, `every target` for
# none. It runs under the shell running this, as a build's sandbox
# has no /usr/bin/env.
printf '#!%s\n' "${BASH}" > "${work}/cargo"
cat >> "${work}/cargo" << 'EOF'
[[ $1 == test ]] && shift
[[ $1 == --no-fail-fast ]] && shift
targets=""
while (($#)) && [[ $1 != -- ]]; do
  targets+="${targets:+ }$1"
  shift
done
[[ ${1:-} == -- ]] && shift
if [[ -n ${BUILT_FOR:-} ]]; then
  echo "${targets:-every target}" >> "${BUILT_FOR}"
fi
echo "   Compiling stand-in v0.1.0 ($(pwd -P))"
code=0
blocks=""
again=""
for name in "$@"; do
  if grep -qw "${name}" src/lib.rs; then
    echo "test tests::${name} ... ok"
  else
    echo "test tests::${name} ... FAILED"
    blocks+="---- tests::${name} stdout ----"$'\n'
    blocks+="thread 'tests::${name}' panicked: it held nothing here"$'\n\n'
    again+="    tests::${name}"$'\n'
    code=101
  fi
done
if [[ -n ${blocks} ]]; then
  printf '\nfailures:\n\n%s\nfailures:\n%s\n' "${blocks}" "${again}"
  echo "test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out"
fi
exit "${code}"
EOF
chmod +x "${work}/cargo"
export RED_FIRST_CARGO="${work}/cargo"

# As flock says it holds the file a shell has open.
printf '#!%s\nexit 0\n' "${BASH}" > "${work}/flock"
chmod +x "${work}/flock"
export RED_FIRST_FLOCK="${work}/flock"

# Main: code that names five words, and tests of four of them, each
# of which passes there. A line that is no other's stands between
# the tests, so git has one way to lay each change below. The second
# test stands under one attribute more, the third under one twelve
# lines long, the last, as one in a module and awaited, under a test
# attribute of three lines, and the one outside `src` under a line
# of comment and an empty one. Beside them: a string a line of which reads as a
# test attribute, over a function that is no test; a file that ends
# in an attribute left open, as one cut short; and a file of one
# function, which git lists after it.
git init -q -b main "${work}/tree"
cd "${work}/tree"
mkdir src tests
echo 'plain weak calm still spare' > src/lib.rs
long=('#[expect(')
for lint in one two three four five six seven eight nine ten; do
  long+=("    clippy::${lint},")
done
printf '%s\n' '// tests' '#[test]' 'fn calm() {}' '// between' '#[test]' '#[cfg(unix)]' \
  'fn still() {' '    let _ = 1;' '}' '// further' '#[test]' "${long[@]}" ')]' 'fn weak() {}' \
  '    // paused' '    #[tokio::test(' '        start_paused = true,' '    )]' \
  '    pub(crate) async fn plain() {}' '// end' \
  > src/tests.rs
printf '%s\n' '// outside' '#[test]' '// said of it' '' 'fn calm() {}' '// end' > tests/outside.rs
printf '%s\n' 'const SHOWN: &str = r"' '#[test]' '";' 'fn helper() {}' > src/shown.rs
printf '%s\n' 'fn early() {}' '#[test]' '#[expect(' > src/ends.rs
echo 'fn last() {}' > src/zed.rs
git add src tests
git commit -q -m 'feat: start'

# Commits what's staged under a subject.
commit() {
  git add -A
  git commit -q -m "$1"
}

# A file with the first line holding `was` holding `now` there instead.
relaid() {
  local file=$1 was=$2 now=$3 line lines="" met=""
  while IFS= read -r line; do
    if [[ -z ${met} && ${line} == "${was}" ]]; then
      line=${now}
      met=1
    fi
    lines+=${line}$'\n'
  done < "${file}"
  if [[ -z ${met} ]]; then
    echo "FAIL ${file} holds no line ${was} to lay ${now} over" >&2
    failed=1
  fi
  printf '%s' "${lines}" > "${file}"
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

# Whether git lays the change BASE..BRANCH as these cases need it: the
# line `was` cut and `now` added, under a test attribute that stands.
# A git that laid it otherwise would have the cases below pass or
# fail for another reason than the one each names.
laid_over() {
  local branch=$1 was=$2 now=$3 shown
  shown=$(git diff --no-color --unified=1 main "${branch}" -- '*.rs')
  if [[ ${shown} != *$'\n'" #[test]"$'\n'"-${was}"$'\n'"+${now}"$'\n'* ]]; then
    echo "FAIL git lays ${now} over ${was} under a test attribute that stands: ${shown}" >&2
    failed=1
  fi
}

# The change of 10 December 2026 itself: a new test whose function's
# line git lays over a cut test's, under that test's attribute. It
# was named by nothing, so a run said the change added no test, or
# one test fewer than it did.
git checkout -q -b over main
relaid src/tests.rs 'fn calm() {}' 'fn holds() {}'
commit 'test(src): hold it'
echo 'plain weak calm still spare holds' > src/lib.rs
commit 'fix(src): make it hold'
laid_over over 'fn calm() {}' 'fn holds() {}'
expect 0 main over "red: holds" "a test laid over a cut one's line is named and judged"
expect 0 main over "1 red first, 0 pins that passed before." "and counted"

git checkout -q -b over-weak main
relaid src/tests.rs 'fn calm() {}' 'fn spare() {}'
commit 'test(src): a weak test'
echo 'other' > src/other.rs
commit 'fix(src): change something else'
laid_over over-weak 'fn calm() {}' 'fn spare() {}'
expect 1 main over-weak "prove nothing of HEAD's change: spare" \
  "a test laid over a cut one's line that main's code passes fails the check"

# An async test, and one others may call, is laid over a cut one's
# line as any is. A function added straight under one is no test:
# the attribute stands over the first alone.
git checkout -q -b over-async main
relaid src/tests.rs 'fn calm() {}' '    pub(crate) async fn holds() {}'
commit 'test(src): hold it'
echo 'plain weak calm still spare holds' > src/lib.rs
commit 'fix(src): make it hold'
expect 0 main over-async "red: holds" "an async test laid over a cut one's line is named"
relaid src/tests.rs '// between' 'fn helper() {}'
commit 'fix(src): a function under it'
expect 0 main over-async "1 red first, 0 pins that passed before." \
  "a function added under a test laid over a cut one's line is no test"

# What was no test added is none still: a test whose words changed
# under the line that names it, and one whose line changed and kept
# its name.
git checkout -q -b words main
relaid src/tests.rs '    let _ = 1;' '    let _ = 2;'
commit 'test(src): ask more of it'
echo 'plain weak calm still spare more' > src/lib.rs
commit 'fix(src): more'
expect 0 main words "adds no test" "a test whose words changed is no test added"

git checkout -q -b signed main
relaid src/tests.rs 'fn calm() {}' 'async fn calm() {}'
commit 'test(src): await in it'
echo 'plain weak calm still spare more' > src/lib.rs
commit 'fix(src): more'
laid_over signed 'fn calm() {}' 'async fn calm() {}'
expect 0 main signed "adds no test" "a test whose line changed and kept its name is no test added"

# A test that stood, its line laid over a neighbour's as one above it
# is cut or one below it added, is no test added either, whether its
# own line is cut further down or further up: it passes on main's
# code by its nature, and named it would fail every such change.
git checkout -q -b up main
relaid src/tests.rs 'fn calm() {}' 'fn still() {}'
relaid src/tests.rs 'fn still() {' 'fn holds() {'
commit 'test(src): hold it where the second stood'
echo 'plain weak calm still spare holds' > src/lib.rs
commit 'fix(src): make it hold'
laid_over up 'fn calm() {}' 'fn still() {}'
expect 0 main up "1 red first, 0 pins that passed before." \
  "a test that stood, laid over a cut one's line above its own, is no test added"
expect 0 main up "red: holds" "and the test laid over its line, under one attribute more, is"

git checkout -q -b down main
relaid src/tests.rs 'fn still() {' 'fn calm() {'
relaid src/tests.rs 'fn calm() {}' 'fn holds() {}'
commit 'test(src): hold it where the first stood'
echo 'plain weak calm still spare holds' > src/lib.rs
commit 'fix(src): make it hold'
laid_over down 'fn calm() {}' 'fn holds() {}'
expect 0 main down "1 red first, 0 pins that passed before." \
  "a test that stood, laid over a cut one's line below its own, is no test added"
echo '// more' >> src/zed.rs
commit 'fix(src): say more in a file git lists later'
expect 0 main down "1 red first, 0 pins that passed before." \
  "nor is it one once a later file's patch has been read"

# One cut from a file and laid over a cut test's line in another is
# a test added there, as one moved whole is: what a file's patch
# cuts says nothing of the next file's.
git checkout -q -b crossed main
relaid src/tests.rs 'fn still() {' 'fn holds() {'
relaid tests/outside.rs 'fn calm() {}' 'fn still() {}'
commit 'test(src): hold it, and move one'
echo 'plain weak calm still spare holds' > src/lib.rs
commit 'fix(src): make it hold'
expect 1 main crossed "prove nothing of HEAD's change: still" \
  "a test cut from one file and laid over a cut one's line in another is added there"

# What reads as a test attribute and stands over no function names
# none further down: a line of a string, with a function given a new
# name under the string's end, and an attribute a file ends in, with
# a function given a new name in the file after it.
git checkout -q -b stringed main
relaid src/shown.rs 'fn helper() {}' 'fn helper_two() {}'
commit 'fix(src): name it otherwise'
expect 0 main stringed "adds no test" \
  "a function under a string's line that reads as a test attribute is no test"

git checkout -q -b stringed-anew main
relaid src/shown.rs '";' '"; // shown'
relaid src/shown.rs 'fn helper() {}' 'fn helper_two() {}'
commit 'fix(src): name it otherwise, and say what it is'
expect 0 main stringed-anew "adds no test" \
  "nor is it one where the line that ends the string is new"

git checkout -q -b ended main
relaid src/ends.rs 'fn early() {}' 'fn early_on() {}'
relaid src/zed.rs 'fn last() {}' 'fn last_one() {}'
commit 'fix(src): name two otherwise'
expect 0 main ended "adds no test" \
  "an attribute a file ends in names no function of the file after it"

# A pin laid over a cut test's line is a pin: run on main's code,
# where it must pass, and counted apart. One a later commit rewrote
# is judged as any test is.
git checkout -q -b pin-over main
relaid src/tests.rs 'fn calm() {}' 'fn spare() {}'
commit 'test(src): pin that it is spare'
relaid tests/outside.rs 'fn calm() {}' 'fn holds() {}'
commit 'test(src): hold it'
echo 'plain weak calm still spare holds' > src/lib.rs
commit 'fix(src): make it hold'
expect 0 main pin-over "pin: spare" "a pin laid over a cut test's line is a pin"
expect 0 main pin-over "1 red first, 1 pin that passed before." \
  "and is counted apart from the test judged beside it"

git checkout -q -b pin-rewritten main
relaid src/tests.rs 'fn calm() {}' 'fn spare() {}'
commit 'test(src): pin that it is spare'
relaid src/tests.rs 'fn spare() {}' 'fn spare() { let _ = 1; }'
echo 'other' > src/other.rs
commit 'fix(src): change something else'
expect 1 main pin-rewritten "prove nothing of HEAD's change: spare" \
  "a pin laid over a cut test's line that a fix rewrote is judged as any test"

# The attribute is seen however far above the function it stands
# over: here thirteen lines, further than a patch's few lines of
# what stands would show.
git checkout -q -b far main
relaid src/tests.rs 'fn weak() {}' 'fn holds() {}'
commit 'test(src): hold it'
echo 'plain weak calm still spare holds' > src/lib.rs
commit 'fix(src): make it hold'
expect 0 main far "red: holds" \
  "a test attribute thirteen lines above the function laid under it is seen"

# A test attribute that spans lines is one that stands, as any.
git checkout -q -b spanning main
relaid src/tests.rs '    pub(crate) async fn plain() {}' '    pub(crate) async fn holds() {}'
commit 'test(src): hold it'
echo 'plain weak calm still spare holds' > src/lib.rs
commit 'fix(src): make it hold'
expect 0 main spanning "red: holds" \
  "a test laid over a cut one's line under an attribute of three lines is named"
relaid src/tests.rs 'fn weak() {}' '    pub(crate) async fn plain() {}'
commit 'test(src): drop one, and move the awaited one over its line'
expect 0 main spanning "1 red first, 0 pins that passed before." \
  "and the awaited one that stood, laid over a cut one's line, is no test added"

# Only the target that holds a test laid over a cut one is built, as
# for any test added: the names read file by file are the names read
# of the whole change.
git checkout -q -b outside main
relaid tests/outside.rs 'fn calm() {}' 'fn holds() {}'
commit 'test(src): hold it outside'
echo 'plain weak calm still spare holds' > src/lib.rs
commit 'fix(src): make it hold'
rm -f "${work}/built-for"
BUILT_FOR="${work}/built-for" CARGO_TARGET_DIR="${work}/shared" \
  expect 0 main outside "red: holds" "a test laid over a cut one's line outside src, under a comment and an empty line, is judged"
if [[ $(< "${work}/built-for") != "--test outside" ]]; then
  echo "FAIL only the program holding the test is built: $(< "${work}/built-for")" >&2
  failed=1
fi

if ((failed)); then
  exit 1
fi
echo "red-first-names-test: every case held"
