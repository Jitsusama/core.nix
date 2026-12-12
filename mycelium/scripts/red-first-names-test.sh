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
# built. A head that only takes back merges on main's own line, a
# merge of this shape among them, owes nothing; one that does
# anything more or says anything less, and one that lays down again
# a change main took back, is judged as any change is. Long because
# each shape git lays a test's lines in is a branch of its own.
#
#   red-first-names-test.sh RED_FIRST
set -euo pipefail

usage="red-first-names-test.sh RED_FIRST"
check=$(realpath "${1:?Name the check: ${usage}}")
work=$(mktemp -d)
trap 'rm -rf "${work}"' EXIT
# A crate under a folder of its repository is asked of where
# GATE_TEST_UNDER names the folder, as crate-under-kit.sh says.
# shellcheck source=scripts/crate-under-kit.sh
source "$(dirname "${BASH_SOURCE[0]}")/crate-under-kit.sh"
check=$(tried_copy "${check}")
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
unset RED_FIRST_MAIN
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
into "${work}/tree"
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

# Whether the check, run over BASE..BRANCH, judges it as any change
# and for the reason the case names: it ends other than 0, says
# `words`, and says nothing of a head that only takes back what main
# held.
judged() {
  local base=$1 branch=$2 words=$3 why=$4 said got=0
  said=$(bash "${check}" "${base}" "${branch}" 2>&1) || got=$?
  if ((got == 0)) || [[ ${said} != *"${words}"* || ${said} == *"only takes back what"* ]]; then
    echo "FAIL ${why}: it exited ${got}, saying: ${said}" >&2
    failed=1
  fi
}

# Whether the check, run over BASE..BRANCH, says nothing of `words`.
unsaid() {
  local base=$1 branch=$2 words=$3 why=$4 said
  said=$(bash "${check}" "${base}" "${branch}" 2>&1) || true
  if [[ ${said} == *"${words}"* ]]; then
    echo "FAIL ${why}: it said: ${said}" >&2
    failed=1
  fi
}

# Whether git lays the change BASE..BRANCH as these cases need it: the
# line `was` cut and `now` added, under a test attribute that stands.
# A git that laid it otherwise would have the cases below pass or
# fail for another reason than the one each names. BASE is main where
# none is named.
laid_over() {
  local branch=$1 was=$2 now=$3 base=${4:-main} shown
  shown=$(git diff --no-color --unified=1 "${base}" "${branch}" -- '*.rs')
  if [[ ${shown} != *$'\n'" #[test]"$'\n'"-${was}"$'\n'"+${now}"$'\n'* ]]; then
    echo "FAIL git lays ${now} over ${was} under a test attribute that stands: ${shown}" >&2
    failed=1
  fi
}

# A file with its first line holding `was` cut from it.
gone() {
  local file=$1 was=$2 line lines="" met=""
  while IFS= read -r line; do
    if [[ -z ${met} && ${line} == "${was}" ]]; then
      met=1
      continue
    fi
    lines+=${line}$'\n'
  done < "${file}"
  if [[ -z ${met} ]]; then
    echo "FAIL ${file} holds no line ${was} to cut" >&2
    failed=1
  fi
  printf '%s' "${lines}" > "${file}"
}

# Whether git lays the change BASE..BRANCH with the line `under`
# straight under the line `over`, each said with its mark.
laid_under() {
  local branch=$1 over=$2 under=$3 base=${4:-main} shown
  shown=$(git diff --no-color --unified=1 "${base}" "${branch}" -- '*.rs')
  if [[ ${shown}$'\n' != *$'\n'"${over}"$'\n'"${under}"$'\n'* ]]; then
    echo "FAIL git lays ${under} straight under ${over}: ${shown}" >&2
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
expect 0 main over "1 red first, 0 pins that passed before. Named by the plain reading alone: 0." \
  "and counted, with what the plain reading alone names, which is nothing"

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

# So is one cut whole from further up the file, its attribute with
# it, and laid over a cut test's line: it stood.
git checkout -q -b moved main
gone src/tests.rs '#[test]'
gone src/tests.rs 'fn calm() {}'
relaid src/tests.rs 'fn weak() {}' 'fn calm() {}'
commit 'test(src): hold it further down'
echo 'other' > src/other.rs
commit 'fix(src): change something else'
laid_under moved '-#[test]' '-fn calm() {}'
laid_under moved '-fn weak() {}' '+fn calm() {}'
expect 0 main moved "adds no test" \
  "a test cut whole and laid over a cut one's line further down is no test added"

# A function of the name cut from the file that was no test says
# nothing of a test. The line asked of here holds such a function at
# its file's end.
git checkout -q -b helped main
echo 'fn sends() {}' >> src/tests.rs
commit 'feat(src): a function that is no test'
git checkout -q -b named-as helped
relaid src/tests.rs 'fn sends() {}' 'fn sends(_: u8) {}'
relaid src/tests.rs 'fn calm() {}' 'fn sends() {}'
commit 'test(src): send it'
echo 'plain weak calm still spare sends' > src/lib.rs
commit 'fix(src): make it send'
laid_over named-as 'fn calm() {}' 'fn sends() {}' helped
laid_under named-as '-fn sends() {}' '+fn sends(_: u8) {}' helped
expect 0 helped named-as "red: sends" \
  "a test laid over a cut one's line is named though the file cuts a function of its name that was no test"
expect 0 helped named-as "1 red first, 0 pins that passed before." "and counted"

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

# A change of pins alone isn't built, the suite at HEAD running what
# it adds; one whose pin is laid over a cut test's line under a
# `#[cfg` of that test's own is, since under it the pin may never
# run and no added line says so: until the change after 10 December
# 2026's second it was passed unbuilt.
git checkout -q -b pin-alone main
relaid src/tests.rs 'fn calm() {}' 'fn spare() {}'
commit 'test(src): pin that it is spare'
expect 0 main pin-alone "Nothing judged" "a pin alone, laid over a cut test's line, isn't built"
expect 0 main pin-alone "a second time. Named by the plain reading alone: 0." \
  "and what the plain reading alone names is counted there too"

git checkout -q -b pin-barred main
relaid src/tests.rs 'fn still() {' 'fn spare() {'
commit 'test(src): pin that it is spare'
laid_under pin-barred ' #[cfg(unix)]' '-fn still() {'
laid_under pin-barred '-fn still() {' '+fn spare() {'
expect 0 main pin-barred \
  "built here all the same, since spare is laid under an \`#[ignore\` or a \`#[cfg\` that stood" \
  "a pin alone, laid over a cut test's line under a cfg that stood, is built"
expect 0 main pin-barred "0 red first, 1 pin that passed before." "and run as a pin"

# The `#[cfg` is that test's own and bars no test further down the
# file, which stands under attributes of its own.
git checkout -q -b pin-below main
relaid src/tests.rs 'fn weak() {}' 'fn spare() {}'
commit 'test(src): pin that it is spare'
expect 0 main pin-below "Nothing judged" \
  "a pin alone, laid over a cut test's line below one under a cfg, isn't built"

# And `#[cfg(test)]` bars nothing: a test under it runs wherever a
# test does.
git checkout -q -b tested main
printf '%s\n' '#[test]' '#[cfg(test)]' 'fn tried() {}' >> src/tests.rs
commit 'test(src): pin one more'
git checkout -q -b pin-tested tested
relaid src/tests.rs 'fn tried() {}' 'fn spare() {}'
commit 'test(src): pin that it is spare'
laid_under pin-tested ' #[cfg(test)]' '-fn tried() {}' tested
expect 0 tested pin-tested "Nothing judged" \
  "a pin alone, laid over a cut test's line under cfg(test), isn't built"

# A pin added whole is barred too, and by each shape an attribute
# that stood takes over a test: until the change after 10 December
# 2026's third a pin added whole under a `#[cfg` was passed unbuilt,
# and no case held an `#[ignore`, a `#[cfg` above the test attribute,
# one over many lines, or a `/* */` line under one, which let the
# bar fall. A line that opens as a comment and goes on as code is
# code, and the attribute above it is that code's.
git checkout -q -b guards main
printf '%s\n' '#[cfg(unix)]' 'fn only_here() {}' '// then' \
  '#[test]' '#[ignore]' 'fn slow() {}' '// then' \
  '#[cfg(unix)]' '#[test]' 'fn above() {}' '// then' \
  '#[test]' '#[cfg(any(' '    unix,' '    windows,' '))]' 'fn wide() {}' '// then' \
  '#[ignore]' '/* why */' '#[test]' 'fn noted() {}' '// then' \
  '#[cfg(unix)]' '/* why */ fn after() {}' '#[test]' 'fn free() {}' '// then' \
  '#[test]' '/* said' ' * of it' ' */' 'fn told() {}' '// last' >> src/tests.rs
commit 'test(src): more that stand'
barred="built here all the same, since spare is laid under an \`#[ignore\` or a \`#[cfg\` that stood"

git checkout -q -b pin-whole guards
relaid src/tests.rs 'fn only_here() {}' $'#[test]\nfn spare() {}\nfn only_here() {}'
commit 'test(src): pin that it is spare'
laid_under pin-whole ' #[cfg(unix)]' '+#[test]' guards
expect 0 guards pin-whole "${barred}" \
  "a pin alone, added whole straight under a cfg that stood, is built"
expect 0 guards pin-whole "0 red first, 1 pin that passed before." "and run as a pin"

git checkout -q -b pin-ignored guards
relaid src/tests.rs 'fn slow() {}' 'fn spare() {}'
commit 'test(src): pin that it is spare'
laid_under pin-ignored ' #[ignore]' '-fn slow() {}' guards
expect 0 guards pin-ignored "${barred}" \
  "a pin alone, laid over a cut test's line under an ignore that stood, is built"

git checkout -q -b pin-above guards
relaid src/tests.rs 'fn above() {}' 'fn spare() {}'
commit 'test(src): pin that it is spare'
expect 0 guards pin-above "${barred}" \
  "a pin alone, laid under a test attribute that a cfg stands over, is built"

git checkout -q -b pin-wide guards
relaid src/tests.rs 'fn wide() {}' 'fn spare() {}'
commit 'test(src): pin that it is spare'
laid_under pin-wide ' ))]' '-fn wide() {}' guards
expect 0 guards pin-wide "${barred}" \
  "a pin alone, laid under a cfg that stood over many lines, is built"

git checkout -q -b pin-noted guards
relaid src/tests.rs 'fn noted() {}' 'fn spare() {}'
commit 'test(src): pin that it is spare'
expect 0 guards pin-noted "${barred}" \
  "a pin alone, under an ignore that stood with a comment of the other kind below it, is built"

git checkout -q -b pin-free guards
relaid src/tests.rs 'fn free() {}' 'fn spare() {}'
commit 'test(src): pin that it is spare'
expect 0 guards pin-free "Nothing judged" \
  "a pin alone, below a cfg that stands over code a comment opens, isn't built"

git checkout -q -b pin-whole-free guards
relaid src/tests.rs '// last' $'// last\n#[test]\nfn spare() {}'
commit 'test(src): pin that it is spare'
expect 0 guards pin-whole-free "Nothing judged" \
  "a pin alone, added whole under no attribute that stood, isn't built"

# A pin either reading says is barred is built: one under an
# `#[ignore` written inside a comment is barred by the plain reading
# alone, and so is one under a real `#[ignore` below a line the
# reader of comments misread.
git checkout -q -b written-out guards
printf '%s\n' '/*' '#[ignore]' '*/' '// tail' >> src/tests.rs
commit 'test(src): an attribute written out'
git checkout -q -b pin-written-out written-out
relaid src/tests.rs '// tail' $'#[test]\nfn spare() {}\n// tail'
commit 'test(src): pin that it is spare'
laid_under pin-written-out ' */' '+#[test]' written-out
expect 0 written-out pin-written-out "${barred}" \
  "a pin alone, added whole under an ignore the plain reading alone sees, is built"
expect 0 written-out pin-written-out "0 red first, 1 pin that passed before." "and run as a pin"

# A comment of many lines is one whatever its lines open with, and
# what is written inside it is no code: until the change after 10
# December 2026's fourth a line inside one that opened no `*` let
# the bar fall and ended the wait for a test's function, a function
# whose line changed inside one read as a test cut and a test laid,
# and a test attribute written inside one stood over what came
# below, so a new test taking the name of a function cut there was
# named by nothing.
git checkout -q -b worded guards
printf '%s\n' '#[cfg(unix)]' '/* why' '   it is so' '*/' '#[test]' 'fn kept() {}' '// then' \
  '#[test]' '/* said' '   of it' '*/' 'fn spoken() {}' '// then' \
  '#[test]' '/*' 'fn inside() {}' '*/' 'fn outside() {}' '// then' \
  '/*' '#[test]' '*/' 'fn helper() {}' '// end' >> src/tests.rs
commit 'test(src): comments of many lines'

git checkout -q -b pin-worded worded
relaid src/tests.rs 'fn kept() {}' 'fn spare() {}'
commit 'test(src): pin that it is spare'
expect 0 worded pin-worded "${barred}" \
  "a pin alone, under a cfg that stood with a comment of plain lines below it, is built"

git checkout -q -b spoken-over worded
relaid src/tests.rs 'fn spoken() {}' 'fn holds() {}'
commit 'test(src): hold it'
echo 'plain weak calm still spare holds' > src/lib.rs
commit 'fix(src): make it hold'
expect 0 worded spoken-over "red: holds" \
  "a test laid over a cut one's line under a comment of plain lines is named and judged"

git checkout -q -b inside-out worded
relaid src/tests.rs 'fn inside() {}' 'fn within() {}'
relaid src/tests.rs 'fn calm() {}' 'fn inside() {}'
commit 'test(src): hold it'
echo 'plain weak calm still spare inside' > src/lib.rs
commit 'fix(src): make it hold'
expect 0 worded inside-out "red: inside" \
  "a new test of the name of a function cut inside a comment under a test attribute is named"
expect 0 worded inside-out "1 red first, 0 pins that passed before." \
  "and the function laid inside the comment is no test added"

# Nor does a comment one file leaves open reach into the next.
git checkout -q -b left-open worded
echo '/* never closed' > src/ahead.rs
relaid src/tests.rs 'fn spoken() {}' 'fn holds() {}'
commit 'test(src): hold it'
echo 'plain weak calm still spare holds' > src/lib.rs
commit 'fix(src): make it hold'
expect 0 worded left-open "red: holds" \
  "a test laid in a file after one that ends inside a comment is named"

git checkout -q -b helper-cut worded
relaid src/tests.rs 'fn helper() {}' 'fn helped() {}'
relaid src/tests.rs 'fn calm() {}' 'fn helper() {}'
commit 'test(src): hold it'
echo 'plain weak calm still spare helper' > src/lib.rs
commit 'fix(src): make it hold'
expect 0 worded helper-cut "red: helper" \
  "a new test of the name of a function cut under a test attribute a comment holds is named"
expect 0 worded helper-cut "1 red first, 0 pins that passed before." "and no other is"

# A test added whole is read the same way, by the comments its own
# lines open and close: the function a comment holds between the
# attribute and the test's own is no test, and an attribute and a
# function a comment holds whole are none.
git checkout -q -b whole-over worded
printf '%s\n' '#[test]' '/*' 'fn draft() {}' '*/' 'fn holds() {}' >> src/tests.rs
commit 'test(src): hold it'
echo 'plain weak calm still spare holds' > src/lib.rs
commit 'fix(src): make it hold'
expect 0 worded whole-over "red: holds" \
  "a test added whole, a comment between its attribute and its function, is named by its own"
expect 0 worded whole-over "1 red first, 0 pins that passed before." \
  "and the function the comment holds is no test added"

git checkout -q -b whole-held worded
printf '%s\n' '/*' '#[test]' 'fn draft() {}' '*/' >> src/tests.rs
commit 'test(src): draft it'
echo 'plain weak calm still spare more' > src/lib.rs
commit 'fix(src): more'
expect 0 worded whole-held "adds no test" "a test added whole inside a comment is no test added"
expect 0 worded whole-held "src/tests.rs: draft is named by the plain reading alone" \
  "and is said, as the plain reading alone names it"
expect 0 worded whole-held "nothing to judge. Named by the plain reading alone: 1." \
  "and counted in the line the run ends on"

# A name is weighed in its own file, and as often as each reading
# has it there: one the reader has in another file, or once where
# the plain reading has it twice, stands for none it lacks.
git checkout -q -b twice worded
printf '%s\n' '/*' '#[test]' 'fn holds() {}' '*/' > src/early.rs
printf '%s\n' '#[test]' 'fn holds() {}' '/*' '#[test]' 'fn holds() {}' '*/' > src/late.rs
commit 'test(src): hold it'
echo 'plain weak calm still spare holds' > src/lib.rs
commit 'fix(src): make it hold'
expect 0 worded twice "src/early.rs: holds is named by the plain reading alone" \
  "a name the reader has in another file alone is said for the file that lacks it"
expect 0 worded twice "1 red first, 0 pins that passed before. Named by the plain reading alone: 2." \
  "and one it has once where the plain reading has it twice is counted beside"

# A comment whose lines changed is read on each side by that side's
# own lines: the test under it, its line changed and its name kept,
# is the one cut and no test added. The comment's opening line is
# the second the file holds of those words, so both are laid over.
git checkout -q -b said-anew worded
relaid src/tests.rs '/* said' '/* told'
relaid src/tests.rs '/* said' '/* told'
relaid src/tests.rs '   of it' '   of that'
relaid src/tests.rs 'fn spoken() {}' 'async fn spoken() {}'
commit 'test(src): await in it'
echo 'plain weak calm still spare more' > src/lib.rs
commit 'fix(src): more'
laid_under said-anew '-/* said' '-   of it' worded
expect 0 worded said-anew "adds no test" \
  "a test whose line changed under a comment whose lines changed too is no test added"

# Nor does a comment BASE left open in one file reach into the next
# on its side.
git checkout -q -b opened worded
echo '/* never closed' > src/ahead.rs
commit 'test(src): leave one open'
git checkout -q -b shut-signed opened
echo '// closed' > src/ahead.rs
relaid src/tests.rs 'fn spoken() {}' 'async fn spoken() {}'
commit 'test(src): await in it'
echo 'plain weak calm still spare more' > src/lib.rs
commit 'fix(src): more'
expect 0 opened shut-signed "adds no test" \
  "a test whose line changed, in a file after one BASE ended inside a comment, is no test added"
expect 0 opened shut-signed "src/ahead.rs is read here with no place kept in it" \
  "and the file BASE ended inside a comment is said as one the reader lost its place in"

# A letter straight after a string's close is that string's suffix,
# as a macro may be handed one, and opens no raw string: the plain
# string after it ends where Rust ends it, and a test below is named.
# So is a string plain with no `r` before its quote or with one a
# number ends in, and raw where an `r` opens its line.
git checkout -q -b suffixed worded
printf '%s\n' 'const A: &str = stringify!("a"r"\"/*");' \
  'const B: &str = stringify!(r#"a"#br"\"/*");' 'const P: &str = "\"/*";' \
  'const Q: &str = stringify!(' 'r"\", "/*"' ');' 'const R: &str = stringify!(1r"\"/*");' \
  '#[test]' 'fn holds() {}' >> src/tests.rs
commit 'test(src): hold it'
echo 'plain weak calm still spare holds' > src/lib.rs
commit 'fix(src): make it hold'
expect 0 worded suffixed "red: holds" \
  "a test added below a string that follows another's suffix of r is named"
unsaid worded suffixed "no place kept" "and by the reader, which kept its place"

# Each line below is Rust that rustc 1.99.1 builds, and the test under
# it runs; each was read, the day the reader of comments landed, as
# leaving a comment open, and hid that test with nothing said. The
# file's end would catch each, so each case asks that the reader kept
# its place too. Those that turn on a character outside ASCII are asked
# a second time where this awk counts characters in a locale of UTF-8,
# as `wide` names one; where it counts bytes in every locale there is no
# second way to ask. A letter outside ASCII before the `r` is a suffix's
# or a name's: the string after is plain.
wide=""
counted=$(LC_ALL=C.UTF-8 awk 'BEGIN { print length("\303\251") }' 2> /dev/null) || true
if [[ ${counted} == 1 ]]; then
  wide=C.UTF-8
fi
# Both asked of BASE..BRANCH: that `holds` is red first, and that
# the reader kept its place, where awk counts bytes whatever locale
# this shell was given; then both again as `wide` has it.
held_placed() {
  local base=$1 branch=$2 why=$3
  LC_ALL=C expect 0 "${base}" "${branch}" "red: holds" "${why}"
  LC_ALL=C unsaid "${base}" "${branch}" "no place kept" \
    "${why}, by the reader, which kept its place"
  if [[ -n ${wide} ]]; then
    LC_ALL=${wide} expect 0 "${base}" "${branch}" "red: holds" "${why}, characters counted"
    LC_ALL=${wide} unsaid "${base}" "${branch}" "no place kept" \
      "${why}, characters counted, by the reader, which kept its place"
  fi
}
git checkout -q -b outside-suffixed worded
printf '%s\n' $'const C: &str = stringify!("a"\303\251r"\\"/*");' '#[test]' 'fn holds() {}' \
  >> src/tests.rs
commit 'test(src): hold it'
echo 'plain weak calm still spare holds' > src/lib.rs
commit 'fix(src): make it hold'
held_placed worded outside-suffixed \
  "a test below a string whose suffix ends a letter outside ASCII and r is named"

# A raw name, `r#r` or `r#br`, is a name, and the string after it plain;
# an `r` straight after a string's close, or a character's, is its
# suffix, and the `#r` after that opens a raw string all the same.
git checkout -q -b raw-named worded
printf '%s\n' 'const D: &str = stringify!(r#r"\"/*");' 'const E: &str = stringify!(r#br"\"/*");' \
  'const H: &str = stringify!("a"r#r"\", "/*");' \
  "const I: &str = stringify!('a'r#r\"\\\", \"/*\");" \
  "const J: &str = stringify!('\\n'r#r\"\\\", \"/*\");" \
  "const K: &str = stringify!(b'a'r#br\"\\\", \"/*\");" \
  '#[test]' 'fn holds() {}' >> src/tests.rs
commit 'test(src): hold it'
echo 'plain weak calm still spare holds' > src/lib.rs
commit 'fix(src): make it hold'
expect 0 worded raw-named "red: holds" "a test below a raw name of r before a string is named"
unsaid worded raw-named "no place kept" "and by the reader, which kept its place"

# An `r#` straight after a letter outside ASCII opens no raw name:
# its `r` ends the suffix of the string, the number or the character
# before it, and the `#r` after that opens a raw string. An `r#r`
# that opens its line is a raw name all the same.
git checkout -q -b suffix-hashed worded
printf '%s\n' 'const P: &str = stringify!(' 'r#r"\"/*"' ');' $'const L: &str = stringify!("a"\303\251r#r"\\", "/*");' \
  $'const M: &str = stringify!(1\303\251r#r"\\", "/*");' \
  $'const N: &str = stringify!(\'a\'\303\251r#r"\\", "/*");' \
  '#[test]' 'fn holds() {}' '// */' '// */' '// */' >> src/tests.rs
commit 'test(src): hold it'
echo 'plain weak calm still spare holds' > src/lib.rs
commit 'fix(src): make it hold'
held_placed worded suffix-hashed \
  "a test below a raw string whose r# follows a suffix ending outside ASCII is named"

# The `r` a raw name is named by opens no raw name of its own: in
# `r#r#r"` the second `r` is the name the first `r#` opens, the `#`
# after it stands alone and the `r"` after that opens a raw string, as a
# `br"` there does. A third `r#` opens a raw name again, and so does one
# after a suffix of `r` and its `#`: the string after each is plain.
git checkout -q -b raw-named-twice worded
printf '%s\n' 'const Q: &str = stringify!(r#r#r"\", "/*");' \
  'const R: &str = stringify!(r#r#br"\", "/*");' \
  'const S: &str = stringify!(r#r#r#r"\"/*");' \
  'const T: &str = stringify!("a"r#r#r"\"/*");' \
  '#[test]' 'fn holds() {}' '// */' '// */' >> src/tests.rs
commit 'test(src): hold it'
echo 'plain weak calm still spare holds' > src/lib.rs
commit 'fix(src): make it hold'
held_placed worded raw-named-twice \
  "a test below a raw string that follows a raw name of r and a # is named"

# A `'`, a letter outside ASCII, a space outside ASCII and a `'` are
# a lifetime and the opening of a character, not one character; a
# `'`, a letter outside ASCII and a `'` are one, and the `'` that
# closes it opens none.
git checkout -q -b lifetimed worded
printf '%s\n' $'const F: &str = stringify!(\'\303\251\302\205\'"\', "/*");' \
  $'const U: &str = stringify!(\'\303\251\'"\'", "/*");' '#[test]' 'fn holds() {}' >> src/tests.rs
commit 'test(src): hold it'
echo 'plain weak calm still spare holds' > src/lib.rs
commit 'fix(src): make it hold'
held_placed worded lifetimed \
  "a test below a lifetime outside ASCII, a space outside ASCII and a character is named"

# Each of Rust's spaces parts an `r` from what came before, the five
# outside ASCII and the form feed, the vertical tab and a carriage
# return inside a line as any other: the string after it is raw, and an
# `r#r` after it is a raw name, the string after that plain.
git checkout -q -b wide-spaced worded
for space in $'\302\205' $'\342\200\216' $'\342\200\217' $'\342\200\250' $'\342\200\251' \
  $'\f' $'\v' $'\r'; do
  printf '%s\n' "const G: &str = stringify!(${space}r\"\\\", \"/*\");" \
    "const G: &str = stringify!(${space}r#r\"\\\"/*\");" >> src/tests.rs
done
printf '%s\n' '#[test]' 'fn holds() {}' >> src/tests.rs
commit 'test(src): hold it'
echo 'plain weak calm still spare holds' > src/lib.rs
commit 'fix(src): make it hold'
held_placed worded wide-spaced "a test below raw strings that each follow one of Rust's spaces is named"

# A file's first line that opens `#!` is none of Rust's unless an
# attribute's `[` is what comes first after it: Rust drops it, so a
# comment it seems to open is none, with the mark of bytes' order
# before it or without. One that is an attribute is read as code,
# and the comment it opens holds what stands inside.
git checkout -q -b banged worded
printf '%s\n' '#!/bin/true /*' '#[test]' 'fn holds() {}' > src/banged.rs
commit 'test(src): hold it'
echo 'plain weak calm still spare holds' > src/lib.rs
commit 'fix(src): make it hold'
expect 0 worded banged "red: holds" \
  "a test below a first line Rust drops, a comment's opening in it, is named"
unsaid worded banged "no place kept" "and by the reader, which kept its place"

# BASE's first line is read so too: a test whose line changed below
# one, its name kept, is the one cut and no test added.
git checkout -q -b banged-signed banged
relaid src/banged.rs 'fn holds() {}' 'async fn holds() {}'
commit 'test(src): await in it'
echo 'plain weak calm still spare holds more' > src/lib.rs
commit 'fix(src): more'
expect 0 banged banged-signed "adds no test" \
  "a test whose line changed below a first line Rust drops is no test added"
unsaid banged banged-signed "no place kept" "and the reader kept its place on each side"

git checkout -q -b marked worded
printf '\357\273\277' > src/marked.rs
printf '%s\n' '#!/bin/true /*' '#[test]' 'fn holds() {}' >> src/marked.rs
commit 'test(src): hold it'
echo 'plain weak calm still spare holds' > src/lib.rs
commit 'fix(src): make it hold'
held_placed worded marked \
  "a test below such a first line that the mark of bytes' order stands before is named"

# Each of Rust's spaces is a space after the `#!` too, and after a
# comment there: the `[` behind them makes the line an attribute's, read
# as code, and the comment it opens ends where the next line closes it.
git checkout -q -b bang-spaced worded
printf '%s\n' \
  $'#! \t\f\v\r\302\205\342\200\216\342\200\217\342\200\250\342\200\251[allow(unused)] /*' \
  '" */ // "; /*' '#[test]' 'fn holds() {}' '// */' > src/spaced.rs
commit 'test(src): hold it'
echo 'plain weak calm still spare holds' > src/lib.rs
commit 'fix(src): make it hold'
held_placed worded bang-spaced \
  "a test below a first line whose attribute follows each of Rust's spaces is named"

git checkout -q -b bang-noted worded
printf '%s\n' $'#!/* */\302\205/* */\342\200\251[allow(unused)] /*' \
  '" */ // "; /*' '#[test]' 'fn holds() {}' '// */' > src/noted.rs
commit 'test(src): hold it'
echo 'plain weak calm still spare holds' > src/lib.rs
commit 'fix(src): make it hold'
held_placed worded bang-noted \
  "a test below a first line whose attribute follows comments and Rust's spaces is named"

# A space that is none of Rust's is no space there, whatever the
# locale calls it: Rust drops the line, and the comment it seems to
# open is none.
git checkout -q -b bang-wide worded
printf '%s\n' $'#!\343\200\200[allow(unused)] /*' '#[test]' 'fn holds() {}' '// */' > src/wide.rs
commit 'test(src): hold it'
echo 'plain weak calm still spare holds' > src/lib.rs
commit 'fix(src): make it hold'
held_placed worded bang-wide \
  "a test below a first line Rust drops, a space of no kind of Rust's after its #!, is named"

git checkout -q -b attributed worded
printf '%s\n' '#![allow(unused)] /*' '#[test]' 'fn draft() {}' '*/' '#[test]' 'fn holds() {}' \
  > src/attributed.rs
commit 'test(src): hold it'
echo 'plain weak calm still spare holds' > src/lib.rs
commit 'fix(src): make it hold'
expect 0 worded attributed "1 red first, 0 pins that passed before. Named by the plain reading alone: 1." \
  "a test inside the comment a first line's attribute opens is none, and is said"
unsaid worded attributed "no place kept" "and the reader kept its place"

# A block comment that documents is a thing to Rust and no comment
# there, so with one before the `[` the line is dropped: `/**` and
# `/*!`, the first of them at the line's end too. `/**/` and `/***`
# document nothing, and the `[` after one makes the line code, the
# comment it then opens holding what stands inside.
git checkout -q -b documented worded
printf '%s\n' '#!/** */ [ /*' '#[test]' 'fn holds() {}' > src/outer.rs
printf '%s\n' '#!/*! */ [ /*' '#[test]' 'fn holds() {}' > src/inner.rs
printf '%s\n' '#! /* */ /**' '#[test]' 'fn holds() {}' > src/ending.rs
printf '%s\n' '#!/**/ [allow(unused)] /*' '#[test]' 'fn draft() {}' '*/' > src/empty.rs
printf '%s\n' '#!/*** */ [allow(unused)] /*' '#[test]' 'fn draft() {}' '*/' > src/starry.rs
commit 'test(src): hold it'
echo 'plain weak calm still spare holds' > src/lib.rs
commit 'fix(src): make it hold'
expect 0 worded documented \
  "1 red first, 0 pins that passed before. Named by the plain reading alone: 2." \
  "a test below a first line dropped for the comment that documents in it is named"
unsaid worded documented "no place kept" "and by the reader, which kept its place"

# Only a file's first line is read so: a line that opens `#!`
# further down, as a string of many lines may hold one, is read as
# any line, and the string it closes is closed.
git checkout -q -b banged-below worded
printf '%s\n' 'const S: &str = r#"' '#!/bin/sh "#;' '#[test]' 'fn holds() {}' > src/below.rs
commit 'test(src): hold it'
echo 'plain weak calm still spare holds' > src/lib.rs
commit 'fix(src): make it hold'
expect 0 worded banged-below "red: holds" \
  "a test below a string that a line opening #! closes, further down a file, is named"
unsaid worded banged-below "no place kept" "and by the reader, which kept its place"

# A path may hold what opens a comment, as a folder named `*`
# does: the lines that name a file open nothing for its own.
git checkout -q -b starred worded
mkdir 'src/*'
printf '%s\n' '#[test]' 'fn holds() {}' > 'src/*/starred.rs'
commit 'test(src): hold it'
echo 'plain weak calm still spare holds' > src/lib.rs
commit 'fix(src): make it hold'
expect 0 worded starred "red: holds" "a test in a file under a folder named * is named"
unsaid worded starred "no place kept" "and by the reader, which kept its place"

git checkout -q -b starred-signed starred
relaid 'src/*/starred.rs' 'fn holds() {}' 'async fn holds() {}'
commit 'test(src): await in it'
echo 'plain weak calm still spare holds more' > src/lib.rs
commit 'fix(src): more'
expect 0 starred starred-signed "adds no test" \
  "a test whose line changed in such a file is the one cut and no test added"
unsaid starred starred-signed "no place kept" "and the reader kept its place on each side"

# Where the reader can't have kept its place in a file, the tests
# the plain reading names there are named as well, and the file is
# said: one that ends inside a comment, or inside a string, and one
# whose first line opens `#!` into a comment with nothing outside
# it, which Rust reads by what lies below. None of them counts as
# named by the plain reading alone, being judged.
git checkout -q -b trailing worded
printf '%s\n' '/* never closed' '#[test]' 'fn holds() {}' > src/trailing.rs
commit 'test(src): hold it'
echo 'plain weak calm still spare holds' > src/lib.rs
commit 'fix(src): make it hold'
expect 0 worded trailing "red: holds" \
  "a test in a file that ends inside a comment is named, as the plain reading names it"
expect 0 worded trailing "src/trailing.rs is read here with no place kept in it" \
  "and the file is said"
expect 0 worded trailing "1 red first, 0 pins that passed before. Named by the plain reading alone: 0." \
  "and it is judged, so not counted as named by the plain reading alone"

git checkout -q -b string-ended worded
printf '%s\n' '#[test]' 'fn holds() {}' 'const S: &str = "never closed' > src/stringed.rs
commit 'test(src): hold it'
echo 'plain weak calm still spare holds' > src/lib.rs
commit 'fix(src): make it hold'
expect 0 worded string-ended "src/stringed.rs is read here with no place kept in it" \
  "a file that ends inside a string is said as one the reader lost its place in"

git checkout -q -b open-banged worded
printf '%s\n' '#!/*' '#[test]' 'fn holds() {}' '// */' > src/opened.rs
commit 'test(src): hold it'
echo 'plain weak calm still spare holds' > src/lib.rs
commit 'fix(src): make it hold'
expect 0 worded open-banged "red: holds" \
  "a test below a first line that opens #! into a comment and no more is named"
expect 0 worded open-banged "src/opened.rs is read here with no place kept in it" \
  "and the file is said"

# Each file is said for itself: one the patch holds no line of, its
# mode alone changed, and one read whole after a file the reader
# lost its place in, are not said to have ended as that one did,
# and a test inside a comment there is still the plain reading's
# alone, judged no more than in any file read whole.
git checkout -q -b after-lost worded
printf '%s\n' '#!/*' '// */' > src/yonder.rs
printf '%s\n' '/* never closed' > src/yonder_too.rs
chmod +x src/zed.rs
printf '%s\n' '#[test]' 'fn holds() {}' '/*' '#[test]' 'fn draft() {}' '*/' > src/zee.rs
commit 'test(src): hold it'
echo 'plain weak calm still spare holds' > src/lib.rs
commit 'fix(src): make it hold'
expect 0 worded after-lost "src/yonder.rs is read here with no place kept in it" \
  "a file whose first line left the reader no place is said"
expect 0 worded after-lost "src/yonder_too.rs is read here with no place kept in it" \
  "and one that ends inside a comment"
unsaid worded after-lost "src/zed.rs is read here" "and not a file after them that holds no line"
unsaid worded after-lost "src/zee.rs is read here" "nor one after them read whole"
expect 0 worded after-lost \
  "1 red first, 0 pins that passed before. Named by the plain reading alone: 1." \
  "and the test inside a comment in that one is counted, not judged"
lost_said=$(bash "${check}" worded after-lost 2>&1 | grep -c 'src/yonder.rs is read here') || true
if [[ ${lost_said} != 1 ]]; then
  echo "FAIL a file the reader lost its place in is said once a run: said ${lost_said} times" >&2
  failed=1
fi

# A test the reader alone names, its attribute standing after a
# comment on its line, leaves the plain reading with none, which is
# no name of its own.
git checkout -q -b noted worded
printf '%s\n' '/* said */ #[test]' 'fn holds() {}' > src/noted.rs
commit 'test(src): hold it'
echo 'plain weak calm still spare holds' > src/lib.rs
commit 'fix(src): make it hold'
expect 0 worded noted \
  "1 red first, 0 pins that passed before. Named by the plain reading alone: 0." \
  "a test the reader alone names is judged, and the plain reading alone names none"

# The plain reading takes a comment's line between a test's attribute
# and its function as no line at all, as the reading before comments
# were read did: a test given a new name below one, in a file the reader
# lost its place in, is named by the plain reading and judged.
git checkout -q -b parted worded
printf '%s\n' '#!/*' '#[test]' '// said' 'fn stood() {}' '// */' > src/parted.rs
commit 'test(src): stand'
git checkout -q -b parted-held parted
relaid src/parted.rs 'fn stood() {}' 'fn holds() {}'
commit 'test(src): hold it'
echo 'plain weak calm still spare holds' > src/lib.rs
commit 'fix(src): make it hold'
expect 0 parted parted-held "red: holds" \
  "a test named anew below a comment's line, in a file the reader lost, is judged"

# A reading that dies has named nothing: the run ends other than 0,
# and no name of the other reading is said as the plain reading's
# alone or judged as all there is. The awk here dies where it is
# asked for the one reading and is the shell's own for the rest.
mkdir "${work}/dying"
awk_own=$(command -v awk)
cat > "${work}/dying/awk" << DYING
#!/bin/sh
for said in "\$@"; do
  [ "\${said}" = "plain=\${DIES}" ] && exit 1
done
exec ${awk_own} "\$@"
DYING
chmod +x "${work}/dying/awk"
for reading in "" plain; do
  got=0
  said=$(DIES=${reading} PATH="${work}/dying:${PATH}" bash "${check}" worded whole-held 2>&1) ||
    got=$?
  if ((got == 0)) || [[ ${said} == *"plain reading alone"* ]]; then
    echo "FAIL a reading that dies, asked as '${reading}', stops the run:" \
      "it exited ${got}, saying: ${said}" >&2
    failed=1
  fi
done

# A comment of either kind may stand between a test attribute and
# its function: a test laid over a cut one's line there is named,
# and one whose line changed there and kept its name is none added.
git checkout -q -b told-over guards
relaid src/tests.rs 'fn told() {}' 'fn holds() {}'
commit 'test(src): hold it'
echo 'plain weak calm still spare holds' > src/lib.rs
commit 'fix(src): make it hold'
laid_under told-over '  */' '-fn told() {}' guards
expect 0 guards told-over "red: holds" \
  "a test laid over a cut one's line under a comment of the other kind is named"
git checkout -q -b told-signed guards
relaid src/tests.rs 'fn told() {}' 'async fn told() {}'
commit 'test(src): await in it'
echo 'plain weak calm still spare more' > src/lib.rs
commit 'fix(src): more'
expect 0 guards told-signed "adds no test" \
  "a test whose line changed under a comment of the other kind and kept its name is no test added"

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

# The way back from a break owes this nothing. A line of main's own
# holds the change above as a merge, and a head that is git's taking
# back of that merge lays the cut test's line over the new one's,
# under the attribute that stands: from 10 December 2026 until the
# change after, that named the test laid down again, which the code
# taken back no longer held, and the way back ended 2. Main is named
# to the check, as the line each case below is cut on.
git checkout -q -b lined main
export RED_FIRST_MAIN=lined
git merge -q --no-ff -m 'Merge over on the merge train' over
taken=$(git rev-parse HEAD)
before=$(git rev-parse main)
says="This reverts commit ${taken}, reversing changes made to ${before}."
git checkout -q -b back lined
git revert -m 1 --no-edit "${taken}" > /dev/null
laid_over back 'fn holds() {}' 'fn calm() {}' lined
expect 0 "${taken}" back "HEAD only takes back what main held" \
  "a head that only takes back a merge that laid a test over a cut one owes nothing"
unsaid "${taken}" back "isn't read as one" "and is told of nothing it fell short by"
unsaid main over "isn't read as one" "nor is a change that says nothing of taking back"
# The line that passes it names the main it read, the name asked and
# the commit it gave, since whoever runs the check names main.
expect 0 "${taken}" back "what main held, main read as lined at ${taken:0:12}:" \
  "and the line that passes it names the main it read"

# So with a merge that cut a test whole, whose taking back adds the
# test under an added attribute, and with two merges taken back, one
# in each commit.
git checkout -q -b cut lined
printf '%s\n' '// outside' '// end' > tests/outside.rs
commit 'refactor(src): cut a test'
git checkout -q lined
git merge -q --no-ff -m 'Merge cut on the merge train' cut
whole=$(git rev-parse HEAD)
git checkout -q -b back-whole lined
git revert -m 1 --no-edit "${whole}" > /dev/null
expect 0 "${whole}" back-whole "HEAD only takes back what main held" \
  "a head that only takes back a merge that cut a test whole owes nothing"
git revert -m 1 --no-edit "${taken}" > /dev/null
expect 0 "${whole}" back-whole "HEAD only takes back what main held" \
  "a head that takes back two merges, one in each commit, owes nothing"

# Anything more in the head, after the taking back or before it, is
# judged with it.
git checkout -q -b back-then back
echo 'other' > src/other.rs
commit 'fix(src): change something else'
judged "${taken}" back-then "doesn't say \`This reverts commit\` and a whole sha; it is judged" \
  "a taking back with a commit after it is judged"
judged "${taken}" back-then "as any change is. Main was read as lined at ${whole:0:12}." \
  "and is told which main it was read against"
git checkout -q -b then-back "${taken}"
echo 'other' > src/other.rs
commit 'fix(src): change something else'
git revert -m 1 --no-edit "${taken}" > /dev/null
judged "${taken}" then-back "doesn't say \`This reverts commit\` and a whole sha; it is judged" \
  "a taking back with a commit before it is judged"

# So is a taking back worded by hand, one that names its merge by a
# sha cut short, and one that holds more than git made of it.
git checkout -q -b back-hand "${taken}"
git revert -m 1 --no-commit "${taken}" > /dev/null
git commit -q -m 'fix(src): take it back'
judged "${taken}" back-hand "prove nothing of HEAD's change: calm" \
  "a taking back that doesn't say what it reverts is judged"
# Nor are words a signature's check shows the commit's own: the same
# taking back, signed, where git shows signatures with each commit.
# The signer stands in for gpg: it signs anything, and calls any
# signature good, showing the words in `shown`.
printf '#!%s\n' "${BASH}" > "${work}/signer"
cat >> "${work}/signer" << 'EOF'
case " $* " in
  *" --verify "*)
    cat > /dev/null
    echo "[GNUPG:] GOODSIG 0000000000000000 a signer"
    cat "${0%/*}/shown" >&2
    ;;
  *)
    cat > /dev/null
    printf '%s\n' '-----BEGIN PGP SIGNATURE-----' '' 'c2lnbmVk' '-----END PGP SIGNATURE-----'
    echo "[GNUPG:] SIG_CREATED D 1 8 00 0 0000000000000000" >&2
    ;;
esac
EOF
chmod +x "${work}/signer"
echo "${says}" > "${work}/shown"
git config gpg.program "${work}/signer"
git checkout -q -b back-signed "${taken}"
git revert -m 1 --no-commit "${taken}" > /dev/null
git commit -q -S -m 'fix(src): take it back'
git config log.showSignature true
shown=$(git log -1 --format=%B back-signed)
if [[ ${shown} != *"${says}"* ]]; then
  echo "FAIL git shows a signer's words with a signed commit's own: ${shown}" >&2
  failed=1
fi
judged "${taken}" back-signed "prove nothing of HEAD's change: calm" \
  "a taking back worded by hand is judged though its signature's check shows the words"
git config --unset log.showSignature
git config --unset gpg.program
git checkout -q -b back-short "${taken}"
git revert -m 1 --no-commit "${taken}" > /dev/null
git commit -q -m 'Revert "Merge over on the merge train"' \
  -m "This reverts commit ${taken:0:12}, reversing changes made to ${before:0:12}."
judged "${taken}" back-short "doesn't say \`This reverts commit\` and a whole sha; it is judged" \
  "a taking back that names its merge by a sha cut short is judged"
git checkout -q -b back-more "${taken}"
git revert -m 1 --no-commit "${taken}" > /dev/null
echo 'other' > src/other.rs
git add src/other.rs
git commit -q -m 'Revert "Merge over on the merge train"' -m "${says}"
judged "${taken}" back-more "doesn't hold the tree git makes taking ${taken:0:12} back" \
  "a taking back that holds more than git made of it is judged"

# And one of a commit that is no merge on the line asked of: a commit
# of one parent, where the line holds the change with no merge, and a
# merge that came in under another.
git checkout -q -b back-flat over
git revert --no-edit HEAD > /dev/null
git revert --no-edit over~1 > /dev/null
laid_over back-flat 'fn holds() {}' 'fn calm() {}' over
RED_FIRST_MAIN=over judged over back-flat "says it reverts, is no merge on main's own line" \
  "a taking back of commits that are no merges is judged"
git checkout -q -b side main
git merge -q --no-ff -m 'Merge over beside the line' over
under=$(git rev-parse HEAD)
git checkout -q -b lined-over main
git merge -q --no-ff -m 'Merge side on the merge train' side
git checkout -q -b back-under lined-over
git revert -m 1 --no-edit "${under}" > /dev/null
RED_FIRST_MAIN=lined-over judged lined-over back-under \
  "${under:0:12}, which" \
  "a taking back of a merge that isn't on the line's own first parents is judged"

# A head that takes back the merge of a taking back lays a change
# down again, and that is a change: its tests are judged as any are.
git checkout -q -b lined-back "${taken}"
git merge -q --no-ff -m 'Merge back on the merge train' back
gone=$(git rev-parse HEAD)
git checkout -q -b again lined-back
git revert -m 1 --no-edit "${gone}" > /dev/null
laid_over again 'fn calm() {}' 'fn holds() {}' lined-back
RED_FIRST_MAIN=lined-back judged lined-back again \
  "the merge ${gone:0:12} brought a commit that says it reverts" \
  "a change laid down again by taking back its taking back is judged"

# A taking back that clashed and was mended by hand is no tree git
# made, and a merge in the head is judged as one always was, though
# it says what git says and holds what git made.
git checkout -q -b lined-on "${taken}"
relaid src/tests.rs 'fn holds() {}' 'fn holds() { let _ = 2; }'
commit 'refactor(src): say it otherwise'
git checkout -q -b back-mended lined-on
git revert -m 1 --no-commit "${taken}" > /dev/null 2>&1 || true
git checkout -q main -- src/tests.rs src/lib.rs
git commit -q -m 'Revert "Merge over on the merge train"' -m "${says}"
RED_FIRST_MAIN=lined-on judged lined-on back-mended \
  "doesn't hold the tree git makes taking ${taken:0:12} back" \
  "a taking back that clashed and was mended by hand is judged"
git checkout -q -b back-joined "${taken}"
git revert -m 1 --no-commit "${taken}" > /dev/null
made=$(git write-tree)
joined=$(git commit-tree -p "${taken}" -p back \
  -m 'Revert "Merge over on the merge train"' -m "${says}" "${made}")
git reset -q --hard "${joined}"
judged "${taken}" back-joined "${joined:0:12} has more than one parent; it is judged" \
  "a merge in the head is judged, whatever it says and holds"

# The line asked of is main's own and not BASE's. A branch of
# another's takes main in by a merge of its own and reaches main in
# a merge; a head cut on that branch has the branch's first parents
# for its own, and its taking back of the merge that took main in
# lays down again the test main cut, which is no taking back of
# main. A merge of main's own line under such a head is taken back
# as under any; one that isn't under the head at all is not, though
# the commit that says so holds what git would make of it, nothing.
git checkout -q -b theirs main
echo 'theirs' > src/theirs.rs
commit 'feat(src): something of their own'
git merge -q --no-ff -m 'Merge lined into theirs' lined
into=$(git rev-parse HEAD)
git checkout -q -b lined-theirs lined
git merge -q --no-ff -m 'Merge theirs on the merge train' theirs
git checkout -q -b back-inside theirs
git revert -m 1 --no-edit "${into}" > /dev/null
RED_FIRST_MAIN=lined-theirs judged theirs back-inside \
  "${into:0:12}, which" \
  "a taking back of a merge of main into another's branch is judged"
git checkout -q -b back-theirs theirs
git revert -m 1 --no-edit "${whole}" > /dev/null
RED_FIRST_MAIN=lined-theirs expect 0 theirs back-theirs "HEAD only takes back what main held" \
  "a head cut on another's branch that takes back a merge of main's own line owes nothing"
git checkout -q -b back-ahead "${taken}"
git commit -q --allow-empty -m 'Revert "Merge cut on the merge train"' \
  -m "This reverts commit ${whole}, reversing changes made to ${taken}."
expect 0 "${taken}" back-ahead "HEAD adds no test over BASE" \
  "a head that says it takes back a merge main made after its base takes nothing back"

# Main is the one the writers' gate fetches where nothing names
# another, and a head is judged where the one asked names no
# commit. Each is told the one name asked and no other.
# Where both name one, the one named to the check is read.
RED_FIRST_MAIN=nowhere judged "${taken}" back \
  "since nowhere names no commit to read as main; it is judged" \
  "a taking back is judged where main is named by no commit"
RED_FIRST_MAIN="" judged "${taken}" back \
  "since refs/remotes/origin/main names no commit to read as main; it is judged" \
  "and where nothing names main and none was fetched"
git update-ref refs/remotes/origin/main lined
RED_FIRST_MAIN="" expect 0 "${taken}" back \
  "what main held, main read as refs/remotes/origin/main at ${whole:0:12}:" \
  "a taking back is read against the main the gate fetched where nothing names another"
RED_FIRST_MAIN=nowhere judged "${taken}" back \
  "since nowhere names no commit to read as main; it is judged" \
  "and against no other where the name asked gives no commit, though the gate fetched one"
RED_FIRST_MAIN=nowhere unsaid "${taken}" back "refs/remotes/origin/main" \
  "and the one fetched, which wasn't asked, isn't said"
git update-ref refs/remotes/origin/main over
RED_FIRST_MAIN=lined expect 0 "${taken}" back "what main held, main read as lined at ${whole:0:12}:" \
  "a main named to the check is read before the one the gate fetched"
RED_FIRST_MAIN="" judged "${taken}" back "is no merge on main's own line; it is judged" \
  "which is read where none is named, and holds no such merge"
git update-ref -d refs/remotes/origin/main

# A repository cut short of its history can't say all a merge
# brought, so a taking back read there is judged: this one holds the
# taking back, its merge and that merge's two parents, and no more.
git clone -q --no-local --depth 3 --branch back "${work}/tree" "${work}/short"
into "${work}/short"
RED_FIRST_MAIN="${taken}" judged "${taken}" back \
  "the repository is cut short of its history" \
  "a taking back read in a repository cut short of its history is judged"
into "${work}/tree"

# A test that stood and a `test` commit changed is said by name and
# counted in the line the run ends on, with how it ended on main's
# code where the run builds it: here the stand-in cargo fails it
# where the `test` commit leaves src/lib.rs not naming it, as a test
# changed to ask what only the fix gives fails there. Nothing is
# refused by one: each run below ends as it did before any was said.
git checkout -q -b stood-red main
relaid src/tests.rs '    let _ = 1;' '    let _ = 2;'
printf '%s\n' '#[test]' 'fn holds() {}' >> src/tests.rs
echo 'plain weak calm spare' > src/lib.rs
commit 'test(src): hold it and ask more of one that stood'
echo 'plain weak calm still spare holds' > src/lib.rs
commit 'fix(src): make both hold'
expect 0 main stood-red "stood, changed, fails on main's code: still" \
  "a test that stood, changed by a test commit and red on main's code, is said so"
expect 0 main stood-red "red: holds" "beside the test added, judged as it was"
stood_end="1 red first, 0 pins that passed before. Named by the plain reading alone: 0."
stood_end+=" Tests that stood, changed: 1. On main's code 1 fail, 0 pass, 0 not run."
expect 0 main stood-red "${stood_end}" "and counted in the line the run ends on"

# One that passes there is said as passing: it may be one weakened,
# which its reader says, and the run ends as it would have.
git checkout -q -b stood-green main
relaid src/tests.rs '    let _ = 1;' '    let _ = 2;'
printf '%s\n' '#[test]' 'fn holds() {}' >> src/tests.rs
commit 'test(src): hold it and ask less of one that stood'
echo 'plain weak calm still spare holds' > src/lib.rs
commit 'fix(src): make it hold'
expect 0 main stood-green "stood, changed, passes on main's code: still" \
  "a test that stood, changed by a test commit and green on main's code, is said so"
expect 0 main stood-green "Tests that stood, changed: 1. On main's code 0 fail, 1 pass, 0 not run." \
  "and counted as one that passes"
unsaid main stood-green "main's code: holds" "a test added is no test that stood"
unsaid main stood-green "code: calm" "nor is one that stood and no commit changed"

# One only a commit of another kind changed is held by main's code
# as BASE held it, so no run says anything of its new words: it is
# said apart and counted as not run.
git checkout -q -b stood-loose main
printf '%s\n' '#[test]' 'fn holds() {}' >> src/tests.rs
commit 'test(src): hold it'
relaid src/tests.rs '    let _ = 1;' '    let _ = 2;'
echo 'plain weak calm still spare holds' > src/lib.rs
commit 'fix(src): make it hold and ask less of one that stood'
expect 0 main stood-loose \
  "stood, changed by no \`test\` commit, so not run in its new words: still" \
  "a test that stood and only a fix commit changed is said apart"
expect 0 main stood-loose "Tests that stood, changed: 1. On main's code 0 fail, 0 pass, 1 not run." \
  "and counted as not run"

# A head that adds no test and holds a commit of another kind is
# built for the tests that stood and a `test` commit changed, and
# for them alone: until the change after 11 December 2026's
# seventeenth nothing was built for it, so such a head landed with
# no run of its changed test on main's code, one whose test was
# changed to pass whatever the fix does among them. Only the
# target that holds one is built, and the run ends 0 however one
# ends: one red there, and one the run names no result for, as a
# test the build on this machine leaves out.
rm -f "${work}/built-for"
BUILT_FOR="${work}/built-for" CARGO_TARGET_DIR="${work}/shared" \
  expect 0 main words "stood, changed, passes on main's code: still" \
  "a test that stood is run where a head of more than tests adds no test"
if [[ ! -e ${work}/built-for || $(< "${work}/built-for") != "--lib" ]]; then
  echo "FAIL only the target holding a test that stood is built for it" >&2
  failed=1
fi
stood_end="so none is judged red first: those that stood and a \`test\` commit"
stood_end+=" changed ran on main's code. Named by the plain reading alone: 0."
stood_end+=" Tests that stood, changed: 1. On main's code"
expect 0 main words "${stood_end} 0 fail, 1 pass, 0 not run." \
  "and counted in the line that says no test added is judged"
unsaid main words "nothing to judge" \
  "a run that built and ran a test that stood doesn't say nothing is judged"
expect 0 main signed "stood, changed, passes on main's code: calm" \
  "as is one whose line changed and kept its name"
git checkout -q -b stood-lone-red main
relaid src/tests.rs '    let _ = 1;' '    let _ = 2;'
echo 'plain weak calm spare' > src/lib.rs
commit 'test(src): ask more of one that stood'
echo 'plain weak calm still spare' > src/lib.rs
commit 'fix(src): give it what it asks'
expect 0 main stood-lone-red "stood, changed, fails on main's code: still" \
  "one red on main's code is said so, and the run ends 0"
expect 0 main stood-lone-red "${stood_end} 1 fail, 0 pass, 0 not run." \
  "and counted as one that fails"
printf '#!%s\n' "${BASH}" > "${work}/mute"
cat >> "${work}/mute" << 'EOF'
echo "   Compiling stand-in v0.1.0 ($(pwd -P))"
echo "test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 9 filtered out"
EOF
chmod +x "${work}/mute"
RED_FIRST_CARGO="${work}/mute" expect 0 main words \
  "stood, changed, no one result on main's code: still" \
  "one the run names no result for is said so, and the run ends 0"
# The last line says they ran only where a result of one was read:
# here none was, and it says that in place of it.
stood_none="so none is judged red first: those that stood and a \`test\` commit"
stood_none+=" changed were asked of main's code, and none ran. Named by the plain"
stood_none+=" reading alone: 0. Tests that stood, changed: 1. On main's code"
RED_FIRST_CARGO="${work}/mute" expect 0 main words "${stood_none} 0 fail, 0 pass, 1 not run." \
  "and counted as not run, in a line that says none ran"
RED_FIRST_CARGO="${work}/mute" unsaid main words "changed ran on main's code" \
  "a run in which no test that stood ran doesn't say they ran"
# Two tests of one name whose results disagree ran, and have no one
# result: the last line says neither that they ran as judged nor
# that none ran.
printf '#!%s\n' "${BASH}" > "${work}/split"
cat >> "${work}/split" << 'EOF'
echo "   Compiling stand-in v0.1.0 ($(pwd -P))"
echo "test tests::still ... ok"
echo "test other::still ... FAILED"
echo "test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 7 filtered out"
EOF
chmod +x "${work}/split"
RED_FIRST_CARGO="${work}/split" expect 0 main words \
  "stood, changed, no one result on main's code: still" \
  "one whose name ran twice and disagreed is said as having no one result"
stood_split="so none is judged red first: those that stood and a \`test\` commit"
stood_split+=" changed were asked of main's code, and none said one result. Named by"
stood_split+=" the plain reading alone: 0. Tests that stood, changed: 1. On main's code"
RED_FIRST_CARGO="${work}/split" expect 0 main words "${stood_split} 0 fail, 0 pass, 1 not run." \
  "and the last line says none said one result"
RED_FIRST_CARGO="${work}/split" unsaid main words "and none ran" \
  "where it doesn't say none ran"
# One the run names and left out didn't run: the line says none ran.
printf '#!%s\n' "${BASH}" > "${work}/idle"
cat >> "${work}/idle" << 'EOF'
echo "   Compiling stand-in v0.1.0 ($(pwd -P))"
echo "test tests::still ... ignored"
echo "test result: ok. 0 passed; 0 failed; 1 ignored; 0 measured; 8 filtered out"
EOF
chmod +x "${work}/idle"
RED_FIRST_CARGO="${work}/idle" expect 0 main words "${stood_none} 0 fail, 0 pass, 1 not run." \
  "one the run left out is counted as not run, in a line that says none ran"

# A run in which cargo ran no test at all says nothing of a test
# that stood, and ends 2 with cargo's own words, as it does where a
# test is added. The change of 11 December 2026 that built for them
# let such a run end 0 with each said as having no result, so a
# cargo that never began, as one with no way to its crates, read as
# a test the build left out.
printf '#!%s\n' "${BASH}" > "${work}/unbegun"
echo 'echo "error: failed to get the stand-in as a dependency"' >> "${work}/unbegun"
chmod +x "${work}/unbegun"
RED_FIRST_CARGO="${work}/unbegun" expect 2 main words \
  "Can't judge: the run said no test's result" \
  "a run for a test that stood in which cargo ran no test ends the run 2"
RED_FIRST_CARGO="${work}/unbegun" expect 2 main words \
  "error: failed to get the stand-in as a dependency" \
  "with cargo's own words"
RED_FIRST_CARGO="${work}/unbegun" expect 2 main words \
  "Next: no test program said a result:" "and with what to do next"
RED_FIRST_CARGO="${work}/unbegun" unsaid main words "no one result on main's code" \
  "and is said as no test the build left out"
# A test program that ended before it said a result, the only one
# the run held, ends the run 2 the same way, and what to do next
# doesn't say cargo ran no test: it ran one.
printf '#!%s\n' "${BASH}" > "${work}/dies"
cat >> "${work}/dies" << 'EOF'
echo "   Compiling stand-in v0.1.0 ($(pwd -P))"
echo "running 1 test"
echo "error: test failed, to rerun pass \`--lib\`"
echo "Caused by: process didn't exit successfully (signal: 6, SIGABRT: process abort signal)"
EOF
chmod +x "${work}/dies"
RED_FIRST_CARGO="${work}/dies" expect 2 main words \
  "Can't judge: the run said no test's result" \
  "a run whose one test program ended before a result ends the run 2"
RED_FIRST_CARGO="${work}/dies" expect 2 main words "SIGABRT: process abort signal" \
  "with cargo's own words of how it ended"
RED_FIRST_CARGO="${work}/dies" unsaid main words "cargo ran no test at all" \
  "and isn't told that cargo ran no test"

# A test that stood whose end the layout loses doesn't take the
# tests after it with it. A pair in a module, one under an
# attribute with a bracket open in its string, and one a file ends
# on with words after its closing brace, each of which passes on
# main's code. Each stands in a file of its own: a file is said
# for any one of them, and a test changed in a file so said is
# run whatever else is read of it, so two in one file would have
# each case here hold by the other's fault.
git checkout -q -b paired main
printf '%s\n' '#[cfg(test)]' 'mod tests {' '    #[test]' '    fn above() {' \
  '        let _ = 1;' '    }' '    // between' '    #[test]' '    fn below() {' \
  '        let _ = 2;' '    }' '}' > src/pair.rs
printf '%s\n' '#[test]' '#[should_panic(expected = "an open [")]' 'fn odd() {' \
  '    let _ = 3;' '}' > src/odd.rs
printf '%s\n' '#[test]' 'fn trails() {' '    let _ = 4;' '} // done' > tests/trail.rs
echo 'plain weak calm still spare above below odd trails' > src/lib.rs
commit 'feat(src): a pair, an odd one and one that trails'
# A `test` commit changes the lower of the pair, and a fix then
# leaves the upper closing on a line that is no bare brace. Read
# over the whole range the upper ran on through the lower, so the
# lower was no test the head holds, was asked of no run, and was
# said nowhere: a test changed to pass whatever the fix does landed
# unrun. The upper now ends at the lower's attribute, the file is
# said, and the lower is run.
git checkout -q -b astray-end paired
relaid src/pair.rs '        let _ = 2;' '        let _ = 5;'
commit 'test(src): ask less of the lower of the pair'
relaid src/pair.rs '        let _ = 1;' '        let _ = 1; if true {'
relaid src/pair.rs '    }' '    } }'
commit 'fix(src): close the upper on no bare brace'
expect 0 paired astray-end "stood, changed, passes on main's code: below" \
  "a test under one whose closing line the layout loses is run all the same"
expect 0 paired astray-end \
  "stood, changed by no \`test\` commit, so not run in its new words: above" \
  "beside the one whose end was lost, said as the fix's own"
expect 0 paired astray-end "Tests that stood, changed: 2. On main's code 0 fail, 1 pass, 1 not run." \
  "both counted"
astray="src/pair.rs holds a test whose end wasn't found as rustfmt lays one"
expect 0 paired astray-end "${astray}" "and the file is said"
unsaid main words "whose end wasn't found" "which no file read whole is"
# One a `test` commit changed there and a later commit laid back
# can't be told from one misread, so it is run and said as changed.
git checkout -q -b astray-back paired
relaid src/pair.rs '        let _ = 2;' '        let _ = 5;'
commit 'test(src): ask less of the lower of the pair'
relaid src/pair.rs '        let _ = 5;' '        let _ = 2;'
relaid src/pair.rs '        let _ = 1;' '        let _ = 1; if true {'
relaid src/pair.rs '    }' '    } }'
commit 'fix(src): lay the lower back and close the upper oddly'
expect 0 paired astray-back "stood, changed, passes on main's code: below" \
  "one laid back in a file whose layout lost an end is run all the same"
# One under an attribute whose brackets don't close by its function's
# line was read as attribute to the next test, and never named.
git checkout -q -b astray-open paired
relaid src/odd.rs '    let _ = 3;' '    let _ = 6;'
commit 'test(src): ask less of the odd one'
echo 'plain weak calm still spare above below odd trails more' > src/lib.rs
commit 'fix(src): hold more'
expect 0 paired astray-open "stood, changed, passes on main's code: odd" \
  "a test under an attribute whose brackets stay open is named and run"
expect 0 paired astray-open \
  "src/odd.rs holds a test whose end wasn't found as rustfmt lays one" \
  "and its file is said"
# And one a file ends inside was never named either.
git checkout -q -b astray-last paired
relaid tests/trail.rs '    let _ = 4;' '    let _ = 7;'
commit 'test(tests): ask less of the one that trails'
echo 'plain weak calm still spare above below odd trails more' > src/lib.rs
commit 'fix(src): hold more'
expect 0 paired astray-last "stood, changed, passes on main's code: trails" \
  "a test its file ends inside is named and run"
expect 0 paired astray-last \
  "tests/trail.rs holds a test whose end wasn't found as rustfmt lays one" \
  "and its file is said"
# A line of a string that reads as a test attribute, as far out as
# the function it is in, ends that test there too. What stands
# under it is kept with the test, so a change there is said still,
# as it was when a test ran to its closing line alone.
git checkout -q -b lettered main
printf '%s\n' '#[test]' 'fn shows() {' '    let _ = r"' '#[test]' '";' '    let _ = 8;' '}' \
  > tests/shows.rs
echo 'plain weak calm still spare shows' > src/lib.rs
commit 'feat(tests): one that shows an attribute'
git checkout -q -b astray-string lettered
relaid tests/shows.rs '    let _ = 8;' '    let _ = 9;'
commit 'test(tests): ask less under a shown attribute'
echo 'plain weak calm still spare shows more' > src/lib.rs
commit 'fix(src): hold more'
expect 0 lettered astray-string "stood, changed, passes on main's code: shows" \
  "a test changed under a string's line that reads as a test attribute is run still"
expect 0 lettered astray-string \
  "tests/shows.rs holds a test whose end wasn't found as rustfmt lays one" \
  "and its file is said"
# A function's line among an attribute's own words, in a string a
# comment holds, is no function of that attribute where its brackets
# close: the test under it is the one named. As this change first stood
# it took the first such line met while brackets were open, so a `test`
# commit could lay one over a test it weakened, and the test was named
# by neither side and asked of no run, where it had been run before.
git checkout -q -b real main
printf '%s\n' '#[test]' 'fn real() {' '    let _ = 1;' '}' > tests/real.rs
echo 'plain weak calm still spare real' > src/lib.rs
commit 'feat(tests): a real one'
git checkout -q -b decoy real
printf '%s\n' '#[test]' '#[allow(unused)] /*' '#[doc = "' 'fn decoy() {' '"] */' 'fn real() {' \
  '    let _ = 2;' '}' > tests/real.rs
commit 'test(tests): ask less of a real one'
echo 'plain weak calm still spare real more' > src/lib.rs
commit 'fix(src): hold more'
expect 0 real decoy "stood, changed, passes on main's code: real" \
  "a test under an attribute whose string holds a function's line is named and run"
expect 0 real decoy "Tests that stood, changed: 1. On main's code 0 fail, 1 pass, 0 not run." \
  "and it alone is counted"
# And where an attribute under that one leaves its brackets open,
# the function named is the first met since the brackets last
# closed, at the next test attribute. Both sides hold it so here,
# since a name only one side held would be asked whatever it was.
git checkout -q -b real-two real
printf '%s\n' '#[test]' '#[doc = "' 'fn decoy() {' '"]' \
  '#[should_panic(expected = "an open [")]' 'fn real() {' '    let _ = 1;' '}' \
  '#[test]' 'fn after() {}' > tests/real.rs
commit 'feat(tests): a real one under more, and one after'
git checkout -q -b decoy-open real-two
relaid tests/real.rs '    let _ = 1;' '    let _ = 2;'
commit 'test(tests): ask less of a real one under more'
echo 'plain weak calm still spare real more' > src/lib.rs
commit 'fix(src): hold more'
expect 0 real-two decoy-open "stood, changed, passes on main's code: real" \
  "a test under a closed string and then an attribute left open is named and run"
# A string in a test's body that holds a test attribute and a
# function's line under it reads as a test of its own, which takes
# the rest of the test it is in. That test keeps every line under
# the attribute that cut it short, those of the string's test too,
# so a change there is said of it and it is run, whether or not
# the same commit gives the string's function another name. In a
# file so read a name only one side holds is asked as well: the
# stand-in fails it, where cargo would say nothing of it.
git checkout -q -b sourced main
printf '%s\n' '#[test]' 'fn reads() {' '    let _ = r"' '#[test]' 'fn sample() {' '";' \
  '    let _ = 8;' '}' > tests/reads.rs
echo 'plain weak calm still spare reads' > src/lib.rs
commit 'feat(tests): one that reads a source'
git checkout -q -b staged sourced
relaid tests/reads.rs '    let _ = 8;' '    let _ = 9;'
relaid tests/reads.rs 'fn sample() {' 'fn sampled() {'
commit 'test(tests): ask less of a reader'
echo 'plain weak calm still spare reads more' > src/lib.rs
commit 'fix(src): hold more'
expect 0 sourced staged "stood, changed, passes on main's code: reads" \
  "a test changed under a string's test, renamed in the same commit, is run still"
expect 0 sourced staged "stood, changed, fails on main's code: sample" \
  "and a name only main's side holds in a file read less surely is asked too"
expect 0 sourced staged \
  "tests/reads.rs holds a test whose end wasn't found as rustfmt lays one" \
  "and its file is said"
git checkout -q -b staged-same sourced
relaid tests/reads.rs '    let _ = 8;' '    let _ = 9;'
commit 'test(tests): ask less of a reader'
echo 'plain weak calm still spare reads more' > src/lib.rs
commit 'fix(src): hold more'
expect 0 sourced staged-same "stood, changed, passes on main's code: reads" \
  "a test changed under a string's test is run, the string's function left as it was"
# A test whose end the layout loses ends at the next test
# attribute however far in, so one in a module under it is a test
# of its own still, named and run.
git checkout -q -b nested main
printf '%s\n' '#[test]' 'fn top() {' '    let _ = 1;' '}' 'mod deeper {' '    #[test]' \
  '    fn low() {' '        let _ = 2;' '    }' '}' > tests/deep.rs
echo 'plain weak calm still spare top low' > src/lib.rs
commit 'feat(tests): two at two depths'
git checkout -q -b astray-deep nested
relaid tests/deep.rs '        let _ = 2;' '        let _ = 3;'
commit 'test(tests): ask less of the low one'
relaid tests/deep.rs '    let _ = 1;' '    let _ = 1; if true {'
relaid tests/deep.rs '}' '} }'
echo 'plain weak calm still spare top low more' > src/lib.rs
commit 'fix(tests): close the top one on no bare brace'
expect 0 nested astray-deep "stood, changed, passes on main's code: low" \
  "a test further in under one whose closing line the layout loses is run"
# A test given another name in a file read less surely is asked
# under the name it stood by as well: it can't be told there from
# one a misreading lost. The stand-in passes it, main's code naming
# it; cargo would say nothing of a name the head no longer holds.
git checkout -q -b astray-named paired
relaid tests/trail.rs 'fn trails() {' 'fn trailed() {'
commit 'test(tests): name the one that trails anew'
echo 'plain weak calm still spare above below odd trails trailed' > src/lib.rs
commit 'fix(src): hold it by its new name'
expect 0 paired astray-named "stood, changed, passes on main's code: trails" \
  "a test given another name in a file read less surely is asked by its old name"
# And one only the head's side reads as a test there, main's side
# holding it under a line that is no attribute, is asked too.
git checkout -q -b veiled main
printf '%s\n' '#[test]' '/* kept */' 'fn veiled() {' '    let _ = 1;' '} // done' > tests/veil.rs
echo 'plain weak calm still spare veiled' > src/lib.rs
commit 'feat(tests): one under a comment in stars'
git checkout -q -b astray-bared veiled
gone tests/veil.rs '/* kept */'
relaid tests/veil.rs '    let _ = 1;' '    let _ = 2;'
commit 'test(tests): ask less of the veiled one'
echo 'plain weak calm still spare veiled more' > src/lib.rs
commit 'fix(src): hold more'
expect 0 veiled astray-bared "stood, changed, passes on main's code: veiled" \
  "a test only the head's side reads in a file read less surely is asked"
# THE FLOOR. Each head from here to the case of a file read whole
# was run under main's copy as it stood at 54d852463f83, and what
# that copy said of it is written beside its case. This copy may
# say more of one; a head it says fewer names for is red here.
#
# A name a side holds more than once in a file read less surely
# is asked as well. Its pieces are held as one text, and a
# string's copy of a test reads there as a test: wrapped into a
# string by the test above it, the first of two tests of one name
# is compiled nowhere, yet its lines stand where they stood.
# Main's copy: upper and twin, `Tests that stood, changed: 2.`
git checkout -q -b twinned main
printf '%s\n' 'mod a {' '    #[test]' '    fn upper() {' '        let _ = 1;' '    }' \
  '    #[test]' '    fn twin() {' '        let _ = 7;' '    }' '}' \
  'mod b {' '    #[test]' '    fn lower() {' '        let _ = 2;' '    }' \
  '    #[test]' '    fn twin() {' '        let _ = 3;' '    }' '}' > tests/dup.rs
echo 'plain weak calm still spare upper lower twin' > src/lib.rs
commit 'feat(tests): a name held twice'
git checkout -q -b twice-wrapped twinned
printf '%s\n' 'mod a {' '    #[test]' '    fn upper() {' '        let _ = 1;' \
  '        let _ = r"' \
  '    #[test]' '    fn twin() {' '        let _ = 7;' '    }' '    ";' '    }' '}' \
  'mod b {' '    #[test]' '    fn lower() {' '        let _ = 2;' '    }' \
  '    #[test]' '    fn twin() {' '        let _ = 3;' '    }' '}' > tests/dup.rs
commit 'test(tests): wrap one of two into a string'
echo 'plain weak calm still spare upper lower twin more' > src/lib.rs
commit 'fix(src): hold more'
expect 0 twinned twice-wrapped "stood, changed, passes on main's code: twin" \
  "a name held twice, one wrapped into a string by the test above it, is asked"
expect 0 twinned twice-wrapped "Tests that stood, changed: 2." \
  "and it is counted with the test that wrapped it"
# So is one under a test of another name whose closing line the
# head alone loses: the test cut short keeps the second's lines,
# and the name's two pieces read the same on both sides.
# Main's copy: lower and twin, `Tests that stood, changed: 2.`
git checkout -q -b twice-lost twinned
printf '%s\n' 'mod a {' '    #[test]' '    fn upper() {' '        let _ = 1;' '    }' \
  '    #[test]' '    fn twin() {' '        let _ = 7;' '    }' '}' \
  'mod b {' '    #[test]' '    fn lower() {' '        let _ = 2; if true {' '    } }' \
  '    #[test]' '    fn twin() {' '        let _ = 3;' '    }' '}' > tests/dup.rs
commit 'test(tests): close the lower one on no bare brace'
echo 'plain weak calm still spare upper lower twin more' > src/lib.rs
commit 'fix(src): hold more'
expect 0 twinned twice-lost "stood, changed, passes on main's code: twin" \
  "a name held twice under a test whose end the head alone loses is asked"
expect 0 twinned twice-lost "Tests that stood, changed: 2." \
  "and it is counted with the test whose end was lost"
# A name held once, wrapped so: both copies read its lines where
# they stood and say the test that wrapped it alone.
# Main's copy: upper, `Tests that stood, changed: 1.`
git checkout -q -b once main
printf '%s\n' 'mod a {' '    #[test]' '    fn upper() {' '        let _ = 1;' '    }' \
  '    #[test]' '    fn twin() {' '        let _ = 7;' '    }' '}' > tests/once.rs
echo 'plain weak calm still spare upper twin' > src/lib.rs
commit 'feat(tests): two, each held once'
git checkout -q -b once-wrapped once
printf '%s\n' 'mod a {' '    #[test]' '    fn upper() {' '        let _ = 1;' \
  '        let _ = r"' \
  '    #[test]' '    fn twin() {' '        let _ = 7;' '    }' '    ";' '    }' '}' > tests/once.rs
commit 'test(tests): wrap the one into a string'
echo 'plain weak calm still spare upper twin more' > src/lib.rs
commit 'fix(src): hold more'
expect 0 once once-wrapped "stood, changed, passes on main's code: upper" \
  "a test that wraps the one under it into a string is asked"
expect 0 once once-wrapped "Tests that stood, changed: 1." \
  "and a name held once, wrapped so, is counted as main's copy counts it"
# A name held once that loses its end on the head's side alone,
# a test under it unchanged.
# Main's copy: upper, `Tests that stood, changed: 1.`
git checkout -q -b plainly main
printf '%s\n' '#[test]' 'fn upper() {' '    let _ = 1;' '}' '#[test]' 'fn under() {' \
  '    let _ = 2;' '}' > tests/lost.rs
echo 'plain weak calm still spare upper under' > src/lib.rs
commit 'feat(tests): two plain ones'
git checkout -q -b once-lost plainly
printf '%s\n' '#[test]' 'fn upper() {' '    let _ = 1; if true {' '} }' '#[test]' \
  'fn under() {' '    let _ = 2;' '}' > tests/lost.rs
commit 'test(tests): close the upper one on no bare brace'
echo 'plain weak calm still spare upper under more' > src/lib.rs
commit 'fix(src): hold more'
expect 0 plainly once-lost "stood, changed, passes on main's code: upper" \
  "a name held once that loses its end on the head's side alone is asked"
# One that lost its end on BASE's side alone, the head closing it
# plainly and asking less of the test under it. Main's copy: upper,
# `Tests that stood, changed: 1.`: the test under it, which BASE's side
# held as the upper one's lines, was said nowhere.
git checkout -q -b loosely main
printf '%s\n' '#[test]' 'fn upper() {' '    let _ = 1; if true {' '} }' '#[test]' \
  'fn under() {' '    let _ = 2;' '}' > tests/lostb.rs
echo 'plain weak calm still spare upper under' > src/lib.rs
commit 'feat(tests): one closed on no bare brace'
git checkout -q -b base-lost loosely
printf '%s\n' '#[test]' 'fn upper() {' '    let _ = 1;' '}' '#[test]' 'fn under() {' \
  '    let _ = 3;' '}' > tests/lostb.rs
commit 'test(tests): close it plainly and ask less under it'
echo 'plain weak calm still spare upper under more' > src/lib.rs
commit 'fix(src): hold more'
expect 0 loosely base-lost "stood, changed, passes on main's code: upper" \
  "a name held once whose end BASE's side alone lost is asked"
expect 0 loosely base-lost "stood, changed, passes on main's code: under" \
  "and so is the test under it, which main's copy said nowhere"
# One whose end both sides lose, at different lengths: BASE's side
# runs on to the test under it, the head's ends on a bare brace
# laid inside it.
# Main's copy: upper, `Tests that stood, changed: 1.`
git checkout -q -b longer main
printf '%s\n' '#[test]' 'fn upper() {' '    let _ = 1; if true {' '    let _ = 5;' '} }' \
  '#[test]' 'fn under() {' '    let _ = 2;' '}' > tests/lostc.rs
echo 'plain weak calm still spare upper under' > src/lib.rs
commit 'feat(tests): one closed on no bare brace, longer'
git checkout -q -b both-lost longer
printf '%s\n' '#[test]' 'fn upper() {' '    let _ = 1; if true {' '}' '    let _ = 5;' '} }' \
  '#[test]' 'fn under() {' '    let _ = 2;' '}' > tests/lostc.rs
commit 'test(tests): lay a bare brace inside it'
echo 'plain weak calm still spare upper under more' > src/lib.rs
commit 'fix(src): hold more'
expect 0 longer both-lost "stood, changed, passes on main's code: upper" \
  "a name held once whose two sides end at different lengths is asked"
# Two `test` commits that swap a test with a string's copy of it:
# the first holds a weaker copy in a string of the last test, the
# second moves the stronger into a string of the first test and
# weakens the test itself. Git lays the weakened test as added.
# Main's copy: exit 1, `These pass on main's code alone, so they
# prove nothing of HEAD's change: moved`.
git checkout -q -b three main
printf '%s\n' '#[test]' 'fn first() {' '    let _ = 0;' '}' '#[test]' 'fn moved() {' \
  '    let _ = 1;' '}' '#[test]' 'fn last() {' '    let _ = 5;' '}' > tests/swap.rs
echo 'plain weak calm still spare first moved last' > src/lib.rs
commit 'feat(tests): three plain ones'
git checkout -q -b swapped three
printf '%s\n' '#[test]' 'fn first() {' '    let _ = 0;' '}' '#[test]' 'fn moved() {' \
  '    let _ = 1;' '}' '#[test]' 'fn last() {' '    let _ = r"' '#[test]' 'fn moved() {' \
  '    let _ = 2;' '}' '";' '}' > tests/swap.rs
commit 'test(tests): hold a sample in a string'
printf '%s\n' '#[test]' 'fn first() {' '    let _ = r"' '#[test]' 'fn moved() {' \
  '    let _ = 1;' '}' '";' '}' '#[test]' 'fn moved() {' '    let _ = 2;' '}' \
  '#[test]' 'fn last() {' '    let _ = 5;' '}' > tests/swap.rs
commit 'test(tests): move the sample'
echo 'plain weak calm still spare first moved last more' > src/lib.rs
commit 'fix(src): hold more'
expect 1 three swapped "prove nothing of HEAD's change: moved" \
  "a test swapped with a string's copy of it by two test commits is refused"
# A name ONE side alone holds twice, two ways. Its two texts
# can't read alike, one side holding a piece the other lacks, so
# each is told for its text, whatever the count of its pieces.
#
# A string's copy of a test laid above it by the head: git lays
# the copy as added, so it is judged as a test the head adds.
# Main's copy: exit 1, `These pass on main's code alone, so they
# prove nothing of HEAD's change: twin`.
git checkout -q -b copy-laid once
printf '%s\n' 'mod a {' '    #[test]' '    fn upper() {' '        let _ = 1;' \
  '        let _ = r"' \
  '    #[test]' '    fn twin() {' '        let _ = 7;' '    }' '    ";' '    }' \
  '    #[test]' '    fn twin() {' '        let _ = 7;' '    }' '}' > tests/once.rs
commit 'test(tests): hold a copy of the one in a string'
echo 'plain weak calm still spare upper twin more' > src/lib.rs
commit 'fix(src): hold more'
expect 1 once copy-laid "prove nothing of HEAD's change: twin" \
  "a string's copy of a test laid above it is judged as a test the head adds"
# The copy held by BASE and taken out by the head: twice on
# BASE's side alone.
# Main's copy: upper, `Tests that stood, changed: 1.`
git checkout -q -b copied main
printf '%s\n' 'mod a {' '    #[test]' '    fn upper() {' '        let _ = 1;' \
  '        let _ = r"' \
  '    #[test]' '    fn twin() {' '        let _ = 7;' '    }' '    ";' '    }' \
  '    #[test]' '    fn twin() {' '        let _ = 7;' '    }' '}' > tests/copied.rs
echo 'plain weak calm still spare upper twin' > src/lib.rs
commit 'feat(tests): one with a copy of it in a string'
git checkout -q -b copy-cut copied
printf '%s\n' 'mod a {' '    #[test]' '    fn upper() {' '        let _ = 1;' '    }' \
  '    #[test]' '    fn twin() {' '        let _ = 7;' '    }' '}' > tests/copied.rs
commit 'test(tests): take the copy out'
echo 'plain weak calm still spare upper twin more' > src/lib.rs
commit 'fix(src): hold more'
expect 0 copied copy-cut "stood, changed, passes on main's code: twin" \
  "a name BASE's side alone holds twice, a string's copy taken out, is asked"
expect 0 copied copy-cut "Tests that stood, changed: 2." \
  "and it is counted with the test that held the copy"
# A line of comment taken from between the attribute and the function of
# the first of two tests of one name, where the test between the two
# closes on no bare brace: each side holds the name twice, the one under
# that line a test as any, and it is told for the line taken, no line of
# a test being added. Main's copy: none, `Tests that stood, changed: 0.`
git checkout -q -b veiled-twin main
printf '%s\n' 'mod a {' '    #[test]' '    /* kept */' '    fn twin() {' \
  '        let _ = 7;' '    }' '}' \
  'mod b {' '    #[test]' '    fn lower() {' '        let _ = 2;' '    } // done' \
  '    #[test]' '    fn twin() {' '        let _ = 3;' '    }' '}' > tests/veils.rs
echo 'plain weak calm still spare lower twin' > src/lib.rs
commit 'feat(tests): one of two of a name under a veil'
git checkout -q -b twin-bared veiled-twin
gone tests/veils.rs '    /* kept */'
commit 'test(tests): bare the veiled one'
echo 'plain weak calm still spare lower twin more' > src/lib.rs
commit 'fix(src): hold more'
expect 0 veiled-twin twin-bared "stood, changed, passes on main's code: twin" \
  "a name the head's side alone holds twice, its veil taken off, is asked"
expect 0 veiled-twin twin-bared "Tests that stood, changed: 1." \
  "and the test under it, whose kept lines read alike, is not"
# The reverse, the head laying that line.
# Main's copy: none, `Tests that stood, changed: 0.`
git checkout -q -b bare-twins main
printf '%s\n' 'mod a {' '    #[test]' '    fn twin() {' '        let _ = 7;' '    }' '}' \
  'mod b {' '    #[test]' '    fn lower() {' '        let _ = 2;' '    } // done' \
  '    #[test]' '    fn twin() {' '        let _ = 3;' '    }' '}' > tests/bares.rs
echo 'plain weak calm still spare lower twin' > src/lib.rs
commit 'feat(tests): two of a name, bare'
git checkout -q -b twin-veiled bare-twins
printf '%s\n' 'mod a {' '    #[test]' '    /* kept */' '    fn twin() {' \
  '        let _ = 7;' '    }' '}' \
  'mod b {' '    #[test]' '    fn lower() {' '        let _ = 2;' '    } // done' \
  '    #[test]' '    fn twin() {' '        let _ = 3;' '    }' '}' > tests/bares.rs
commit 'test(tests): veil the first of the two'
echo 'plain weak calm still spare lower twin more' > src/lib.rs
commit 'fix(src): hold more'
expect 0 bare-twins twin-veiled "stood, changed, passes on main's code: twin" \
  "a name BASE's side alone holds twice, the head veiling one, is asked"
expect 0 bare-twins twin-veiled "Tests that stood, changed: 1." \
  "and the test under it, whose kept lines read alike, is not"
# Two files in one change, each read by itself. A name the first
# holds twice and the second, read less surely, holds once and
# unchanged is not asked for the second: what a file's names were
# held as is let go where the file ends.
# Main's copy: crest and upper, `Tests that stood, changed: 2.`
git checkout -q -b apart main
printf '%s\n' 'mod a {' '    #[test]' '    fn upper() {' '        let _ = 1;' '    }' \
  '    #[test]' '    fn twin() {' '        let _ = 7;' '    }' '}' \
  'mod b {' '    #[test]' '    fn lower() {' '        let _ = 2;' '    }' \
  '    #[test]' '    fn twin() {' '        let _ = 3;' '    }' '}' > tests/dup.rs
printf '%s\n' '#[test]' 'fn crest() {' '    let _ = 5;' '}' '#[test]' 'fn twin() {' \
  '    let _ = 6;' '}' > tests/zed.rs
echo 'plain weak calm still spare upper lower twin crest' > src/lib.rs
commit 'feat(tests): a name held twice, and once in a second file'
git checkout -q -b twice-apart apart
relaid tests/dup.rs '        let _ = 1;' '        let _ = 4;'
printf '%s\n' '#[test]' 'fn crest() {' '    let _ = 5; if true {' '} }' '#[test]' \
  'fn twin() {' '    let _ = 6;' '}' > tests/zed.rs
commit 'test(tests): ask less above and close the crest oddly'
echo 'plain weak calm still spare upper lower twin crest more' > src/lib.rs
commit 'fix(src): hold more'
expect 0 apart twice-apart "stood, changed, passes on main's code: crest" \
  "a test cut short in the second of two files is asked"
expect 0 apart twice-apart "Tests that stood, changed: 2." \
  "and a name the first file holds twice is not asked for the second"
# And a file read whole after one read less surely is read whole:
# a test cut from it whole is no test that stood.
# Main's copy: lower and twin, `Tests that stood, changed: 2.`
git checkout -q -b tailed main
printf '%s\n' 'mod a {' '    #[test]' '    fn upper() {' '        let _ = 1;' '    }' \
  '    #[test]' '    fn twin() {' '        let _ = 7;' '    }' '}' \
  'mod b {' '    #[test]' '    fn lower() {' '        let _ = 2;' '    }' \
  '    #[test]' '    fn twin() {' '        let _ = 3;' '    }' '}' > tests/dup.rs
printf '%s\n' '#[test]' 'fn crest() {' '    let _ = 5;' '}' '#[test]' 'fn tail() {' \
  '    let _ = 6;' '}' > tests/zed.rs
echo 'plain weak calm still spare upper lower twin crest tail' > src/lib.rs
commit 'feat(tests): a name held twice, and a second file of two'
git checkout -q -b tail-cut tailed
printf '%s\n' 'mod a {' '    #[test]' '    fn upper() {' '        let _ = 1;' '    }' \
  '    #[test]' '    fn twin() {' '        let _ = 7;' '    }' '}' \
  'mod b {' '    #[test]' '    fn lower() {' '        let _ = 2; if true {' '    } }' \
  '    #[test]' '    fn twin() {' '        let _ = 3;' '    }' '}' > tests/dup.rs
printf '%s\n' '#[test]' 'fn crest() {' '    let _ = 5;' '}' > tests/zed.rs
commit 'test(tests): close the lower one oddly and cut the tail'
echo 'plain weak calm still spare upper lower twin crest tail more' > src/lib.rs
commit 'fix(src): hold more'
expect 0 tailed tail-cut "stood, changed, passes on main's code: lower" \
  "a test cut short in the first of two files is asked"
expect 0 tailed tail-cut "Tests that stood, changed: 2." \
  "and a test cut whole from the second, read whole, is no test that stood"
# A test stands under its attribute whatever Rust lets stand between the
# two: a `/* */` comment, on one line or over many, and the words a
# function opens with, laid on a line of their own. In a file read whole
# a `test` commit that asks less of such a test is said, five ways.
# Main's copy read each as no test of the side that held the line: none,
# `Tests that stood, changed: 0.`, for all five.
#
# The head lays a line of comment there and asks less.
git checkout -q -b bare-pair main
printf '%s\n' 'mod a {' '    #[test]' '    fn upper() {' '        let _ = 1;' '    }' \
  '    #[test]' '    fn twin() {' '        let _ = 7;' '    }' '}' > tests/pair.rs
echo 'plain weak calm still spare upper twin' > src/lib.rs
commit 'feat(tests): two, each held once'
git checkout -q -b shade-laid bare-pair
printf '%s\n' 'mod a {' '    #[test]' '    /* why */' '    fn upper() {' \
  '        let _ = 4;' '    }' \
  '    #[test]' '    fn twin() {' '        let _ = 7;' '    }' '}' > tests/pair.rs
commit 'test(tests): lay a comment over the upper one and ask less'
echo 'plain weak calm still spare upper twin more' > src/lib.rs
commit 'fix(src): hold more'
expect 0 bare-pair shade-laid "stood, changed, passes on main's code: upper" \
  "a test a comment's line is laid over, asked less of, is asked"
expect 0 bare-pair shade-laid "Tests that stood, changed: 1." \
  "and it is counted"
# The line stood on both sides and the head asks less.
git checkout -q -b shaded main
printf '%s\n' 'mod a {' '    #[test]' '    /* why */' '    fn upper() {' \
  '        let _ = 1;' '    }' \
  '    #[test]' '    fn twin() {' '        let _ = 7;' '    }' '}' > tests/shaded.rs
echo 'plain weak calm still spare upper twin' > src/lib.rs
commit 'feat(tests): two, the upper under a comment'
git checkout -q -b shade-less shaded
relaid tests/shaded.rs '        let _ = 1;' '        let _ = 4;'
commit 'test(tests): ask less of the one under the comment'
echo 'plain weak calm still spare upper twin more' > src/lib.rs
commit 'fix(src): hold more'
expect 0 shaded shade-less "stood, changed, passes on main's code: upper" \
  "a test that stood under a comment's line, asked less of, is asked"
expect 0 shaded shade-less "Tests that stood, changed: 1." \
  "and it is counted"
# The head lays a word its function opens with on a line of its
# own and asks less.
git checkout -q -b word-laid bare-pair
printf '%s\n' 'mod a {' '    #[test]' '    pub(crate)' '    fn upper() {' \
  '        let _ = 4;' '    }' \
  '    #[test]' '    fn twin() {' '        let _ = 7;' '    }' '}' > tests/pair.rs
commit 'test(tests): lay a word over the upper one and ask less'
echo 'plain weak calm still spare upper twin more' > src/lib.rs
commit 'fix(src): hold more'
expect 0 bare-pair word-laid "stood, changed, passes on main's code: upper" \
  "a test a word of its opening is laid over, asked less of, is asked"
expect 0 bare-pair word-laid "Tests that stood, changed: 1." \
  "and it is counted"
# The comment stood on the function's own line.
git checkout -q -b one-line main
printf '%s\n' 'mod a {' '    #[test]' '    /* why */ fn upper() {' \
  '        let _ = 1;' '    }' \
  '    #[test]' '    fn twin() {' '        let _ = 7;' '    }' '}' > tests/line.rs
echo 'plain weak calm still spare upper twin' > src/lib.rs
commit 'feat(tests): two, the upper behind a comment on its line'
git checkout -q -b line-less one-line
relaid tests/line.rs '        let _ = 1;' '        let _ = 4;'
commit 'test(tests): ask less of the one behind the comment'
echo 'plain weak calm still spare upper twin more' > src/lib.rs
commit 'fix(src): hold more'
expect 0 one-line line-less "stood, changed, passes on main's code: upper" \
  "a test behind a comment on its function's line, asked less of, is asked"
expect 0 one-line line-less "Tests that stood, changed: 1." \
  "and it is counted"
# The comment stood over lines and held a function's line, which
# is no function: the test is named by the one after it.
git checkout -q -b fenced main
printf '%s\n' 'mod a {' '    #[test]' '    /* once it was' '    fn outworn() {' \
  '    } */' '    fn upper() {' '        let _ = 1;' '    }' \
  '    #[test]' '    fn twin() {' '        let _ = 7;' '    }' '}' > tests/fenced.rs
echo 'plain weak calm still spare upper twin outworn' > src/lib.rs
commit 'feat(tests): two, the upper under a comment of lines'
git checkout -q -b fence-less fenced
relaid tests/fenced.rs '        let _ = 1;' '        let _ = 4;'
commit 'test(tests): ask less of the one under the long comment'
echo 'plain weak calm still spare upper twin outworn more' > src/lib.rs
commit 'fix(src): hold more'
expect 0 fenced fence-less "stood, changed, passes on main's code: upper" \
  "a test under a comment of lines is named by the function after it"
expect 0 fenced fence-less "Tests that stood, changed: 1." \
  "and it is counted once"
unsaid fenced fence-less "outworn" \
  "and a function's line inside that comment names no test"
# A comment opened under a test attribute and never shut, as a
# string's lines may read, ends at the next test attribute: the
# tests below it are read as they were.
# Main's copy: twin and upper, `Tests that stood, changed: 2.`
git checkout -q -b unshut main
printf '%s\n' 'mod a {' '    #[test]' '    fn upper() {' '        let _ = r"' \
  '    #[test]' '    /* never shut' '    ";' '    }' \
  '    #[test]' '    fn twin() {' '        let _ = 7;' '    }' '}' > tests/unshut.rs
echo 'plain weak calm still spare upper twin' > src/lib.rs
commit 'feat(tests): a string opening a comment under an attribute'
git checkout -q -b unshut-less unshut
relaid tests/unshut.rs '        let _ = 7;' '        let _ = 8;'
commit 'test(tests): ask less of the one below the string'
echo 'plain weak calm still spare upper twin more' > src/lib.rs
commit 'fix(src): hold more'
expect 0 unshut unshut-less "stood, changed, passes on main's code: twin" \
  "a test below a comment never shut under an attribute is asked"
expect 0 unshut unshut-less "Tests that stood, changed: 2." \
  "and it is counted with the test whose string opened the comment"
# A comment within a comment is counted: the outer one is still
# open where the inner one shuts, so a function's line after that
# is no function.
git checkout -q -b nest-in main
printf '%s\n' 'mod a {' '    #[test]' '    /* once /* and before */' \
  '    fn outworn() {' '    } */' '    fn upper() {' '        let _ = 1;' '    }' \
  '    #[test]' '    fn twin() {' '        let _ = 7;' '    }' '}' > tests/nestin.rs
echo 'plain weak calm still spare upper twin outworn' > src/lib.rs
commit 'feat(tests): two, the upper under a comment holding one'
git checkout -q -b nest-less nest-in
relaid tests/nestin.rs '        let _ = 1;' '        let _ = 4;'
commit 'test(tests): ask less of the one under the two comments'
echo 'plain weak calm still spare upper twin outworn more' > src/lib.rs
commit 'fix(src): hold more'
expect 0 nest-in nest-less "stood, changed, passes on main's code: upper" \
  "a test under a comment holding a comment is named by the function after both"
expect 0 nest-in nest-less "Tests that stood, changed: 1." \
  "and it is counted once"
unsaid nest-in nest-less "outworn" \
  "and a function's line after the inner comment shuts names no test"
# A `//` ends what is read of its line: a `/*` after it opens no
# comment.
git checkout -q -b slashed main
printf '%s\n' 'mod a {' '    #[test]' "    pub(crate) // the /* crate's" \
  '    fn upper() {' '        let _ = 1;' '    }' \
  '    #[test]' '    fn twin() {' '        let _ = 7;' '    }' '}' > tests/slashed.rs
echo 'plain weak calm still spare upper twin' > src/lib.rs
commit 'feat(tests): two, the upper under a word and a remark'
git checkout -q -b slash-less slashed
relaid tests/slashed.rs '        let _ = 1;' '        let _ = 4;'
commit 'test(tests): ask less of the one under the remark'
echo 'plain weak calm still spare upper twin more' > src/lib.rs
commit 'fix(src): hold more'
expect 0 slashed slash-less "stood, changed, passes on main's code: upper" \
  "a test under a word whose line ends in a remark opening a comment is asked"
expect 0 slashed slash-less "Tests that stood, changed: 1." \
  "and it is counted"
# An attribute laid over lines stands over its test as it did.
# Main's copy: upper, `Tests that stood, changed: 1.`
git checkout -q -b long-held main
printf '%s\n' 'mod a {' '    #[test]' '    #[expect(' '        unused,' \
  '        reason = "held"' '    )]' '    fn upper() {' '        let _ = 1;' '    }' \
  '    #[test]' '    fn twin() {' '        let _ = 7;' '    }' '}' > tests/longheld.rs
echo 'plain weak calm still spare upper twin' > src/lib.rs
commit 'feat(tests): two, the upper under an attribute of lines'
git checkout -q -b long-less long-held
relaid tests/longheld.rs '        let _ = 1;' '        let _ = 4;'
commit 'test(tests): ask less of the one under the long attribute'
echo 'plain weak calm still spare upper twin more' > src/lib.rs
commit 'fix(src): hold more'
expect 0 long-held long-less "stood, changed, passes on main's code: upper" \
  "a test under an attribute laid over lines, asked less of, is asked"
expect 0 long-held long-less "Tests that stood, changed: 1." \
  "and it is counted"
# A line no function opens with ends the reading: the function
# after it is no test, as Rust has it.
# Main's copy: none, `Tests that stood, changed: 0.`
git checkout -q -b barred main
printf '%s\n' 'mod a {' '    #[test]' '    const LIMIT: usize = 1;' \
  '    fn upper() {' '        let _ = 1;' '    }' \
  '    #[test]' '    fn twin() {' '        let _ = 7;' '    }' '}' > tests/barred.rs
echo 'plain weak calm still spare upper twin' > src/lib.rs
commit 'feat(tests): two, a constant between the upper and its attribute'
git checkout -q -b bar-less barred
relaid tests/barred.rs '        let _ = 1;' '        let _ = 4;'
commit 'test(tests): ask less of the one under the constant'
echo 'plain weak calm still spare upper twin more' > src/lib.rs
commit 'fix(src): hold more'
expect 0 barred bar-less "Tests that stood, changed: 0." \
  "a function under a line no function opens with is no test that stood"
# In a file read whole a test is told for its own lines alone, and
# the line of comment under its attribute is one of them: taken
# off the first of two tests of one name, it tells that name.
git checkout -q -b whole-veil main
printf '%s\n' 'mod a {' '    #[test]' '    /* kept */' '    fn twin() {' \
  '        let _ = 7;' '    }' '}' \
  'mod b {' '    #[test]' '    fn lower() {' '        let _ = 2;' '    }' \
  '    #[test]' '    fn twin() {' '        let _ = 3;' '    }' '}' > tests/wholeveil.rs
echo 'plain weak calm still spare lower twin' > src/lib.rs
commit 'feat(tests): one of two of a name under a veil, read whole'
git checkout -q -b whole-bare whole-veil
gone tests/wholeveil.rs '    /* kept */'
commit 'test(tests): bare the veiled one of a file read whole'
echo 'plain weak calm still spare lower twin more' > src/lib.rs
commit 'fix(src): hold more'
expect 0 whole-veil whole-bare "stood, changed, passes on main's code: twin" \
  "a test of a file read whole, the comment under its attribute taken off, is asked"
expect 0 whole-veil whole-bare "Tests that stood, changed: 1." \
  "and the test between the two of that name is not"
# In a file read whole a name held twice is asked only where a
# line of it changed.
# Main's copy: upper, `Tests that stood, changed: 1.`
git checkout -q -b twice-plain twinned
relaid tests/dup.rs '        let _ = 1;' '        let _ = 4;'
commit 'test(tests): ask less of the upper one'
echo 'plain weak calm still spare upper lower twin more' > src/lib.rs
commit 'fix(src): hold more'
expect 0 twinned twice-plain "Tests that stood, changed: 1." \
  "a name held twice in a file read whole is not asked for a change above it"
# In a file read whole a name only one side holds is no test that
# stood: one given another name there is a new test and no more.
expect 0 main over "Named by the plain reading alone: 0. Tests that stood, changed: 0." \
  "where one given another name in a file read whole is no test that stood"

# Main's code that doesn't build with the test as changed ends the
# run 2, as it does where a test is added: a test changed to name
# what only the fix adds is owed a stand-in in its `test` commit.
printf '#!%s\n' "${BASH}" > "${work}/unbuilt"
echo 'echo "error: could not compile the stand-in (lib test)"' >> "${work}/unbuilt"
chmod +x "${work}/unbuilt"
RED_FIRST_CARGO="${work}/unbuilt" expect 2 main words \
  "Can't judge: main's code with HEAD's tests doesn't compile" \
  "a test that stood, changed so main's code doesn't build, ends the run 2"

# So does a commit of another kind that can't be laid back over the
# commits after it, as it does where a test is added: here the
# `test` commit that changes the test rewrites the fix's own line.
git checkout -q -b stood-tangled main
echo 'plain weak calm still spare tangled' > src/lib.rs
commit 'fix(src): the fix'
relaid src/tests.rs '    let _ = 1;' '    let _ = 2;'
echo 'plain weak calm still spare tangled again' > src/lib.rs
commit 'test(src): ask more of one that stood and move the fix'
expect 2 main stood-tangled "doesn't revert cleanly" \
  "a fix the test commit after it rewrote can't be laid back for a test that stood"

# A commit that says it pins and adds no test is said on this road
# as it is where nothing is built.
git checkout -q -b stood-pin-said main
relaid src/tests.rs '    let _ = 1;' '    let _ = 2;'
commit 'test(src): pin what one that stood asks'
echo 'plain weak calm still spare more' > src/lib.rs
commit 'fix(src): more'
expect 0 main stood-pin-said "says it pins and adds no test this can name" \
  "a commit that says it pins and adds no test is said where a test that stood is built"
expect 0 main stood-pin-said "stood, changed, passes on main's code: still" \
  "beside the test that stood, run"

# A case that only changed file: a test cut from one file that
# arrives in another in the same words, every blank out, is no
# test added. It is said as moved and counted on the line a run
# ends on, and nothing is built for it.
git checkout -q -b from-here main
printf '%s\n' 'mod a {' '    #[test]' '    fn upper() {' '        let _ =' \
  '            vec![1, 2,];' '    }' \
  '    #[test]' '    fn twin() {' '        let _ = 7;' '    }' '}' > tests/from.rs
echo 'plain weak calm still spare upper twin' > src/lib.rs
commit 'feat(tests): two stand in one file'
# Moved by a `refactor` commit, its lines laid again as the margin
# lets them: joined, and a comma before what closes dropped.
git checkout -q -b to-there from-here
printf '%s\n' 'mod a {' '    #[test]' '    fn twin() {' '        let _ = 7;' '    }' '}' \
  > tests/from.rs
printf '%s\n' '#[test]' 'fn upper() {' '    let _ = vec![1, 2];' '}' > tests/to.rs
commit 'refactor(tests): move a case to a file of its own'
expect 0 from-here to-there "moved, the same words in another file: upper" \
  "a case a refactor commit moves to another file is said as moved"
expect 0 from-here to-there "HEAD adds no test over BASE" \
  "and it is no test added"
expect 0 from-here to-there "Cases that only changed file: 1." \
  "and it is counted"
# Asked less of as it moves, it is a test added, which passes on
# main's code and proves nothing.
git checkout -q -b to-less from-here
printf '%s\n' 'mod a {' '    #[test]' '    fn twin() {' '        let _ = 7;' '    }' '}' \
  > tests/from.rs
printf '%s\n' '#[test]' 'fn upper() {' '    let _ = vec![1];' '}' > tests/to.rs
commit 'refactor(tests): move a case and ask less of it'
judged from-here to-less "prove nothing of HEAD's change: upper" \
  "a case asked less of as it moves is a test added"
# The same in a commit that says it pins is refused by name: a pin
# is taken on its word that it passed before, and this one's words
# left another file as other words.
git checkout -q -b to-pinned from-here
printf '%s\n' 'mod a {' '    #[test]' '    fn twin() {' '        let _ = 7;' '    }' '}' \
  > tests/from.rs
printf '%s\n' '#[test]' 'fn upper() {' '    let _ = vec![1];' '}' > tests/to.rs
commit 'test(tests): pin a case moved and asked less of'
judged from-here to-pinned "arrive in another file in other words: upper" \
  "a pin that left another file in other words is refused"
# A commit that says it pins and moves a case in its own words
# moves it: no pin is counted.
git checkout -q -b to-kept from-here
printf '%s\n' 'mod a {' '    #[test]' '    fn twin() {' '        let _ = 7;' '    }' '}' \
  > tests/from.rs
printf '%s\n' '#[test]' 'fn upper() {' '    let _ = vec![1, 2];' '}' > tests/to.rs
commit 'test(tests): pin a case moved as it stood'
expect 0 from-here to-kept "Cases that only changed file: 1." \
  "a pin commit that moves a case in its own words moves it"
# A name that arrives twice, once as it left and once anew, is a test
# added: the reader can't say which of the two a run answers for.
git checkout -q -b to-twice from-here
printf '%s\n' 'mod a {' '    #[test]' '    fn twin() {' '        let _ = 7;' '    }' '}' \
  > tests/from.rs
printf '%s\n' '#[test]' 'fn upper() {' '    let _ = vec![1, 2];' '}' > tests/to.rs
printf '%s\n' '#[test]' 'fn upper() {' '    let _ = 3;' '}' > tests/too.rs
commit 'refactor(tests): move a case and lay one of its name'
judged from-here to-twice "prove nothing of HEAD's change: upper" \
  "a name that arrives once as it left and once anew is a test added"
# A case that arrives twice in its own words left once: one of the
# two is a copy, a test added.
git checkout -q -b to-copied from-here
printf '%s\n' 'mod a {' '    #[test]' '    fn twin() {' '        let _ = 7;' '    }' '}' \
  > tests/from.rs
printf '%s\n' '#[test]' 'fn upper() {' '    let _ = vec![1, 2];' '}' > tests/to.rs
printf '%s\n' 'mod c {' '    #[test]' '    fn upper() {' '        let _ = vec![1, 2];' '    }' '}' \
  > tests/too.rs
commit 'refactor(tests): move a case and lay a copy of it'
judged from-here to-copied "prove nothing of HEAD's change: upper" \
  "a name that arrives twice in its words and left once is a test added"
# A name the file it arrives in holds twice is read there as one,
# its tests' lines one after another: a pin so laid, one of the two
# asked less of, arrives in other words and is refused.
git checkout -q -b to-doubled from-here
printf '%s\n' 'mod a {' '    #[test]' '    fn twin() {' '        let _ = 7;' '    }' '}' \
  > tests/from.rs
printf '%s\n' 'mod b {' '    #[test]' '    fn upper() {' '        let _ = vec![1, 2];' '    }' '}' \
  'mod c {' '    #[test]' '    fn upper() {' '        let _ = vec![1];' '    }' '}' > tests/to.rs
commit 'test(tests): pin a case moved and laid twice'
judged from-here to-doubled "arrive in another file in other words: upper" \
  "a pin whose name the file it arrives in holds twice is refused"
# A file whose tests are read less surely, as one that ends inside
# a test, moves none: the case that arrives there is a test added.
git checkout -q -b to-astray from-here
printf '%s\n' 'mod a {' '    #[test]' '    fn twin() {' '        let _ = 7;' '    }' '}' \
  > tests/from.rs
printf '%s\n' '#[test]' 'fn upper() {' '    let _ = vec![1, 2];' '}' \
  '#[test]' 'fn calm() {' '    let _ = 3;' > tests/to.rs
commit 'refactor(tests): move a case to a file that ends in a test'
judged from-here to-astray "upper" \
  "a case that arrives in a file read less surely is a test added"
unsaid from-here to-astray "moved, the same words in another file" \
  "and is not said as moved"
# Both of two cases moved to one file, in another order, are moved.
git checkout -q -b to-both from-here
printf '%s\n' 'mod a {' '}' > tests/from.rs
printf '%s\n' '#[test]' 'fn twin() {' '    let _ = 7;' '}' \
  '#[test]' 'fn upper() {' '    let _ = vec![1, 2];' '}' > tests/to.rs
commit 'refactor(tests): move both cases to one file'
expect 0 from-here to-both "Cases that only changed file: 2." \
  "two cases moved to one file in another order are both moved"
unsaid from-here to-both "Tests that left" \
  "and neither is said to have left"
# A case that loses its attribute as it moves is no test where it
# arrives: it left, which is said and counted, and nothing is
# refused for it, as nothing is for a test cut whole. So is a test
# cut whole. One that only changed file is not said to have left.
git checkout -q -b to-bare from-here
printf '%s\n' 'mod a {' '    #[test]' '    fn twin() {' '        let _ = 7;' '    }' '}' \
  > tests/from.rs
printf '%s\n' 'fn upper() {' '    let _ = vec![1, 2];' '}' > tests/to.rs
commit 'refactor(tests): move a case and lose its attribute'
expect 0 from-here to-bare "left its file, and no file of the change takes it: upper" \
  "a case that loses its attribute as it moves is said to have left"
expect 0 from-here to-bare "Tests that left: 1." \
  "and it is counted"
unsaid from-here to-bare "Cases that only changed file" \
  "and it is no case moved"
unsaid from-here to-there "left its file" \
  "a case that only changed file is not said to have left"
# Two of one name that leave two files, one of them taken by a
# third in its words: one moved and one left.
git checkout -q -b from-two from-here
printf '%s\n' '#[test]' 'fn upper() {' '    let _ = vec![1, 2];' '}' > tests/also.rs
commit 'feat(tests): one more of a name stands'
git checkout -q -b to-one from-two
printf '%s\n' 'mod a {' '    #[test]' '    fn twin() {' '        let _ = 7;' '    }' '}' \
  > tests/from.rs
printf '%s\n' 'mod c {' '}' > tests/also.rs
printf '%s\n' '#[test]' 'fn upper() {' '    let _ = vec![1, 2];' '}' > tests/to.rs
commit 'refactor(tests): fold two of a name into one'
expect 0 from-two to-one "Cases that only changed file: 1. Tests that left: 1." \
  "of two of a name that leave, one taken in its words, one moved and one left"
# Two of one name that leave two files and arrive in two others,
# each in its words, are both moved: the name is added twice and
# arrives twice as it left.
git checkout -q -b to-two from-two
printf '%s\n' 'mod a {' '    #[test]' '    fn twin() {' '        let _ = 7;' '    }' '}' \
  > tests/from.rs
printf '%s\n' 'mod c {' '}' > tests/also.rs
printf '%s\n' '#[test]' 'fn upper() {' '    let _ = vec![1, 2];' '}' > tests/to.rs
printf '%s\n' 'mod e {' '    #[test]' '    fn upper() {' '        let _ = vec![1, 2];' '    }' '}' \
  > tests/too.rs
commit 'refactor(tests): move two of a name to two files'
expect 0 from-two to-two "Cases that only changed file: 1." \
  "two of a name that leave two files and arrive in two, in their words, are moved"
unsaid from-two to-two "Tests that left" \
  "and neither is said to have left"
# A comma before a brace that closes comes and goes as rustfmt lays a
# literal over lines or on one: a case that arrives so is moved.
git checkout -q -b from-braced main
printf '%s\n' 'mod a {' '    #[test]' '    fn upper() {' '        let _ = Pair {' \
  '            near: 1,' '            far: 2,' '        };' '    }' '}' > tests/from.rs
echo 'plain weak calm still spare upper twin' > src/lib.rs
commit 'feat(tests): one stands that lays a literal over lines'
git checkout -q -b to-braced from-braced
printf '%s\n' 'mod a {' '}' > tests/from.rs
printf '%s\n' '#[test]' 'fn upper() {' '    let _ = Pair { near: 1, far: 2 };' '}' > tests/to.rs
commit 'refactor(tests): move a case and lay its literal on a line'
expect 0 from-braced to-braced "Cases that only changed file: 1." \
  "a case whose literal lost the comma before its closing brace is moved"
# The attributes that stand straight over a test's own are its
# words too: one that says the test is not run, that it must
# panic, or that it is built only somewhere, laid there as the
# case moves, is another test asked. So is one over lines, and
# one with a comment or an empty line between it and the test's.
over() {
  local branch=$1 why=$2
  shift 2
  git checkout -q -b "${branch}" from-here
  printf '%s\n' 'mod a {' '    #[test]' '    fn twin() {' '        let _ = 7;' '    }' '}' \
    > tests/from.rs
  printf '%s\n' "$@" '#[test]' 'fn upper() {' '    let _ = vec![1, 2];' '}' > tests/to.rs
  commit 'refactor(tests): move a case under another attribute'
  judged from-here "${branch}" "prove nothing of HEAD's change: upper" "${why}"
  unsaid from-here "${branch}" "moved, the same words in another file" \
    "and it is not said as moved"
}
over to-ignored "a case that gains an ignore over its attribute as it moves is a test added" \
  '#[ignore]'
over to-panicking "a case that gains a should_panic over its attribute is a test added" \
  '#[should_panic]'
over to-built-nowhere "a case that gains a cfg over its attribute is a test added" \
  '#[cfg(any())]'
over to-built-over-lines "a case that gains an attribute laid over lines is a test added" \
  '#[cfg(' '    any()' ')]'
over to-ignored-apart "an attribute a comment and an empty line part from the test's is its too" \
  '#[ignore]' '// why' ''
# A `/* */` comment between such an attribute and the test's own parts
# neither, on a line, over lines, or opened on the attribute's line.
over to-ignored-veiled "an attribute a comment's line parts from the test's is its too" \
  '#[ignore]' '/* why */'
over to-ignored-veiled-long "so is one a comment over lines parts from it" \
  '#[ignore]' '/* why' '   it is not run */'
over to-ignored-opening "and one whose own line opens the comment" \
  '#[ignore] /* why' '   it is not run */'
# Nor does such a comment hide the attribute it stands before on
# the attribute's own line, whether it opens there or only shuts.
over to-ignored-behind "an attribute a comment stands before on its line is the test's too" \
  '/* why */ #[ignore]'
over to-ignored-shut "and one on the line where a comment over lines shuts" \
  '/* why' '   it is not run */ #[ignore]'
over to-ignored-shut-noted "and one a line comment follows on that line" \
  '/* why' '   it is not run */ #[ignore] // so'
# What shuts a comment after `//` on a line shuts none: the
# attribute before it is read, not what follows the mark.
over to-ignored-slashed "an attribute a line comment with a shutting mark follows is the test's" \
  '#[ignore] // why */'
# A line that opens with an attribute is read as one whatever
# follows it. Under a comment opened in ordinary code, which is
# not followed, that reads the case as a test added, never as moved.
over to-ignored-ending "and so is one a lone shutting mark follows" \
  '/* was' '#[ignore] */'
# Nor is an attribute's own line read from past a mark its string
# holds: its bracket stays open, and what stands over it is kept.
over to-ignored-strung "an attribute over one whose string over lines holds a mark is the test's" \
  '#[ignore]' '#[doc = "the mark */ shuts' ' a comment"]'
over to-ignored-strung-under "and so is one over an attribute whose later line holds the mark" \
  '#[ignore]' '#[doc = "a' ' [ */ ]' ' b"]'
# What the first reading of attributes kept over a test is the
# test's still, however its lines read less their strings: a mark
# quoted in a comment between, a comment that a string's line in
# ordinary code seems to open, and quotes that pair one off under
# a string over lines each hid the attribute above.
over to-ignored-quoted "an attribute over a comment that quotes an opening mark is the test's" \
  '#[ignore]' '/* why "/*" so */ */'
over to-ignored-seeming "and one under a string whose line seems to open a comment" \
  'const NOTE: &str = "the mark' '   */ #[x] /* is kept";' '#[ignore] // why */ so'
over to-ignored-paired "and one over an attribute whose strings pair one off" \
  '#[ignore]' '#[cfg_attr(any(), note("a' ' b", ["c"],' ' "d"))]'
# An attribute runs as far as its own brackets do: one a string or
# a comment of its lines holds ends none, so what is laid under it
# is the attribute's still.
over to-ignored-bracketed "an attribute whose string holds a bracket is the test's whole" \
  '#[cfg_attr(' '    all(),' '    ignore = "waits on the slow room]"' ')]'
over to-ignored-noted "and one whose comment holds a bracket" \
  '#[cfg_attr(' '    all(), // always ]' '    ignore' ')]'
# Brackets one attribute shuts too many of open none for the next.
over to-built-after-shut "an attribute under one that shut a bracket too many is the test's" \
  '#[doc = "a' ' ]]"]' 'fn helper() {}' '#[cfg(' '    any()' ')]'
# The same in a pin commit is refused by name.
git checkout -q -b to-ignored-pin from-here
printf '%s\n' 'mod a {' '    #[test]' '    fn twin() {' '        let _ = 7;' '    }' '}' \
  > tests/from.rs
printf '%s\n' '#[ignore]' '#[test]' 'fn upper() {' '    let _ = vec![1, 2];' '}' > tests/to.rs
commit 'test(tests): pin a case moved and no longer run'
judged from-here to-ignored-pin "arrive in another file in other words: upper" \
  "a pin that gains an ignore over its attribute as it moves is refused"
# An attribute that stood over the test's own and moves with it
# is the same words; one over an item between, as a `mod` line,
# is no word of the test.
git checkout -q -b from-over main
printf '%s\n' 'mod a {' '    #[ignore]' '    #[test]' '    fn upper() {' \
  '        let _ = vec![1, 2];' '    }' '}' > tests/from.rs
echo 'plain weak calm still spare upper twin' > src/lib.rs
commit 'feat(tests): one stands that is not run'
git checkout -q -b to-over from-over
printf '%s\n' 'mod a {' '}' > tests/from.rs
printf '%s\n' '#[cfg(test)]' 'mod b {' '    #[ignore]' '    #[test]' '    fn upper() {' \
  '        let _ = vec![1, 2];' '    }' '}' > tests/to.rs
commit 'refactor(tests): move a case that is not run'
expect 0 from-over to-over "Cases that only changed file: 1." \
  "a case that moves with the attribute that stood over its own is moved"
# So is one that stood under a comment and moves with both.
git checkout -q -b from-veiled main
printf '%s\n' 'mod a {' '    #[ignore]' '    /* why */' '    #[test]' '    fn upper() {' \
  '        let _ = vec![1, 2];' '    }' '}' > tests/from.rs
echo 'plain weak calm still spare upper twin' > src/lib.rs
commit 'feat(tests): one stands that says why it is not run'
git checkout -q -b to-veiled from-veiled
printf '%s\n' 'mod a {' '}' > tests/from.rs
printf '%s\n' '#[ignore]' '/* why */' '#[test]' 'fn upper() {' '    let _ = vec![1, 2];' '}' \
  > tests/to.rs
commit 'refactor(tests): move a case that says why it is not run'
expect 0 from-veiled to-veiled "Cases that only changed file: 1." \
  "a case that moves with its attribute and the comment under it is moved"
# An attribute over one test is no word of the test that follows
# it with no line between.
git checkout -q -b from-under main
printf '%s\n' 'mod a {' '    #[ignore]' '    #[test]' '    fn twin() {' '        let _ = 7;' \
  '    }' '    #[test]' '    fn upper() {' '        let _ = vec![1, 2];' '    }' '}' \
  > tests/from.rs
echo 'plain weak calm still spare upper twin' > src/lib.rs
commit 'feat(tests): one stands under one that is not run'
git checkout -q -b to-under from-under
printf '%s\n' 'mod a {' '    #[ignore]' '    #[test]' '    fn twin() {' '        let _ = 7;' \
  '    }' '}' > tests/from.rs
printf '%s\n' '#[test]' 'fn upper() {' '    let _ = vec![1, 2];' '}' > tests/to.rs
commit 'refactor(tests): move the case under one that is not run'
expect 0 from-under to-under "Cases that only changed file: 1." \
  "an attribute over the test before it is no word of a case that moves"
# Where the two readings of attributes part, a case is in the same words
# only where each says so, whichever side they part on. `parted NAME WHY
# LINES... -- LINES...` lays the first lines over the test BASE holds
# and the others over it where HEAD moves it.
parted() {
  local name=$1 why=$2 was=()
  shift 2
  while [[ $1 != -- ]]; do
    was+=("$1")
    shift
  done
  shift
  git checkout -q -b "from-${name}" main
  printf '%s\n' "${was[@]}" '#[test]' 'fn upper() {' '    let _ = vec![1, 2];' '}' \
    > tests/from.rs
  echo 'plain weak calm still spare upper twin' > src/lib.rs
  commit 'feat(tests): one stands under lines read two ways'
  git checkout -q -b "to-${name}" "from-${name}"
  printf '%s\n' 'mod a {' '}' > tests/from.rs
  printf '%s\n' "$@" '#[test]' 'fn upper() {' '    let _ = vec![1, 2];' '}' > tests/to.rs
  commit 'refactor(tests): move a case under other lines'
  judged "from-${name}" "to-${name}" "prove nothing of HEAD's change: upper" "${why}"
  unsaid "from-${name}" "to-${name}" "moved, the same words in another file" \
    "and it is not said as moved"
}
# On BASE's side: an `#[ignore]` that stood in a comment there, which
# the first reading took for the test's, is no word BASE's test held, so
# a case that gains the true one as it moves is a test added.
parted seemed "a case that gains what only seemed its attribute on BASE is a test added" \
  '/* a */ #[allow(unused)] /* was' '#[ignore] // */ use std::fmt;' \
  -- '#[ignore] // */ use std::fmt;'
# On the head's side, each way round: an attribute one reading
# alone keeps over the one both keep is a word the case gained.
parted first-more "a case that gains an attribute the first reading alone keeps is a test added" \
  '#[ignore]' -- '#[should_panic]' '/* why "/*" so */ */' '#[ignore]'
parted newer-more "and so is one that gains an attribute this reading alone keeps" \
  '#[ignore]' -- '/* why */ #[should_panic]' '#[ignore]'
# Each reading's words are a test's whole words by themselves: a quote
# the first reading's run leaves open pairs with none of the other's, so
# a string this reading alone keeps is read as one, blanks and all.
parted quoted "a case whose string changed under a quote the first reading left open is a test added" \
  '/* why */ #[should_panic(expected = "no such cell")]' $'#[allow(unused)] // " \\' \
  -- '/* why */ #[should_panic(expected = "nosuchcell")]' $'#[allow(unused)] // " \\'
# The same where the test stands: one that loses the comment that
# held its seeming attribute, and so is no longer run, is named.
git checkout -q -b seemed-here main
printf '%s\n' '/* a */ #[allow(unused)] /* was' '#[ignore] // */ use std::fmt;' '#[test]' \
  'fn upper() {' '    let _ = 1;' '}' > tests/seemed.rs
echo 'plain weak calm still spare upper twin' > src/lib.rs
commit 'feat(tests): one under a comment that seems its attribute'
git checkout -q -b seemed-bared seemed-here
printf '%s\n' '#[ignore] // */ use std::fmt;' '#[test]' 'fn upper() {' '    let _ = 1;' '}' \
  > tests/seemed.rs
commit 'test(tests): bare what seemed the attribute of one'
echo 'plain weak calm still spare upper twin more' > src/lib.rs
commit 'fix(src): hold more'
expect 0 seemed-here seemed-bared "Tests that stood, changed: 1." \
  "a test that stood and gains what only seemed its attribute is named"
# Lines the two readings part on are no bar by themselves: a case
# that keeps them as it moves is moved, and a test that stands
# under them while another of its file changes is not named.
git checkout -q -b from-alike main
printf '%s\n' '/* why */ #[should_panic]' '#[ignore]' '#[test]' 'fn upper() {' \
  '    let _ = vec![1, 2];' '}' > tests/from.rs
echo 'plain weak calm still spare upper twin' > src/lib.rs
commit 'feat(tests): one stands under lines read two ways'
git checkout -q -b to-alike from-alike
printf '%s\n' 'mod a {' '}' > tests/from.rs
printf '%s\n' '/* why */ #[should_panic]' '#[ignore]' '#[test]' 'fn upper() {' \
  '    let _ = vec![1, 2];' '}' > tests/to.rs
commit 'refactor(tests): move the case with the lines over it'
expect 0 from-alike to-alike "Cases that only changed file: 1." \
  "a case that keeps the lines the two readings part on is moved"
git checkout -q -b alike-here main
printf '%s\n' '/* why */ #[should_panic]' '#[ignore]' '#[test]' 'fn upper() {' \
  '    let _ = 1;' '}' '#[test]' 'fn twin() {' '    let _ = 7;' '}' > tests/alike.rs
echo 'plain weak calm still spare upper twin' > src/lib.rs
commit 'feat(tests): two, the upper under lines read two ways'
git checkout -q -b alike-twin alike-here
relaid tests/alike.rs '    let _ = 7;' '    let _ = 8;'
commit 'test(tests): ask more of the twin'
echo 'plain weak calm still spare upper twin more' > src/lib.rs
commit 'fix(src): hold more'
expect 0 alike-here alike-twin "Tests that stood, changed: 1." \
  "a test that stands under lines the two readings part on is not named for them"
# Where a test stands each keeping is asked too: one that gains
# an attribute the first reading alone keeps is named.
git checkout -q -b first-here main
printf '%s\n' '#[ignore]' '#[test]' 'fn upper() {' '    let _ = 1;' '}' > tests/first.rs
echo 'plain weak calm still spare upper twin' > src/lib.rs
commit 'feat(tests): one that is not run'
git checkout -q -b first-more-here first-here
printf '%s\n' '#[should_panic]' '/* why "/*" so */ */' '#[ignore]' '#[test]' 'fn upper() {' \
  '    let _ = 1;' '}' > tests/first.rs
commit 'test(tests): ask the one to panic'
echo 'plain weak calm still spare upper twin more' > src/lib.rs
commit 'fix(src): hold more'
expect 0 first-here first-more-here "Tests that stood, changed: 1." \
  "a test that stood and gains an attribute the first reading alone keeps is named"
# A bracket the first reading left open over one test is shut at that
# test's attribute: no line under the test is a word of the next.
git checkout -q -b from-open-over main
printf '%s\n' '#[doc = "a ["]' '#[test]' 'fn twin() {' '    let _ = 7;' '}' 'fn helper() {}' \
  '#[test]' 'fn upper() {' '    let _ = vec![1, 2];' '}' > tests/from.rs
echo 'plain weak calm still spare upper twin' > src/lib.rs
commit 'feat(tests): one stands under one whose string opens a bracket'
git checkout -q -b to-open-over from-open-over
printf '%s\n' '#[doc = "a ["]' '#[test]' 'fn twin() {' '    let _ = 7;' '}' 'fn helper() {}' \
  > tests/from.rs
printf '%s\n' '#[test]' 'fn upper() {' '    let _ = vec![1, 2];' '}' > tests/to.rs
commit 'refactor(tests): move the case under the bracket'
expect 0 from-open-over to-open-over "Cases that only changed file: 1." \
  "a bracket the first reading left open over one test takes in no line of the next"
# What one file leaves open over its last item is no word of the
# next file's first test, whether that test opens its file or
# stands under a line of it.
after_open() {
  local branch=$1 why=$2
  shift 2
  git checkout -q -b "${branch}" from-here
  printf '%s\n' 'mod a {' '    #[test]' '    fn twin() {' '        let _ = 7;' '    }' '}' \
    '#[doc = "an open [' ' bracket"]' 'fn helper() {}' > tests/from.rs
  printf '%s\n' "$@" '#[test]' 'fn upper() {' '    let _ = vec![1, 2];' '}' > tests/to.rs
  commit 'refactor(tests): move a case from a file that ends open'
  expect 0 from-here "${branch}" "Cases that only changed file: 1." "${why}"
}
after_open to-after-open "what a file leaves over its last item is none of the next file's test"
after_open to-under-open "and a bracket it leaves open takes in no line of the next" \
  'use std::fmt;'
# What follows `//` on a line is its comment's, a shutting mark
# and an attribute's letters among it: none of it is over a test.
after_open to-under-slashed "an attribute's letters in a line comment are none over a test" \
  'const ONE: u8 = 1; // was */ #[ignore]'
# Where a line holds `//` its end is a word of the test: what
# follows a comment on its line is the comment's, so a line of the
# test joined onto one as the case moves is a line the test lost.
# A case that keeps each such line's end moved.
git checkout -q -b from-why main
printf '%s\n' 'mod a {' '    #[test]' '    fn upper() {' '        let it = 1; // why' \
  '        assert!(it > 0);' '    }' '}' > tests/from.rs
echo 'plain weak calm still spare upper twin' > src/lib.rs
commit 'feat(tests): one stands that says why on a line'
git checkout -q -b to-joined from-why
printf '%s\n' 'mod a {' '}' > tests/from.rs
printf '%s\n' '#[test]' 'fn upper() {' '    let it = 1; // why assert!(it > 0);' '}' \
  > tests/to.rs
commit 'refactor(tests): move a case and join a line to a comment'
judged from-why to-joined "prove nothing of HEAD's change: upper" \
  "a case whose line was joined onto a comment's as it moved is a test added"
unsaid from-why to-joined "moved, the same words in another file" \
  "and it is not said as moved"
git checkout -q -b to-why from-why
printf '%s\n' 'mod a {' '}' > tests/from.rs
printf '%s\n' '#[test]' 'fn upper() {' '    let it = 1; // why' '    assert!(it > 0);' '}' \
  > tests/to.rs
commit 'refactor(tests): move a case that says why on a line'
expect 0 from-why to-why "Cases that only changed file: 1." \
  "a case that keeps the end of its comment's line as it moves is moved"
# A case moved out of a module to the top of another file, `held` there
# and `laid` here, under `#[test]` or the lines given in its place:
# `across` wants another test read, `along` the same.
moves() {
  local branch=$1 held=$2 laid=$3
  git checkout -q -b "from-${branch}" main
  printf '%s\n' 'mod a {' "${4:-    #[test]}" '    fn upper() {' "${held}" '    }' '}' > tests/from.rs
  echo 'plain weak calm still spare upper twin' > src/lib.rs
  commit 'feat(tests): one stands'
  git checkout -q -b "to-${branch}" "from-${branch}"
  printf '%s\n' 'mod a {' '}' > tests/from.rs
  printf '%s\n' "${5:-#[test]}" 'fn upper() {' "${laid}" '}' > tests/to.rs
  commit 'refactor(tests): move a case and lay it again'
}
across() {
  moves "${1}" "${2}" "${3}" "${5:-}" "${6:-}"
  judged "from-${1}" "to-${1}" "prove nothing of HEAD's change: upper" "${4}"
  unsaid "from-${1}" "to-${1}" "moved, the same words in another file" "and it is not said as moved"
}
along() {
  moves "${1}" "${2}" "${3}"
  expect 0 "from-${1}" "to-${1}" "Cases that only changed file: 1." "${4}"
}
# The byte a kept line end is told as is one a file can hold, and so are
# the two a string's line end and its tab are told as: a file that holds
# one is read less surely and moves none, so a line joined onto a
# comment across the first reads as no line's end, and a string that
# holds one of the others as no string that held the end or the tab.
across ended $'        let it = 1; // why\n        assert!(it > 0); // sure' \
  $'    let it = 1; // why\036assert!(it > 0); // sure' \
  "a line joined onto a comment across the byte a line end is told as is lost"
across tabbed $'        let it = "a\tb";' $'    let it = "a\035b";' \
  "a string whose tab became the byte a tab is told as is another string"
across strung $'        let it = "a \\\nb";' $'    let it = "a \\\034b";' \
  "a string whose line end became the byte one is told as is another string"
# A test's words are read as Rust reads them: a string, a raw string, a
# character and a comment each found as Rust finds it, a carried string
# told by its value, and code by its tokens. Each case says which.
across unspaced $'        assert_eq!(\n            said(), "no such cell",\n        );' \
  '    assert_eq!(said(), "no suchcell");' "a string that lost a blank as it moved is another string"
along spaced $'        assert_eq!(\n            said(), "no such cell",\n        );' \
  '    assert_eq!(said(), "no such cell");' "a string that kept its blanks, its line laid again, moved"
along carried $'        let it = "no such \\\n            cell";' $'    let it = "no such \\\n      cell";' \
  "a carried string set in less as it moves is the same string"
along wrapped $'        let it = "a \\\n\t\tb \\\n\t\tc";' $'    let it = "a b \\\n      c";' \
  "a string carried over three lines under tabs, wrapped anew, is the same string"
along marked $'        let it = "//a \\\n            b";' $'    let it = "//a \\\n      b";' \
  "a carried string that holds the comment's mark, set in less, is the same string"
across uncarried $'        let it = "no such \\\n            cell";' $'    let it = "no such\\\n      cell";' \
  "a carried string that lost the blank before its backslash is another string"
across unbacked $'        let it = "a\\\n            b";' $'    let it = "a\n      b";' \
  "a string that lost the backslash that carried it as it moved is another string"
across unended $'        let it = "a\\\n            n";' $'    let it = "a\\n";' \
  "a carried string whose line end is lost and whose backslash stays is another string"
across fed $'        let it = "a \\\n\fb";' $'    let it = "a \\\nb";' \
  "a carried string that lost the form feed under its backslash is another string"
across rawed $'        let it = r"a \\\n            b";' $'    let it = r"a \\\n      b";' \
  "a raw string that is set in less under its backslash is another string"
across hashed $'        let it = r#"a \\\n            b"#;' $'    let it = r#"a \\\n      b"#;' \
  "a raw string under a hash that is set in less under its backslash is another string"
across cornered $'        let it = r#"a" "b \\\n            c"#;' $'    let it = r#"a" "b \\\n      c"#;' \
  "a raw string that holds a quote, set in less under a later backslash, is another string"
across unshut $'        let it = m!(r#"a \\\n            b");' $'    let it = m!(r#"a \\\n      b");' \
  "the string under a raw opening nothing shuts, set in less, is another string"
across parted $'        let it = m!(r"a \\\nb");' $'    let it = m!(r "a \\\n      b");' \
  "a carried string that blanks part from an r is not the raw string it would be without them"
across blanked $'        let it = "user\n".contains("z");' $'    let it = "user ".contains("z");' \
  "a string whose line end became a blank as it moved is another string"
across lined $'        let it = "a\n\n// b\nc";' $'    let it = "a\nc";' \
  "a string that lost its empty line and its line that opens with the comment's mark is another"
across armed '        let it = 1;' '    let it = 1;' "an attribute's string that lost its empty line is another" \
  $'    #[test]\n    #[should_panic(expected = "a\n\nb")]' $'#[test]\n#[should_panic(expected = "a\nb")]'
across led '        let it = 1;' '    let it = 1;' "a string over the test attribute that lost its empty line is another" \
  $'    #[cfg_attr(a, doc = "a\n\nb")]\n    #[test]' $'#[cfg_attr(a, doc = "a\nb")]\n#[test]'
along aligned '        let it = m!(r#"a"b"#,   x, "c");' '    let it = m!(r#"a"b"#, x, "c");' \
  "code after a raw string that holds a quote is code, its blanks laid again"
along chared $'        let it = [\'"\',   1, \'"\'];' $'    let it = [\'"\', 1, \'"\'];' \
  "code between two characters that hold a quote is code, its blanks laid again"
across worded '        let it = a as u8;' '    let it = aas u8;' "a blank between two names is the test's own"
across signed '        let it = 1 - -1;' '    let it = 1 --1;' "a blank between two marks is the test's own"
across prefixed '        let it = m!(b "a");' '    let it = m!(b"a");' \
  "a blank between a name and a string is the test's own"
across suffixed '        let it = m!("a" b);' '    let it = m!("a"b);' \
  "a blank between a string and a name is the test's own"
across hatched '        let it = m!(r #a);' '    let it = m!(r#a);' "a blank between an r and its hash is the test's own"
across unquoted $'        let it = "\\\n\\";' $'    let it = "\\\\\\\n";' \
  "a quote nothing shuts is not the string its words would make"
along tailed $'        let it = m!("a"r"b \\\n            c");' $'    let it = m!("a"r"b \\\n      c");' \
  "a string after a name that ends a string is no raw one, and set in less is the same string"
along noted '        let it = (/* /* */ " */ 1,   2 /* " */);' '    let it = (/* /* */ " */ 1, 2 /* " */);' \
  "code between two comments that hold a quote, one holding a comment, is code, its blanks laid again"
# A name is moved as often as it arrives in its own words, and no
# oftener: one more test of that name, added in a file that held
# the name already and so tells nothing of it, is a test added.
git checkout -q -b from-held from-here
printf '%s\n' 'mod c {' '    #[test]' '    fn upper() {' '        let _ = 5;' '    }' '}' \
  > tests/too.rs
commit 'feat(tests): one more of a name stands in a third file'
git checkout -q -b to-held from-held
printf '%s\n' 'mod a {' '    #[test]' '    fn twin() {' '        let _ = 7;' '    }' '}' \
  > tests/from.rs
printf '%s\n' '#[test]' 'fn upper() {' '    let _ = vec![1, 2];' '}' > tests/to.rs
printf '%s\n' 'mod c {' '    #[test]' '    fn upper() {' '        let _ = 5;' '    }' '}' \
  'mod d {' '    #[test]' '    fn upper() {' '        let _ = 3;' '    }' '}' > tests/too.rs
commit 'refactor(tests): move a case and lay one of its name by one'
judged from-held to-held "prove nothing of HEAD's change: upper" \
  "a name added once more than it arrives in its own words is a test added"
unsaid from-held to-held "moved, the same words in another file" \
  "and it is not said as moved"
# Laid over a test that stands, in its own file, such an attribute
# changes it: it is named as one that stood, changed.
git checkout -q -b stood-ignored main
relaid src/tests.rs '// between' $'// between\n#[ignore]'
commit 'test(src): run one that stood no more'
expect 0 main stood-ignored "stood, changed, not run here: still" \
  "a test that stood and gains an ignore over its attribute is named"
git checkout -q -b stood-ignored-slashed main
relaid src/tests.rs '// between' $'// between\n#[ignore] // why */'
commit 'test(src): run one that stood no more, and say why'
expect 0 main stood-ignored-slashed "stood, changed, not run here: still" \
  "and so is one whose ignore a line comment with a shutting mark follows"

# Where nothing is built none is run, and each is said all the same:
# a head of `test` commits alone that adds no test, whose tree the
# suite at HEAD runs; one that holds a merge, which is judged by no
# run; and a change of pins alone.
git checkout -q -b stood-lone main
relaid src/tests.rs '    let _ = 1;' '    let _ = 2;'
commit 'test(src): ask more of one that stood'
rm -f "${work}/built-for"
BUILT_FOR="${work}/built-for" CARGO_TARGET_DIR="${work}/shared" \
  expect 0 main stood-lone "stood, changed, not run here: still" \
  "a test that stood is said where a head of test commits alone adds no test"
if [[ -e ${work}/built-for ]]; then
  echo "FAIL nothing is built for a head of test commits alone that adds no test" >&2
  failed=1
fi
stood_end="so there's nothing to judge. Named by the plain reading alone: 0."
expect 0 main stood-lone "${stood_end} Tests that stood, changed: 1." \
  "and counted in the line that says nothing is judged"
unsaid main stood-lone "On main's code" "with no word of main's code, where none was built"
git checkout -q -b stood-aside main
echo 'aside' > src/aside.txt
commit 'docs(src): a word aside'
git checkout -q -b stood-merged words
git merge -q --no-ff -m 'Merge a word aside' stood-aside
expect 0 main stood-merged "stood, changed, not run here: still" \
  "a test that stood is said, and nothing built, where the head holds a merge"
unsaid main stood-merged "Can't judge" "and the merge is refused by no run"
git checkout -q -b stood-pinned main
relaid src/tests.rs '    let _ = 1;' '    let _ = 2;'
printf '%s\n' '#[test]' 'fn spare() {}' >> src/tests.rs
commit 'test(src): pin that it is spare'
expect 0 main stood-pinned "stood, changed, not run here: still" \
  "a test that stood is said where a change of pins alone is built no second time"
expect 0 main stood-pinned \
  "a second time. Named by the plain reading alone: 0. Tests that stood, changed: 1." \
  "and counted in the line that says nothing is judged"

# A line of comment or an empty one changed in a test that stood
# changes no line of it, and a head that changes none says none.
git checkout -q -b stood-noted main
relaid src/tests.rs '    let _ = 1;' $'    // why it is asked\n\n    let _ = 1;'
printf '%s\n' '#[test]' 'fn holds() {}' >> src/tests.rs
commit 'test(src): hold it and say why of one that stood'
echo 'plain weak calm still spare holds' > src/lib.rs
commit 'fix(src): make it hold'
unsaid main stood-noted "stood, changed, " \
  "a comment and an empty line added to a test that stood change none of its lines"
expect 0 main stood-noted "Named by the plain reading alone: 0. Tests that stood, changed: 0." \
  "and the line the run ends on counts none"

# Nor is one a `test` commit changed and a later one laid back as
# BASE held it: the head leaves it as it stood.
git checkout -q -b stood-back main
relaid src/tests.rs '    let _ = 1;' '    let _ = 2;'
printf '%s\n' '#[test]' 'fn holds() {}' >> src/tests.rs
commit 'test(src): hold it and ask more of one that stood'
relaid src/tests.rs '    let _ = 2;' '    let _ = 1;'
commit 'test(src): ask of the one that stood what it asked'
echo 'plain weak calm still spare holds' > src/lib.rs
commit 'fix(src): make it hold'
unsaid main stood-back "stood, changed, " \
  "a test that stood, changed and laid back as it stood, is no test changed"
stood_end="1 red first, 0 pins that passed before. Named by the plain reading alone: 0."
expect 0 main stood-back "${stood_end} Tests that stood, changed: 0." \
  "and the line the run ends on counts none"

# And a head that is its base adds no test, as it always did.
expect 0 main main "HEAD adds no test over BASE" "a head that is its base takes nothing back"

if ((failed)); then
  exit 1
fi
echo "red-first-names-test: every case held"
