#!/usr/bin/env bash
# The red-first check's cases, each a branch off one main in a repository
# made here: a test that fails on main's code passes the check, one that
# passes there fails it, and a change it can't judge (a base not its own,
# an attribute over no function, a merge, a commit that won't revert, a
# tree that won't compile, a test ignored or never named) fails it saying
# why. A test that pins what already held, in a `test` commit of its own
# that says so and touches tests alone, is run there too and must pass:
# it is counted apart, and one that fails, never ran, or was changed
# after the commit that pins it is no pin. A change of pins alone,
# every commit a `test` commit touching tests alone, is built no
# second time, and says it judged nothing. A
# stand-in cargo passes a test only where src/lib.rs names
# it, and reads the code as it stands in the tree it's run in. A build
# folder the caller shares with other trees is never the one main's
# code is built into: it is laid and built in a place kept under that
# folder, the same for every tree that asks, held by one run at a time
# through a stand-in flock, and only the targets that hold the tests
# added are built. A test that went with a commit reverted is built
# nowhere, and the ends that left a writer no next step say one.
#
# Long because each way a pin's commit could carry code, and each way
# a file of Rust misleads a reader of its lines, is a branch of its
# own here.
#
#   red-first-test.sh RED_FIRST
set -euo pipefail

usage="red-first-test.sh RED_FIRST"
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
# hook, is set aside before the repository below is made: with it
# held, each commit and checkout here would be made in the
# repository the shell names.
git_own=$(git rev-parse --local-env-vars)
while IFS= read -r git_name; do
  [[ -z ${git_name} ]] || unset "${git_name}"
done <<< "${git_own}"
unset git_own git_name
unset CARGO_TARGET_DIR RUSTC_WORKSPACE_WRAPPER RED_FIRST_THREADS CARGO_BUILD_JOBS CARGO_TERM_COLOR
failed=0

# As cargo says a run: each filter after `--` a test, `ok` where the code
# names it, else FAILED, beside a longer test the same filter matches that
# always passes; where `BUILT_INTO` names a file it writes the build
# folder it was given there, where `LAID_AT` does the folder it ran in,
# and where `BUILT_FOR` does the targets it was asked, a line for each
# run, `every target` for none; it says it compiled the tree it ran in,
# as cargo does of a tree it builds, unless `BUILT_BEFORE` is set;
# where `BUILT_AS` names a file it writes how each run was asked to
# build: the debug lines and the units, and the program the compiler
# is run through with that program's last line; a file `breaks` has
# its compiler break wherever it is run through such a program, and
# a file `refuses` has it refused there before anything is built, as
# one that takes no threads is, and a file `falls` has it die there
# by a signal, as cargo says that; a file `broken-in` stops it compiling
# wherever the target it names is among those built; a
# file `aborts` has its tests die by a signal, as cargo says that;
# asked for colour, it says in colour that it compiled; a
# file `silent` has it run no test, and a test listed in `elsewhere` is
# named only where every target is built;
# a file `broken` stops it compiling, a test listed in
# `ignored` is said ignored, one in `unbuilt` goes unnamed, and one in
# `panicking` is said as a `#[should_panic]` test, and one in `twin` has a
# passing namesake in another module. A test that fails is said to
# have panicked as libtest says it: after every result, under
# `failures:`, its name over the panic and thirteen lines more, or
# as many as a file `steps` says, or the panic alone where `brief`
# lists it, with thirteen said before the panic where `chatty` does,
# an `Error:` for the panic where `erring` does, and where `located`
# does the panic as a newer libtest says it, over two lines, and a
# second one at the end; then the failed are named again
# under a second `failures:`. It runs under the shell running this,
# as a build's sandbox has no /usr/bin/env.
printf '#!%s\n' "${BASH}" > "${work}/cargo"
cat >> "${work}/cargo" << 'EOF'
if [[ -n ${BUILT_INTO:-} ]]; then
  echo "${CARGO_TARGET_DIR:-none}" > "${BUILT_INTO}"
fi
if [[ -n ${BUILT_AS:-} ]]; then
  through=${RUSTC_WORKSPACE_WRAPPER:-none}
  [[ ! -r ${through} ]] || through+=": $(tail -n 1 "${through}")"
  echo "debug=${CARGO_PROFILE_DEV_DEBUG:-unset} units=${CARGO_PROFILE_DEV_CODEGEN_UNITS:-unset}" \
    "through=${through}" >> "${BUILT_AS}"
fi
if [[ -e refuses && -n ${RUSTC_WORKSPACE_WRAPPER:-} ]]; then
  echo 'error: failed to run `rustc` to learn about target-specific information'
  echo
  echo 'Caused by:'
  echo "  process didn't exit successfully: \`${RUSTC_WORKSPACE_WRAPPER} rustc - --crate-name ___\` (exit status: 1)"
  echo '  --- stderr'
  echo '  error: unknown unstable option: `threads`'
  exit 101
fi
if [[ -e broken ]]; then
  echo 'error[E0425]: cannot find value `gone` in this scope'
  echo 'error: could not compile `mycelium` (lib test) due to 1 previous error'
  exit 101
fi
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
if [[ -n ${LAID_AT:-} ]]; then
  pwd -P > "${LAID_AT}"
fi
if [[ -e broken-in ]] && [[ -z ${targets} || ${targets} == *"$(< broken-in)"* ]]; then
  echo 'error[E0425]: cannot find value `gone` in this scope'
  echo 'error: could not compile `mycelium` (test "old") due to 1 previous error'
  exit 101
fi
if [[ -e falls && -n ${RUSTC_WORKSPACE_WRAPPER:-} ]]; then
  echo 'error: could not compile `stand-in` (lib test)'
  echo
  echo 'Caused by:'
  echo "  process didn't exit successfully: \`${RUSTC_WORKSPACE_WRAPPER} rustc --crate-name stand_in\` (signal: 11, SIGSEGV: invalid memory reference)"
  exit 101
fi
if [[ -e breaks && -n ${RUSTC_WORKSPACE_WRAPPER:-} ]]; then
  echo 'error: internal compiler error: a thread of the compiler fell'
  echo 'error: could not compile `stand-in` (lib test)'
  exit 101
fi
if [[ -z ${BUILT_BEFORE:-} ]]; then
  if [[ ${CARGO_TERM_COLOR:-} == always ]]; then
    printf '\033[1m\033[32m   Compiling\033[0m stand-in v0.1.0 (%s)\n' "$(pwd -P)"
  else
    echo "   Compiling stand-in v0.1.0 ($(pwd -P))"
  fi
fi
if [[ -e aborts ]]; then
  echo 'error: test failed, to rerun pass `--lib`'
  echo
  echo 'Caused by:'
  echo "  process didn't exit successfully: \`$(pwd -P)/deps/stand_in-0123\` (signal: 6, SIGABRT: process abort signal)"
  exit 101
fi
if [[ -e silent ]]; then
  echo "test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 1 filtered out"
  exit 0
fi
code=0
blocks=""
again=""
for name in "$@"; do
  if [[ -n ${targets} && -e elsewhere ]] && grep -qx "${name}" elsewhere; then
    continue
  fi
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
    blocks+="---- ${said%% *} stdout ----"$'\n'
    if [[ -e chatty ]] && grep -qx "${name}" chatty; then
      for step in 1 2 3 4 5 6 7 8 9 10 11 12 13; do
        blocks+="  said ${step}"$'\n'
      done
    fi
    again_at=""
    if [[ -e erring ]] && grep -qx "${name}" erring; then
      blocks+="Error: it held nothing here"$'\n'
    elif [[ -e located ]] && grep -qx "${name}" located; then
      blocks+="thread '${said%% *}' panicked at src/tests.rs:1:1:"$'\n'
      blocks+="it held nothing here"$'\n'
      again_at="thread '${said%% *}' panicked at src/tests.rs:2:2:"$'\n'"again as it fell"$'\n'
    else
      blocks+="thread '${said%% *}' panicked: it held nothing here"$'\n'
    fi
    if [[ ! -e brief ]] || ! grep -qx "${name}" brief; then
      steps=13
      [[ ! -e steps ]] || steps=$(< steps)
      for ((step = 1; step <= steps; step++)); do
        blocks+="  at step ${step}"$'\n'
      done
    fi
    blocks+=${again_at}
    blocks+=$'\n'
    again+="    ${said%% *}"$'\n'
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

# As flock says whether it holds the file a shell has open: it does,
# but for as many of the next asks as the file `held` beside it counts,
# each of which finds another run holding the place asked for.
printf '#!%s\n' "${BASH}" > "${work}/flock"
cat >> "${work}/flock" << 'EOF'
beside=${0%/*}
left=0
[[ ! -e ${beside}/held ]] || left=$(< "${beside}/held")
if ((left > 0)); then
  echo $((left - 1)) > "${beside}/held"
  exit 1
fi
exit 0
EOF
chmod +x "${work}/flock"
export RED_FIRST_FLOCK="${work}/flock"

git init -q -b main "${work}/tree"
into "${work}/tree"
# The crate's folder of that repository, and of a clone of it laid
# as `tree`: the top where no folder is asked of.
crate_at=${work}/tree${crate_under:+/${crate_under}}
laid_as=tree${crate_under:+/${crate_under}}
mkdir src
echo 'plain weak calm still' > src/lib.rs
echo '// tests' > src/tests.rs
# A file of code whose tests module holds the lines given, in order,
# and closes; `UNIT_OPENS` is the line it opens on, where not the usual.
unit() {
  printf '%s\n' 'fn code() {}' '#[cfg(test)]' "${UNIT_OPENS:-mod tests {}" "$@" '}' \
    > src/unit.rs
}
unit '    use super::*;'
printf '%s\n' 'fn open() {}' '#[cfg(test)]' 'pub(crate) mod tests {' '    use super::*;' '}' \
  > src/open.rs
echo 'fn bare() {}' > src/bare.rs
printf '%s\n' 'fn before() {}' '#[cfg(test)]' 'mod tests {' '    use super::*;' '}' \
  'fn after() {}' > src/after.rs
# Files of code whose tests modules close, or hold, what a reader of
# layout alone misreads: one closed by a `}` with words after it, one
# opened and closed on one line, each with a bare `}` further down;
# one holding a raw string with a `}` at the margin, as a script
# written out in a test has; and one whose last line holds a string
# that ends as a raw one opens, in the middle of a word.
printf '%s\n' 'fn code() {}' '#[cfg(test)]' 'mod tests {' '    use super::*;' '} // tests' \
  'struct Closed;' 'impl Closed {' '}' > src/closed.rs
printf '%s\n' 'fn code() {}' '#[cfg(test)]' 'mod tests {}' 'struct Empty;' 'impl Empty {' '}' \
  > src/empty.rs
printf '%s\n' 'fn code() {}' '#[cfg(test)]' 'mod tests {' '    use super::*;' \
  '    const SCRIPT: &str = r#"say() {' '  echo held' '}' 'say"#;' '}' > src/raw.rs
printf '%s\n' 'fn code() {}' '#[cfg(test)]' 'mod tests {' '    use super::*;' \
  '    const WORD: &str = "error#";' '}' > src/worded.rs
# And two named as git reads otherwise unless told: one a pathspec
# takes for a pattern, which matches src/unit.rs too, its tests module
# further down than that file's, and one git quotes.
globbed='src/[u]nit.rs'
quoted=$(printf 'src/\303\274nit.rs')
printf '%s\n' 'fn a() {}' 'fn b() {}' 'fn c() {}' 'fn d() {}' 'fn code() {}' '#[cfg(test)]' \
  'mod tests {' '    use super::*;' '}' > "${globbed}"
cp src/unit.rs "${quoted}"
# A folder of code whose stand-in is built for tests alone, as its
# parent declares it at the margin straight under `#[cfg(test)]`,
# beside a file of code declared bare.
mkdir src/link
printf '%s\n' '#[cfg(test)]' 'mod stand_in;' 'mod real;' > src/link/mod.rs
echo 'pub fn fake() {}' > src/link/stand_in.rs
echo 'pub fn real() {}' > src/link/real.rs
mkdir scripts
echo ': cases' > scripts/cases-test.sh
git add src scripts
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

# Whether the check, run over BASE..BRANCH, says nothing of `words`.
silent() {
  local base=$1 branch=$2 words=$3 why=$4 said
  said=$(bash "${check}" "${base}" "${branch}" 2>&1) || true
  if [[ ${said} == *"${words}"* ]]; then
    echo "FAIL ${why}: it said: ${said}" >&2
    failed=1
  fi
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
# is the check's own, never the shared one itself, whose next reader
# would be another tree running this build as its own.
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

# A test that pins what already held passes on main's code by its
# nature. In a `test` commit of its own whose subject says it pins, it
# is run there with the rest, must pass, and is counted apart.
git checkout -q -b pinned main
add_test plain '#[test]'
commit 'test(src): pin that it is plain'
add_test holds '#[test]'
commit 'test(src): hold it'
echo 'plain weak holds' > src/lib.rs
commit 'fix(src): make it hold'
expect 0 main pinned "red: holds" "a test beside a pin is still judged"
expect 0 main pinned "pin: plain" "a pin is run on main's code and named"
expect 0 main pinned "1 red first, 1 pin that passed before." "and the end says both counts"
expect 0 main red "1 red first, 0 pins that passed before." "as it does where nothing pins"

# The change of 7 December 2026 itself: four pins in one commit beside
# one red test.
git checkout -q -b four-pins main
add_test plain '#[test]'
add_test weak '#[test]'
add_test calm '#[test]'
add_test still '#[test]'
commit 'test(src): pin that it is plain, weak, calm and still'
add_test holds '#[test]'
commit 'test(src): hold it'
echo 'plain weak calm still holds' > src/lib.rs
commit 'fix(src): make it hold'
expect 0 main four-pins "1 red first, 4 pins that passed before." \
  "four pins beside one red test are each run and counted"

git checkout -q -b pin-alone main
add_test weak '#[test]'
commit 'test: pin that it is weak'
# A change of pins alone, with or without a scope: no commit of it is
# reverted, so main's code is HEAD's own tree, which the suite at HEAD
# builds and runs. It isn't built here, a cargo that can't run being
# all one to it, and its last line says nothing was judged and why.
RED_FIRST_CARGO="${work}/no-such-cargo" expect 0 main pin-alone \
  "the change, 1 pin, touches tests alone" \
  "a change of pins alone, with or without a scope, runs no cargo"
expect 0 main pin-alone "pin, not run here: weak" "and names each pin as not run"
silent main pin-alone "passed before" "and counts none as having passed"
last=$(bash "${check}" main pin-alone 2>&1 | tail -n 1)
if [[ ${last} != "Nothing judged: no commit of BASE..HEAD is other than a \`test\` commit, "* ||
  ${last} != *"HEAD's own tree, which the suite at HEAD builds and runs; it isn't built here a"* ]]; then
  echo "FAIL the last line of a change of pins alone says nothing was judged and why: ${last}" >&2
  failed=1
fi

# A pin is what held on main's code: one that fails there is a test
# red first under the wrong name, and one that never ran pins nothing.
git checkout -q -b pin-red main
add_test holds '#[test]'
commit 'test(src): pin that it holds'
echo 'plain weak holds' > src/lib.rs
commit 'fix(src): make it hold'
expect 1 main pin-red "fail on main's code alone, so they pin nothing that held there: holds" \
  "a pin that fails on main's code fails the check"
silent main pin-red "pin that passed before" "and no count is said of it"
# The stand-in cargo's word that `plain` is ignored, or never built, is
# a file of its own, so it is laid on the base: beside the pin it would
# keep the commit from touching tests alone.
git checkout -q -b ignores main
echo plain > ignored
commit 'chore: the stand-in ignores plain'
git checkout -q -b pin-ignored ignores
add_test plain '#[test]' '#[ignore]'
commit 'test(src): pin that it is plain'
expect 2 ignores pin-ignored "plain is ignored" "an ignored pin can't be judged"
expect 2 ignores pin-ignored "built here all the same, since the change adds an \`#[ignore\`" \
  "and the check says why a change of pins alone was built"
git checkout -q -b builds-less main
echo plain > unbuilt
commit 'chore: the stand-in never builds plain'
git checkout -q -b pin-unbuilt builds-less
mkdir src/more
printf '%s\n' '#[test]' 'fn plain() {}' > src/more/tests.rs
commit 'test(src): pin that it is plain'
expect 2 builds-less pin-unbuilt "named no result for plain" \
  "a pin the run never names, in a file its change adds, can't be judged"
expect 2 builds-less pin-unbuilt \
  "built here all the same, since the change adds src/more/tests.rs, which nothing may name" \
  "and the check says why a change of pins alone was built"
# Not so a pin put in a file that stood before and that the build
# leaves out: the change is tests alone, so nothing is built to say so.
git checkout -q -b pin-left-out builds-less
add_test plain '#[test]'
commit 'test(src): pin that it is plain'
expect 0 builds-less pin-left-out "Nothing judged" \
  "a pin in a file that stood before, which the build leaves out, is no longer said"
# Nor is a pin that fails: with no commit to revert no cargo is run,
# so nothing here can say it. The suite at HEAD says it, and that run
# is its writer's to show before the change merges. Held here so that
# the 0 is neither mended nor widened by accident.
git checkout -q -b pin-alone-red main
add_test holds '#[test]'
commit 'test(src): pin that it holds'
expect 0 main pin-alone-red "Nothing judged" \
  "a pin that fails, in a change of pins alone, is no longer said"
expect 0 main pin-alone-red "pin, not run here: holds" "and is named as not run"
silent main pin-alone-red "pin nothing that held there" "and nothing is said of its failing"

# A pin is the test its commit left: one a later commit rewrote is
# judged as any test, whatever that commit is.
git checkout -q -b pin-rewritten main
add_test plain '#[test]'
commit 'test(src): pin that it is plain'
printf '%s\n' '// tests' '#[test]' 'fn plain() {' '    let _ = 1;' '}' > src/tests.rs
echo 'plain weak more' > src/lib.rs
commit 'fix(src): more, and the pin rewritten'
expect 1 main pin-rewritten "prove nothing of HEAD's change: plain" \
  "a pin a fix rewrote is judged as any test"
expect 1 main pin-rewritten "isn't as that commit left it" "and the check says why"
git checkout -q -b pin-retested main
printf '%s\n' '#[test]' 'fn plain() {' '    let _ = 0;' '}' >> src/tests.rs
commit 'test(src): pin that it is plain'
printf '%s\n' '// tests' '#[test]' 'fn plain() {' '    let _ = 1;' '}' > src/tests.rs
commit 'test(src): it is plain another way'
expect 1 main pin-retested "prove nothing of HEAD's change: plain" \
  "as is one a later test commit rewrote"

# A pin in a file of code, under its tests' own module, wherever there.
git checkout -q -b unit-pin main
unit '    use super::*;' '    #[test]' '    fn plain() {}'
commit 'test(unit): pin that the unit is plain'
expect 0 main unit-pin "the change, 1 pin, touches tests alone" \
  "a pin last under a file's own tests module is a pin"
git checkout -q -b unit-first main
unit '    #[test]' '    fn plain() {}' '    use super::*;'
commit 'test(unit): pin that the unit is plain'
expect 0 main unit-first "the change, 1 pin, touches tests alone" \
  "as is one put first under it"
git checkout -q -b open-pin main
printf '%s\n' 'fn open() {}' '#[cfg(test)]' 'pub(crate) mod tests {' '    use super::*;' \
  '    #[test]' '    fn plain() {}' '}' > src/open.rs
commit 'test(open): pin that the open one is plain'
expect 0 main open-pin "the change, 1 pin, touches tests alone" \
  "and one under a module opened to the crate"
# A file's first tests module, the pin in it: lines added, all of them
# the module's.
git checkout -q -b bare-pin main
printf '%s\n' 'fn bare() {}' '#[cfg(test)]' 'mod tests {' '    #[test]' '    fn plain() {}' '}' \
  > src/bare.rs
commit 'test(bare): pin that the bare one is plain'
expect 0 main bare-pin "the change, 1 pin, touches tests alone" \
  "a pin commit that gives a file its first tests module pins"
git checkout -q -b bare-and-code main
printf '%s\n' 'fn bare() {}' 'fn more() {}' '#[cfg(test)]' 'mod tests {' '    #[test]' \
  '    fn plain() {}' '}' > src/bare.rs
commit 'test(bare): pin that the bare one is plain'
expect 1 main bare-and-code "says it pins, but touches src/bare.rs" \
  "but not where a line of code comes with the module"

# The module ends where it closes: code after it is no test's.
git checkout -q -b pin-after-close main
unit '    use super::*;' '    #[test]' '    fn plain() {}'
echo 'fn sneaked() {}' >> src/unit.rs
commit 'test(unit): pin that the unit is plain'
expect 1 main pin-after-close "says it pins, but touches src/unit.rs, which isn't a test's alone" \
  "a pin in a commit that adds code after the tests module closes is judged"
git checkout -q -b unit-opening main
UNIT_OPENS='pub(crate) mod tests {' unit '    use super::*;' '    #[test]' '    fn plain() {}'
commit 'test(unit): pin that the unit is plain'
expect 1 main unit-opening "says it pins, but touches src/unit.rs" \
  "one in a commit that changes the line the module opens on is judged"

# Only a commit that says it pins: a test that passes on main's code in
# any other is what the check is for.
git checkout -q -b unsaid main
add_test plain '#[test]'
commit 'test(src): it is plain, pinned'
expect 1 main unsaid "prove nothing of HEAD's change: plain" \
  "a passing test in a commit that doesn't open by saying it pins fails the check"
git checkout -q -b pinning main
add_test plain '#[test]'
commit 'test(src): pinning it as plain'
expect 1 main pinning "prove nothing of HEAD's change: plain" \
  "nor does a subject whose first word only begins with pin say so"
git checkout -q -b not-a-test main
add_test plain '#[test]'
commit 'fix(src): pin that it is plain'
expect 2 main not-a-test "holds none of the tests HEAD adds (plain)" \
  "nor is a pin left out of a commit that is no test commit, which takes its test with it"

# And only one that touches tests alone: a pin beside a line of code
# could carry the change that makes it pass.
git checkout -q -b pin-and-code main
add_test plain '#[test]'
echo 'other' > src/other.rs
commit 'test(src): pin that it is plain'
expect 1 main pin-and-code "prove nothing of HEAD's change: plain" \
  "a pin in a commit that adds a file of code is judged as any test"
expect 1 main pin-and-code "says it pins, but touches src/other.rs, which isn't a test's alone" \
  "and the check says which file kept it in"
git checkout -q -b pin-above main
unit '    use super::*;' '    #[test]' '    fn plain() {}'
rest=$(sed 1d src/unit.rs)
printf '%s\n' 'fn code() { let _ = 1; }' "${rest}" > src/unit.rs
commit 'test(unit): pin that the unit is plain'
expect 1 main pin-above "says it pins, but touches src/unit.rs, which isn't a test's alone" \
  "a pin in a commit that changes a line above the tests module is judged"
# Run from a folder below the top, where git reads a path as from
# there, the file's lines are asked of the path it has from the top.
cd src
expect 1 main pin-above "says it pins, but touches src/unit.rs, which isn't a test's alone" \
  "and is judged the same asked from a folder below the top"
cd ..
git checkout -q -b pin-and-list main
add_test plain '#[test]'
echo 'listed' > Cargo.toml
commit 'test(src): pin that it is plain'
expect 1 main pin-and-list "says it pins, but touches Cargo.toml" \
  "a pin in a commit that touches a file that is no Rust is judged"
# A file of code changed in no line, as where only its mode is: no line
# of it reads as under the tests module, so it isn't a test's alone.
git checkout -q -b pin-and-mode main
add_test plain '#[test]'
chmod +x src/unit.rs
commit 'test(src): pin that it is plain'
expect 1 main pin-and-mode "says it pins, but touches src/unit.rs" \
  "a pin in a commit that changes a file of code in no line is judged"

# A commit that says it pins and adds no Rust test, as one pinning a
# script's cases or tightening a test already there, has no test to
# run: nothing is said of what it touches, and it is said that nothing
# of it is counted, so no writer reads "0 pins" with no word of it.
git checkout -q -b script-pin main
echo ': more cases' >> scripts/cases-test.sh
commit 'test(scripts): pin that the cases say so'
add_test holds '#[test]'
commit 'test(src): hold it'
echo 'plain weak holds' > src/lib.rs
commit 'fix(src): make it hold'
expect 0 main script-pin "1 red first, 0 pins that passed before." \
  "a pin of a script's cases changes no count"
silent main script-pin "but touches" "and nothing is said of the file it touches"
expect 0 main script-pin "says it pins and adds no test this can name, so nothing of it is counted" \
  "but the commit is said, so its pins aren't taken as run"

# A name a pin and a judged test share is judged: results are read by a
# test's last part alone.
git checkout -q -b shared-name main
add_test plain '#[test]'
commit 'test(src): pin that it is plain'
unit '    use super::*;' '    #[test]' '    fn plain() {}'
commit 'test(unit): the unit is plain'
expect 1 main shared-name "prove nothing of HEAD's change: plain" \
  "a pin's namesake added by another commit keeps the name judged"

# More of what a pin's commit may not carry, each found by changing a
# line of the check and seeing no case fail. A line of code changed
# after the module closes:
git checkout -q -b pin-and-after main
printf '%s\n' 'fn before() {}' '#[cfg(test)]' 'mod tests {' '    use super::*;' \
  '    #[test]' '    fn plain() {}' '}' 'fn after() { let _ = 1; }' > src/after.rs
commit 'test(after): pin that it is plain'
expect 1 main pin-and-after "says it pins, but touches src/after.rs" \
  "a pin in a commit that changes a line after the tests module closes is judged"
# A file's first tests module put where its code was:
git checkout -q -b bare-replaced main
printf '%s\n' '#[cfg(test)]' 'mod tests {' '    #[test]' '    fn plain() {}' '}' > src/bare.rs
commit 'test(bare): pin that the bare one is plain'
expect 1 main bare-replaced "says it pins, but touches src/bare.rs" \
  "a pin commit that puts a file's first tests module where its code was is judged"
# And one with a line of code straight after it, in the same lines added:
git checkout -q -b bare-and-after main
printf '%s\n' 'fn bare() {}' '#[cfg(test)]' 'mod tests {' '    #[test]' '    fn plain() {}' '}' \
  'fn sneaked() {}' > src/bare.rs
commit 'test(bare): pin that the bare one is plain'
expect 1 main bare-and-after "says it pins, but touches src/bare.rs" \
  "a pin commit that adds code straight after a file's first tests module is judged"
# Asked from a folder below the top, tests in a folder beside it are
# still read: git reads `*.rs` as from the folder it is run in.
git checkout -q -b beside main
mkdir tests
printf '%s\n' '#[test]' 'fn holds() {}' > tests/it.rs
commit 'test(tests): hold it'
echo 'plain weak holds' > src/lib.rs
commit 'fix(src): make it hold'
cd src
expect 0 main beside "red: holds" \
  "a test in a folder beside the one asked from is still read"
cd ..

# What the cases above leave a later change free to break, each as the
# check already has it. A pin of more lines than one stays a pin while
# a later commit adds to its file after it:
git checkout -q -b long-pin main
printf '%s\n' '#[test]' 'fn plain() {' '    let _ = 0;' '}' >> src/tests.rs
commit 'test(src): pin that it is plain'
add_test holds '#[test]'
commit 'test(src): hold it'
echo 'plain weak holds' > src/lib.rs
commit 'fix(src): make it hold'
expect 0 main long-pin "1 red first, 1 pin that passed before." \
  "a pin of several lines stays a pin while a later commit adds after it"
# A file whose name a pathspec reads for a pattern is read by its name
# alone: its pin, and the pin in the file the pattern would match, are
# each read against their own file's module.
git checkout -q -b glob-pin main
printf '%s\n' 'fn a() {}' 'fn b() {}' 'fn c() {}' 'fn d() {}' 'fn code() {}' '#[cfg(test)]' \
  'mod tests {' '    use super::*;' '    #[test]' '    fn plain() {}' '}' > "${globbed}"
unit '    use super::*;' '    #[test]' '    fn weak() {}'
commit 'test(unit): pin that the units are plain and weak'
expect 0 main glob-pin "the change, 2 pins, touches tests alone" \
  "a pin in a file whose name reads as a pattern is a pin, as is one in the file it matches"
# A file git would quote unless told is read under its own name, both
# for what its commit touches and for what a later commit rewrote.
git checkout -q -b quoted-pin main
printf '%s\n' 'fn code() {}' '#[cfg(test)]' 'mod tests {' '    use super::*;' '    #[test]' \
  '    fn plain() {}' '}' > "${quoted}"
commit 'test(unit): pin that the unit is plain'
expect 0 main quoted-pin "the change, 1 pin, touches tests alone" \
  "a pin in a file git would quote is a pin"
printf '%s\n' 'fn code() {}' '#[cfg(test)]' 'mod tests {' '    use super::*;' '    #[test]' \
  '    fn plain() { let _ = 1; }' '}' > "${quoted}"
echo 'plain weak more' > src/lib.rs
commit 'fix(src): more, and the pin rewritten'
expect 1 main quoted-pin "isn't as that commit left it" \
  "and one a fix rewrote there is seen rewritten"
# A module closed by a `}` with words after it holds a pin as any does.
git checkout -q -b closed-pin main
printf '%s\n' 'fn code() {}' '#[cfg(test)]' 'mod tests {' '    use super::*;' '    #[test]' \
  '    fn plain() {}' '} // tests' 'struct Closed;' 'impl Closed {' '}' > src/closed.rs
commit 'test(closed): pin that the closed one is plain'
expect 0 main closed-pin "the change, 1 pin, touches tests alone" \
  "a pin under a module closed by a brace with words after it is a pin"
# Code after the close of a module that holds a raw string is no test's.
git checkout -q -b raw-and-after main
printf '%s\n' 'fn code() {}' '#[cfg(test)]' 'mod tests {' '    use super::*;' \
  '    const SCRIPT: &str = r#"say() {' '  echo held' '}' 'say"#;' '    #[test]' \
  '    fn plain() {}' '}' 'fn sneaked() {}' > src/raw.rs
commit 'test(raw): pin that the raw one is plain'
expect 1 main raw-and-after "says it pins, but touches src/raw.rs" \
  "a pin commit that adds code after a module holding a raw string closes is judged"
# A string that ends as a raw one opens, mid-word, opens none.
git checkout -q -b worded-pin main
printf '%s\n' 'fn code() {}' '#[cfg(test)]' 'mod tests {' '    use super::*;' \
  '    const WORD: &str = "error#";' '    #[test]' '    fn plain() {}' '}' > src/worded.rs
commit 'test(worded): pin that the worded one is plain'
expect 0 main worded-pin "the change, 1 pin, touches tests alone" \
  "a pin after a string ending as a raw one opens is a pin"
# A script's cases go in a `test` commit too, and carry no code a pin
# could pass by.
git checkout -q -b script-cases main
echo ': more cases' >> scripts/cases-test.sh
commit 'test(scripts): the cases say more'
add_test plain '#[test]'
commit 'test(src): pin that it is plain'
expect 0 main script-cases "0 red first, 1 pin that passed before." \
  "a script's cases in a test commit of their own leave a pin a pin"
silent main script-cases "says it pins" "and a commit that doesn't say it pins isn't said to"
# A pin's words are its own: an attribute a later commit puts further
# up the file, over something else, is none of them.
git checkout -q -b pin-below main
add_test plain '#[test]'
commit 'test(src): pin that it is plain'
printf '%s\n' '// tests' '#[allow(unused)]' 'fn helper() {}' '#[test]' 'fn plain() {}' \
  > src/tests.rs
commit 'test(src): a helper above it'
expect 0 main pin-below "the change, 1 pin, touches tests alone" \
  "a pin stays a pin where a later commit puts an attribute over something above it"
# A test commit that touches code stands in a pin's way and in no
# other test's, so where nothing pins nothing is said of it.
git checkout -q -b carried-past-none main
echo 'fn helper() {}' > src/other.rs
add_test holds '#[test]'
commit 'test(src): hold it, with a helper'
echo 'plain weak holds' > src/lib.rs
commit 'fix(src): make it hold'
expect 0 main carried-past-none "1 red first, 0 pins that passed before." \
  "a test commit that touches code beside no pin is judged as it was"
silent main carried-past-none "so every pin is judged" "and nothing is said of pins"

# Where a tests module closes, read from src/node/mod.rs as it stood on
# 7 December 2026: its tests hold a script in a raw string with a `}`
# at the margin, 14,000 lines above the module's own, so a pin put
# after it was read as outside the module and refused.
git checkout -q -b raw-pin main
printf '%s\n' 'fn code() {}' '#[cfg(test)]' 'mod tests {' '    use super::*;' \
  '    const SCRIPT: &str = r#"say() {' '  echo held' '}' 'say"#;' '    #[test]' \
  '    fn plain() {}' '}' > src/raw.rs
commit 'test(raw): pin that the raw one is plain'
expect 0 main raw-pin "the change, 1 pin, touches tests alone" \
  "a pin after a raw string that holds a brace at the margin is a pin"
# And the other way: a module that closes sooner than the first bare
# `}` at the margin let a pin's commit carry the code below it.
git checkout -q -b closed-and-after main
add_test plain '#[test]'
printf '%s\n' 'fn code() {}' '#[cfg(test)]' 'mod tests {' '    use super::*;' '} // tests' \
  'struct Closed;' 'impl Closed {' '    fn sneaked() {}' '}' > src/closed.rs
commit 'test(src): pin that it is plain'
expect 1 main closed-and-after "says it pins, but touches src/closed.rs" \
  "a pin commit that adds code after a module closed by a brace with words is judged"
git checkout -q -b empty-and-after main
add_test plain '#[test]'
printf '%s\n' 'fn code() {}' '#[cfg(test)]' 'mod tests {}' 'struct Empty;' 'impl Empty {' \
  '    fn sneaked() {}' '}' > src/empty.rs
commit 'test(src): pin that it is plain'
expect 1 main empty-and-after "says it pins, but touches src/empty.rs" \
  "as is one that adds code after a module opened and closed on one line"

# Main's code here is HEAD less every commit that is no `test` commit,
# so a `test` commit that touches code leaves it in: a pin would pass
# on a fix carried there. Where one does, no pin is taken on its
# commit's word.
git checkout -q -b carried main
echo 'fn helper() {}' > src/other.rs
commit 'test(src): a helper'
add_test plain '#[test]'
commit 'test(src): pin that it is plain'
expect 1 main carried "prove nothing of HEAD's change: plain" \
  "a pin beside a test commit that touches code is judged as any test"
expect 1 main carried "touches src/other.rs, which isn't a test's alone, so every pin is judged" \
  "and the check says which commit and file kept it in"
# Asked only of pins, it says what sets one aside as the whole run does,
# ends 1 and builds nothing, with no cargo to run; it ends 0 where
# nothing sets one aside, and as the whole run does where that ends
# before a build. A stand-in asks so for `expect`.
printf 'exec bash %q --pins "$@"\n' "${check}" > "${work}/asks-pins"
ahead() {
  check="${work}/asks-pins" RED_FIRST_CARGO="${work}/no-such-cargo" expect "$@"
}
ahead 1 main carried "touches src/other.rs, which isn't a test's alone, so every pin is judged" \
  "a test commit that sets every pin aside is said ahead of any build"
ahead 1 main carried "Nothing was built." "and that nothing was built is said"
ahead 1 main pin-rewritten "isn't as that commit left it" "so is a pin a fix rewrote"
ahead 1 main pin-and-code "says it pins, but touches src/other.rs" "and one whose commit adds code"
ahead 0 main four-pins "sets a pin of BASE..HEAD aside, and nothing was built" \
  "pins that nothing sets aside are passed ahead of a build"
ahead 0 main red "sets a pin of BASE..HEAD aside" "as is a head that pins nothing"
ahead 2 main merged "holds merges" "and an end the whole run comes to before a build is the same"
git checkout -q -b carried-by-pin main
echo 'fn helper() {}' > src/other.rs
commit 'test(src): pin that the helper is there'
add_test plain '#[test]'
commit 'test(src): pin that it is plain'
expect 1 main carried-by-pin "prove nothing of HEAD's change: plain" \
  "as is one beside a commit that says it pins, adds no test and touches code"

# A pin's words are its attributes too: one put above its `#[test]`
# by a later commit, as `#[should_panic]` is, changes what passing
# means.
git checkout -q -b pin-panics main
add_test plain '#[test]'
commit 'test(src): pin that it is plain'
printf '%s\n' '// tests' '#[should_panic]' '#[test]' 'fn plain() {}' > src/tests.rs
commit 'test(src): it should panic'
expect 1 main pin-panics "isn't as that commit left it" \
  "a pin a later commit put an attribute above is seen rewritten"

# Three more of the fix, each written after it for a change to a line
# of the check that no case failed on, and each failing on the check
# as main had it. A raw string closes on its own count of `#`, and a
# line may close one and open another:
git checkout -q -b raw-twice main
printf '%s\n' 'fn code() {}' '#[cfg(test)]' 'mod tests {' '    use super::*;' \
  '    const DEEP: &str = r##"say() {' '  echo "held"#' '}' 'say"##;' \
  '    const PAIR: [&str; 2] = [r#"a"#, r#"say() {' '}' 'say"#];' '    #[test]' \
  '    fn plain() {}' '}' > src/raw.rs
commit 'test(raw): pin that the raw one is plain'
expect 0 main raw-twice "the change, 1 pin, touches tests alone" \
  "a pin after raw strings of two marks, and two on a line, is a pin"
# Every attribute straight above a pin's `#[test]` is its words, not
# the nearest alone:
git checkout -q -b pin-panics-above main
add_test plain '#[allow(unused)]' '#[test]'
commit 'test(src): pin that it is plain'
printf '%s\n' '// tests' '#[should_panic]' '#[allow(unused)]' '#[test]' 'fn plain() {}' \
  > src/tests.rs
commit 'test(src): it should panic'
expect 1 main pin-panics-above "isn't as that commit left it" \
  "a pin a later commit put an attribute above its attributes is seen rewritten"
# And a `test` commit of no scope is left in main's code as any is:
git checkout -q -b carried-unscoped main
echo 'fn helper() {}' > src/other.rs
commit 'test: a helper'
add_test plain '#[test]'
commit 'test(src): pin that it is plain'
expect 1 main carried-unscoped "prove nothing of HEAD's change: plain" \
  "a pin beside a test commit of no scope that touches code is judged as any test"

# What the change after that one leaves as it was, each as main's
# check already had it. The raw string of src/node/mod.rs as it
# opens there, on a script's first line:
git checkout -q -b raw-shebang main
printf '%s\n' 'fn code() {}' '#[cfg(test)]' 'mod tests {' '    use super::*;' \
  '    const SCRIPT: &str = r#"#!/bin/sh' 'say() {' '  echo held' '}' 'say' '"#;' \
  '    #[test]' '    fn plain() {}' '}' > src/raw.rs
commit 'test(raw): pin that the raw one is plain'
expect 0 main raw-shebang "the change, 1 pin, touches tests alone" \
  "a pin after a raw string that opens on a script's first line is a pin"
# A raw string of no `#` ends at its first quote, a `\` before it or
# not, and so does one of bytes:
git checkout -q -b raw-bare main
unit '    use super::*;' '    const PATH: &str = r"say\";' '    const BYTES: &[u8] = br"say\";' \
  '    #[test]' '    fn plain() {}'
commit 'test(unit): pin that the unit is plain'
expect 0 main raw-bare "the change, 1 pin, touches tests alone" \
  "a pin after raw strings of no mark that end in a backslash is a pin"
# A quote as a character, a lifetime and an apostrophe in a comment
# open no string:
git checkout -q -b quotes main
unit '    use super::*;' "    const QUOTE: char = '\"';" "    const TICK: char = '\\'';" \
  "    const BRACE: u8 = b'{';" "    fn held<'a>(word: &'a str) -> &'a str { word }" \
  "    // it's a \"word" '    #[test]' '    fn plain() {}'
commit 'test(unit): pin that the unit is plain'
expect 0 main quotes "the change, 1 pin, touches tests alone" \
  "a pin after quotes that open no string is a pin"
# An attribute a later commit puts under a pin's `#[test]`, where
# this tree keeps `#[should_panic]`, is the pin rewritten:
git checkout -q -b pin-panics-below main
add_test plain '#[test]'
commit 'test(src): pin that it is plain'
printf '%s\n' '// tests' '#[test]' '#[should_panic]' 'fn plain() {}' > src/tests.rs
commit 'test(src): it should panic'
expect 1 main pin-panics-below "isn't as that commit left it" \
  "a pin a later commit put an attribute under its test attribute is seen rewritten"
# A file of code beside a stand-in, declared bare under it, is code:
git checkout -q -b real-touched main
echo 'pub fn real() { let _ = 1; }' > src/link/real.rs
commit 'test(link): the real one says more'
add_test plain '#[test]'
commit 'test(src): pin that it is plain'
expect 1 main real-touched "which isn't a test's alone, so every pin is judged" \
  "a test commit that touches code declared under a stand-in's line sets every pin aside"
# As is the file that declares a stand-in, in the commit that has it
# declare one more:
git checkout -q -b declared-now main
printf '%s\n' '#[cfg(test)]' 'mod stand_in;' '#[cfg(test)]' 'mod fresh;' 'mod real;' \
  > src/link/mod.rs
echo 'pub fn fresh() {}' > src/link/fresh.rs
commit 'test(link): a fresh stand-in'
add_test plain '#[test]'
commit 'test(src): pin that it is plain'
expect 1 main declared-now "which isn't a test's alone, so every pin is judged" \
  "a test commit that declares a stand-in touches the code that declares it"
# A file no build reads, in a test commit, carries nothing a pin
# could pass by:
git checkout -q -b readme-beside main
echo 'words' > README.md
commit 'test(src): say how the tests are run'
add_test plain '#[test]'
commit 'test(src): pin that it is plain'
expect 0 main readme-beside "0 red first, 1 pin that passed before." \
  "a file no build reads, in a test commit, leaves a pin a pin"
# A line of code over the blank line above a file's first tests
# module is no part of the module:
git checkout -q -b bare-blank-and-code main
printf '%s\n' 'fn bare() {}' 'fn more() {}' '' '#[cfg(test)]' 'mod tests {' '    #[test]' \
  '    fn plain() {}' '}' > src/bare.rs
commit 'test(bare): pin that the bare one is plain'
expect 1 main bare-blank-and-code "says it pins, but touches src/bare.rs" \
  "a pin commit that adds code over the blank line above a first tests module is judged"

# The file is read as Rust reads it. On 7 December 2026 a council
# showed the reader of raw strings taking `r#"` in a comment for one
# opening: the module's close went unseen, and a pin's commit could
# carry code after it up to a later `"#` and `}`.
git checkout -q -b comment-raw main
unit '    use super::*;' '    // a script goes in r#" and its close' '    #[test]' \
  '    fn plain() {}'
commit 'test(unit): pin that the unit is plain'
expect 0 main comment-raw "the change, 1 pin, touches tests alone" \
  "a pin after a comment that holds a raw string's opening is a pin"
git checkout -q -b comment-raw-and-after main
unit '    use super::*;' '    // a script goes in r#" and its close' '    #[test]' \
  '    fn plain() {}'
printf '%s\n' "fn sneaked() -> &'static str { \"#\" }" 'struct After;' 'impl After {' '}' \
  >> src/unit.rs
commit 'test(unit): pin that the unit is plain'
expect 1 main comment-raw-and-after "says it pins, but touches src/unit.rs" \
  "a pin commit that adds code after a module whose comment opens a raw string is judged"
# A `}` at the margin closes nothing in a plain string, in a raw one
# of no `#`, or in a comment, one inside another or not:
git checkout -q -b plain-string main
unit '    use super::*;' '    const SCRIPT: &str = "say() {' '  echo \"held\"' '}' 'say";' \
  '    #[test]' '    fn plain() {}'
commit 'test(unit): pin that the unit is plain'
expect 0 main plain-string "the change, 1 pin, touches tests alone" \
  "a pin after a plain string that holds a brace at the margin is a pin"
git checkout -q -b raw-bare-brace main
unit '    use super::*;' '    const SCRIPT: &str = r"say() {' "  echo \\" '}' 'say";' \
  '    #[test]' '    fn plain() {}'
commit 'test(unit): pin that the unit is plain'
expect 0 main raw-bare-brace "the change, 1 pin, touches tests alone" \
  "a pin after a raw string of no mark that holds a brace at the margin is a pin"
git checkout -q -b commented main
unit '    use super::*;' '    /* as a script has it: /* say() { */' '}' '    say */' \
  '    #[test]' '    fn plain() {}'
commit 'test(unit): pin that the unit is plain'
expect 0 main commented "the change, 1 pin, touches tests alone" \
  "a pin after a comment in a comment that holds a brace at the margin is a pin"
# A file's first tests module comes under a blank line, which is the
# module's too: src/link/fared.rs got its own so on 6 December 2026,
# and every pin beside it was set aside.
git checkout -q -b bare-blank main
printf '%s\n' 'fn bare() {}' '' '#[cfg(test)]' 'mod tests {' '    #[test]' '    fn plain() {}' \
  '}' > src/bare.rs
commit 'test(bare): pin that the bare one is plain'
expect 0 main bare-blank "the change, 1 pin, touches tests alone" \
  "a pin commit that gives a file its first tests module under a blank line pins"
# A pin's words are all that stands above its `#[test]` from the
# first attribute there: one laid over several lines, or with a
# comment under it, changes what passing means as any does.
git checkout -q -b pin-panics-long main
add_test plain '#[test]'
commit 'test(src): pin that it is plain'
printf '%s\n' '// tests' '#[cfg_attr(' '    all(),' '    should_panic' ')]' '#[test]' \
  'fn plain() {}' > src/tests.rs
commit 'test(src): it should panic'
expect 1 main pin-panics-long "isn't as that commit left it" \
  "a pin a later commit put an attribute of several lines above is seen rewritten"
git checkout -q -b pin-panics-noted main
add_test plain '#[test]'
commit 'test(src): pin that it is plain'
printf '%s\n' '// tests' '#[should_panic]' '// as it must' '#[test]' 'fn plain() {}' \
  > src/tests.rs
commit 'test(src): it should panic'
expect 1 main pin-panics-noted "isn't as that commit left it" \
  "as is one a later commit put an attribute and a comment above"
# A file built for tests alone is a test's whole: src/link/stand_in.rs
# is declared under `#[cfg(test)]`, and a test commit that grew it set
# every pin beside it aside.
git checkout -q -b stand-in main
echo 'pub fn fake() { let _ = 1; }' > src/link/stand_in.rs
commit 'test(link): the stand-in says more'
add_test plain '#[test]'
commit 'test(src): pin that it is plain'
expect 0 main stand-in "the change, 1 pin, touches tests alone" \
  "a test commit that touches a file built for tests alone leaves a pin a pin"
git checkout -q -b stand-in-deep main
printf '%s\n' 'mod deep;' 'pub fn fake() {}' > src/link/stand_in.rs
mkdir src/link/stand_in
echo 'pub fn deeper() {}' > src/link/stand_in/deep.rs
commit 'test(link): the stand-in in two files'
add_test plain '#[test]'
commit 'test(src): pin that it is plain'
expect 0 main stand-in-deep "0 red first, 1 pin that passed before." \
  "as does one that gives such a file a module of its own"
# A file that is no Rust but that a build could read, in a test
# commit, could carry what a pin passes by: cargo's own, anything
# under `src`, and one Rust names by a path that climbs out of its
# folder, as the wire's words are read into a test.
git checkout -q -b list-beside main
echo 'listed' > Cargo.toml
commit 'test(src): what the tests need'
add_test plain '#[test]'
commit 'test(src): pin that it is plain'
expect 1 main list-beside "touches Cargo.toml, which isn't a test's alone, so every pin is judged" \
  "a test commit that touches cargo's own file sets every pin aside"
git checkout -q -b table-beside main
echo 'rows' > src/table.txt
commit 'test(src): a table the tests read'
add_test plain '#[test]'
commit 'test(src): pin that it is plain'
expect 1 main table-beside "touches src/table.txt, which isn't a test's alone" \
  "as does one that touches a file under src that is no Rust"
git checkout -q -b climbed-beside main
echo 'words' > PROTOCOL.md
echo 'const WORDS: &str = include_str!("../PROTOCOL.md");' >> src/tests.rs
commit 'test(src): read the wire words'
add_test plain '#[test]'
commit 'test(src): pin that it is plain'
expect 1 main climbed-beside "touches PROTOCOL.md, which isn't a test's alone" \
  "and one that touches a file Rust names by a path out of its folder"
# A commit that says it pins is said where the range adds no Rust
# test at all, too:
git checkout -q -b script-pin-alone main
echo ': more cases' >> scripts/cases-test.sh
commit 'test(scripts): pin that the cases say so'
expect 0 main script-pin-alone "says it pins and adds no test this can name, so nothing of it" \
  "a pin of a script's cases alone in a range is said"
# On 7 December 2026 a pin failed for the folder it ran in, under a
# TMPDIR others may write: the check says where it ran.
expect 1 main pin-red "set TMPDIR to a folder of your own and run this again" \
  "a pin that fails on main's code is told where it ran"

# More that main's check already had, each found by changing a
# line of the check after this one and seeing no case fail. Code
# between two blank lines above a file's first tests module is no
# part of the module:
git checkout -q -b bare-blank-twice main
printf '%s\n' 'fn bare() {}' '' 'fn more() {}' '' '#[cfg(test)]' 'mod tests {' '    #[test]' \
  '    fn plain() {}' '}' > src/bare.rs
commit 'test(bare): pin that the bare one is plain'
expect 1 main bare-blank-twice "says it pins, but touches src/bare.rs" \
  "a pin commit that adds code between blank lines above a first tests module is judged"
# And a declaration in a comment declares nothing: the folder's file
# of code is code though a comment above its line reads otherwise.
git checkout -q -b real-commented main
printf '%s\n' '/* once:' '#[cfg(test)]' 'mod real;' '*/' '#[cfg(test)]' 'mod stand_in;' \
  'mod real;' > src/link/mod.rs
commit 'docs(link): say how it was'
git checkout -q -b real-commented-touched real-commented
echo 'pub fn real() { let _ = 1; }' > src/link/real.rs
commit 'test(link): the real one says more'
add_test plain '#[test]'
commit 'test(src): pin that it is plain'
expect 1 real-commented real-commented-touched \
  "which isn't a test's alone, so every pin is judged" \
  "a file of code a comment declares for tests alone is still code"
# A quote as a character, bare or escaped, opens no string, each
# alone in its file so no later quote closes what it would open:
git checkout -q -b quote-alone main
unit '    use super::*;' "    const QUOTE: char = '\"';" '    #[test]' '    fn plain() {}'
commit 'test(unit): pin that the unit is plain'
expect 0 main quote-alone "the change, 1 pin, touches tests alone" \
  "a pin after a quote as a character alone is a pin"
git checkout -q -b escaped-alone main
unit '    use super::*;' "    const ESC: char = '\\\"';" '    #[test]' '    fn plain() {}'
commit 'test(unit): pin that the unit is plain'
expect 0 main escaped-alone "the change, 1 pin, touches tests alone" \
  "as is one after an escaped quote as a character alone"

# More of the fix, each written after it for a change to a line
# of the check that no case failed on, and each failing on the check
# as main had it. A quote escaped as a character opens no string, and
# one escaped in a string closes none:
git checkout -q -b escaped main
unit '    use super::*;' "    const ESC: char = '\\\"';" '    const SCRIPT: &str = "say() {' \
  '  echo \"held' '}' 'say";' '    #[test]' '    fn plain() {}'
commit 'test(unit): pin that the unit is plain'
expect 0 main escaped "the change, 1 pin, touches tests alone" \
  "a pin after an escaped quote, as a character and in a string, is a pin"
# An attribute of several lines is the pin's words in every line, a
# comment that ends as code does among them:
git checkout -q -b pin-panics-within main
printf '%s\n' '#[cfg_attr(' '    all(),' '    // kept so;' '    allow(unused)' ')]' '#[test]' \
  'fn plain() {}' >> src/tests.rs
commit 'test(src): pin that it is plain'
printf '%s\n' '// tests' '#[cfg_attr(' '    all(),' '    // kept so;' '    should_panic' ')]' \
  '#[test]' 'fn plain() {}' > src/tests.rs
commit 'test(src): it should panic'
expect 1 main pin-panics-within "isn't as that commit left it" \
  "a pin a later commit changed a line within its attribute is seen rewritten"
# Each of cargo's own files, and one under `benches`, stands as
# `Cargo.toml` does:
beside=0
for file in Cargo.lock .cargo/config.toml rust-toolchain rust-toolchain.toml benches/rows.txt; do
  beside=$((beside + 1))
  git checkout -q -b "beside-${beside}" main
  mkdir -p "$(dirname "${file}")"
  echo 'more' > "${file}"
  commit 'test(src): what the tests need'
  add_test plain '#[test]'
  commit 'test(src): pin that it is plain'
  expect 1 main "beside-${beside}" \
    "touches ${file}, which isn't a test's alone, so every pin is judged" \
    "a test commit that touches ${file} sets every pin aside"
done
# Where the crate lies in a folder of a larger repository, a file
# outside that folder is none of the crate's tests: one cargo reads
# from above the folder it runs in, and a Rust file a crate could
# name by a path, stand as the crate's own code does, and any other
# is passed over as a file no build reads is.
if [[ -n ${crate_under} ]]; then
  outside=0
  for file in Cargo.lock Cargo.toml .cargo/config.toml rust-toolchain.toml "beside it/src/lib.rs"; do
    outside=$((outside + 1))
    git checkout -q -b "outside-${outside}" main
    mkdir -p "$(dirname "${crate_ups}${file}")"
    echo 'more' > "${crate_ups}${file}"
    commit 'test(src): what the tests need'
    add_test plain '#[test]'
    commit 'test(src): pin that it is plain'
    expect 1 main "outside-${outside}" \
      "touches ${crate_ups}${file}, which isn't a test's alone, so every pin is judged" \
      "a test commit that touches ${file} above the crate's folder sets every pin aside"
  done
  git checkout -q -b outside-note main
  echo 'words' > "${crate_ups}NOTE.md"
  commit 'test(src): say how the tests are run'
  add_test plain '#[test]'
  commit 'test(src): pin that it is plain'
  expect 0 main outside-note "0 red first, 1 pin that passed before." \
    "a file outside the crate's folder that no build reads, in a test commit, leaves a pin a pin"
  git checkout -q -b outside-pin main
  add_test plain '#[test]'
  echo 'more' > "${crate_ups}Cargo.lock"
  commit 'test(src): pin that it is plain'
  expect 1 main outside-pin "says it pins, but touches ${crate_ups}Cargo.lock" \
    "a pin in a commit that touches cargo's own file above the crate's folder is judged"
  # A file outside the crate's folder that the crate's Rust names
  # for the compiler by a way up is compiled in, so a test commit
  # that touches it is no test's alone, whatever kind of file it
  # is.
  git checkout -q -b names-above main
  echo 'drawn' > "${crate_ups}words.sql"
  echo "pub const WORDS: &str = include_str!(\"../${crate_ups}words.sql\");" > src/reads.rs
  commit 'feat(src): read words that lie above the crate'
  git checkout -q -b outside-named names-above
  echo 'more' >> "${crate_ups}words.sql"
  commit 'test(src): what the tests need'
  add_test plain '#[test]'
  commit 'test(src): pin that it is plain'
  expect 1 names-above outside-named \
    "touches ${crate_ups}words.sql, which isn't a test's alone, so every pin is judged" \
    "a test commit that touches a file above the crate's folder which its Rust compiles in sets every pin aside"
  # One in a folder the crate's way there shares is said, and read,
  # by the shortest way to it, as Rust that names it by a path does.
  if [[ ${crate_under} == */* ]]; then
    git checkout -q -b names-near main
    mkdir -p "../beside it"
    echo 'drawn' > "../beside it/words.sql"
    echo 'pub const WORDS: &str = include_str!("../../beside it/words.sql");' > src/reads.rs
    commit 'feat(src): read words that lie beside the crate'
    git checkout -q -b outside-near names-near
    echo 'more' >> "../beside it/words.sql"
    commit 'test(src): what the tests need'
    add_test plain '#[test]'
    commit 'test(src): pin that it is plain'
    expect 1 names-near outside-near \
      "touches ../beside it/words.sql, which isn't a test's alone, so every pin is judged" \
      "a test commit that touches a file beside the crate's folder which its Rust compiles in sets every pin aside"
  fi
  # And one of the crate's own that its Rust names by a way up to
  # the top and back down is said as any file of the crate's is.
  git checkout -q -b names-back main
  mkdir -p data
  echo 'drawn' > data/words.sql
  echo "pub const WORDS: &str = include_str!(\"../${crate_ups}${crate_under}/data/words.sql\");" \
    > src/reads.rs
  commit 'feat(src): read words by a way up and back down'
  git checkout -q -b back-named names-back
  echo 'more' >> data/words.sql
  commit 'test(src): what the tests need'
  add_test plain '#[test]'
  commit 'test(src): pin that it is plain'
  expect 1 names-back back-named \
    "touches data/words.sql, which isn't a test's alone, so every pin is judged" \
    "a test commit that touches a file of the crate's which its Rust compiles in by a way up and back sets every pin aside"
fi

# One more, from the tree itself: src/link/mod.rs is long, and the
# reader of who declares a file stopped at the line it sought, so
# git, still writing, ended in a broken pipe and its word was lost.
git checkout -q -b long-parent main
seq 1 40000 | sed 's/^/\/\/ line /' >> src/link/mod.rs
commit 'docs(link): say it at length'
git checkout -q -b long-parent-stand-in long-parent
echo 'pub fn fake() { let _ = 1; }' > src/link/stand_in.rs
commit 'test(link): the stand-in says more'
add_test plain '#[test]'
commit 'test(src): pin that it is plain'
expect 0 long-parent long-parent-stand-in "the change, 1 pin, touches tests alone" \
  "a file built for tests alone is read so where a long file declares it"

# Pins of 7 December 2026, for shapes a council found no case held.
# A stand-in is one where a file of its folder's name declares it,
# where it is declared `pub(crate)`, and where it is a folder's
# `mod.rs`, as the tree's own are:
git checkout -q -b carry-base main
printf '%s\n' '#[cfg(test)]' 'mod stand_in;' > src/carry.rs
mkdir src/carry
echo 'pub fn fake() {}' > src/carry/stand_in.rs
commit 'feat(carry): a folder under a file of its name'
git checkout -q -b carry-stand-in carry-base
echo 'pub fn fake() { let _ = 1; }' > src/carry/stand_in.rs
commit 'test(carry): the stand-in says more'
add_test plain '#[test]'
commit 'test(src): pin that it is plain'
expect 0 carry-base carry-stand-in "the change, 1 pin, touches tests alone" \
  "a stand-in a file of its folder's name declares is a test's whole"
git checkout -q -b open-base main
printf '%s\n' '#[cfg(test)]' 'pub(crate) mod stand_in;' 'mod real;' > src/link/mod.rs
commit 'refactor(link): the stand-in is the crate'"'"'s'
git checkout -q -b open-stand-in open-base
echo 'pub fn fake() { let _ = 1; }' > src/link/stand_in.rs
commit 'test(link): the stand-in says more'
add_test plain '#[test]'
commit 'test(src): pin that it is plain'
expect 0 open-base open-stand-in "the change, 1 pin, touches tests alone" \
  "as is one declared for the crate"
git checkout -q -b folder-base main
mkdir src/link/stand_in
git mv src/link/stand_in.rs src/link/stand_in/mod.rs
commit 'refactor(link): the stand-in is a folder'
git checkout -q -b folder-stand-in folder-base
echo 'pub fn fake() { let _ = 1; }' > src/link/stand_in/mod.rs
commit 'test(link): the stand-in says more'
add_test plain '#[test]'
commit 'test(src): pin that it is plain'
expect 0 folder-base folder-stand-in "the change, 1 pin, touches tests alone" \
  "and one that is its folder's own file"
# A file Rust names for the compiler to read stands where the string
# is on the line under the name, and where a module is pointed at it:
git checkout -q -b next-line main
echo 'words' > NEXT.md
printf '%s\n' 'const NEXT: &str = include_str!(' '    "../NEXT.md"' ');' >> src/tests.rs
commit 'test(src): read the next words'
add_test plain '#[test]'
commit 'test(src): pin that it is plain'
expect 1 main next-line "touches NEXT.md, which isn't a test's alone" \
  "a file Rust names on the line under the name sets every pin aside"
git checkout -q -b pointed-at main
echo 'fn kit() {}' > kit.inc
printf '%s\n' '#[path = "../kit.inc"]' 'mod kit;' >> src/tests.rs
commit 'test(src): a kit from beside the crate'
add_test plain '#[test]'
commit 'test(src): pin that it is plain'
expect 1 main pointed-at "touches kit.inc, which isn't a test's alone" \
  "as does one a module is pointed at"

# A pin is judged in the tree it runs in. On 7 December 2026 a
# council showed what a `test` commit touched being read at that
# commit, though main's code is built with every other commit
# reverted: a commit reverted there could lend a file the
# `#[cfg(test)]` it was read under, or take it away.
git checkout -q -b lent main
printf '%s\n' '#[cfg(test)]' 'mod stand_in;' '#[cfg(test)]' 'mod real;' > src/link/mod.rs
commit 'refactor(link): the real one is for tests now'
echo 'pub fn real() { let _ = 1; }' > src/link/real.rs
commit 'test(link): the real one says more'
add_test plain '#[test]'
commit 'test(src): pin that it is plain'
expect 1 main lent "touches src/link/real.rs, which isn't a test's alone, so every pin is judged" \
  "a file a reverted commit put under a stand-in's line is code where the pin runs"
git checkout -q -b bared main
printf '%s\n' 'mod stand_in;' 'mod real;' > src/link/mod.rs
commit 'refactor(link): the stand-in is built always'
echo 'pub fn fake() { let _ = 1; }' > src/link/stand_in.rs
commit 'test(link): the stand-in says more'
add_test plain '#[test]'
commit 'test(src): pin that it is plain'
expect 0 main bared "0 red first, 1 pin that passed before." \
  "a stand-in a reverted commit declared bare is a test's whole where the pin runs"
# And could move a tests module's opening over code a `test` commit
# then changed:
git checkout -q -b wide-base main
printf '%s\n' 'fn code() {}' '// one' '// two' '// three' '// four' 'fn helper() -> u8 { 1 }' \
  '// five' '// six' '// seven' '// eight' '#[cfg(test)]' 'mod tests {' '    use super::*;' '}' \
  > src/wide.rs
commit 'feat(wide): a helper'
git checkout -q -b engulfed wide-base
printf '%s\n' 'fn code() {}' '#[cfg(test)]' 'mod tests {' '// one' '// two' '// three' '// four' \
  'fn helper() -> u8 { 1 }' '// five' '// six' '// seven' '// eight' '    use super::*;' '}' \
  > src/wide.rs
commit 'refactor(wide): the helper is for tests now'
printf '%s\n' 'fn code() {}' '#[cfg(test)]' 'mod tests {' '// one' '// two' '// three' '// four' \
  'fn helper() -> u8 { 2 }' '// five' '// six' '// seven' '// eight' '    use super::*;' '}' \
  > src/wide.rs
commit 'test(wide): the helper says more'
add_test plain '#[test]'
commit 'test(src): pin that it is plain'
expect 1 wide-base engulfed "touches src/wide.rs, which isn't a test's alone, so every pin is judged" \
  "code a reverted commit moved a tests module over is code where the pin runs"
# An attribute with a comment after it that ends as code does is the
# pin's words still:
git checkout -q -b pin-panics-after main
printf '%s\n' '#[cfg(all())] // kept so;' '#[test]' 'fn plain() {}' >> src/tests.rs
commit 'test(src): pin that it is plain'
printf '%s\n' '// tests' '#[should_panic] // kept so;' '#[test]' 'fn plain() {}' > src/tests.rs
commit 'test(src): it should panic'
expect 1 main pin-panics-after "isn't as that commit left it" \
  "a pin a later commit changed an attribute with a comment after it is seen rewritten"
# A file of another kind stands only where a build could read it: one
# a string merely links to doesn't, nor does a folder's README under
# `src`, which the tree's rules make it carry.
git checkout -q -b linked main
echo 'words' > GUIDE.md
echo 'const LINK: &str = "../GUIDE.md";' >> src/tests.rs
commit 'test(src): name the guide'
add_test plain '#[test]'
commit 'test(src): pin that it is plain'
expect 0 main linked "0 red first, 1 pin that passed before." \
  "a file a string names and no build reads, in a test commit, leaves a pin a pin"
git checkout -q -b folder-note main
echo 'words' > src/link/README.md
commit 'test(link): say what the folder holds'
add_test plain '#[test]'
commit 'test(src): pin that it is plain'
expect 0 main folder-note "0 red first, 1 pin that passed before." \
  "as does a folder's README under src"
# Only a note of that one name: another file under `src` that is
# no Rust sets every pin aside, as a build may read it.
git checkout -q -b folder-notes main
echo 'words' > src/link/NOTES.md
commit 'test(link): note what was found in the folder'
add_test plain '#[test]'
commit 'test(src): pin that it is plain'
expect 1 main folder-notes "touches src/link/NOTES.md, which isn't a test's alone" \
  "a note of another name under src sets every pin aside"
# One Rust names from the crate's folder stands, and so does one
# named only in code a commit reverted here took away:
git checkout -q -b named-from-top main
echo 'words' > WORDS.md
echo 'const WORDS: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/WORDS.md"));' \
  >> src/tests.rs
commit 'test(src): read the words'
add_test plain '#[test]'
commit 'test(src): pin that it is plain'
expect 1 main named-from-top "touches WORDS.md, which isn't a test's alone" \
  "a file Rust names from the crate's folder sets every pin aside"
git checkout -q -b named-base main
echo 'words' > WIRE.md
echo 'pub const WIRE: &str = include_str!("../WIRE.md");' > src/wire.rs
commit 'feat(wire): read the wire words'
git checkout -q -b dropped named-base
echo 'more words' > WIRE.md
commit 'test(wire): the wire words say more'
git rm -q src/wire.rs
commit 'refactor(wire): read them no longer'
add_test plain '#[test]'
commit 'test(src): pin that it is plain'
expect 1 named-base dropped "touches WIRE.md, which isn't a test's alone" \
  "as does one named in code that main's code here still holds"
# The line that sets every pin aside says how they can be pins yet:
expect 1 main real-touched "or land that, or the pins, in a change of its own" \
  "a test commit that stands in every pin's way is told the way out"
# Who declares a file is asked of the files a build reads: not of a
# `src/mod.rs`, not of a line inside the declaring file's own tests
# module, and of both crates where `src` holds two.
git checkout -q -b unread-parent main
printf '%s\n' '#[cfg(test)]' 'mod tests {' '#[cfg(test)]' 'mod bare;' '}' > src/mod.rs
commit 'test(src): a module of tests'
echo 'fn bare() { let _ = 1; }' > src/bare.rs
commit 'test(bare): the bare one says more'
add_test plain '#[test]'
commit 'test(src): pin that it is plain'
expect 1 main unread-parent "touches src/bare.rs, which isn't a test's alone" \
  "a file no build reads declares nothing for tests alone"
git checkout -q -b declared-in-tests main
printf '%s\n' '#[cfg(test)]' 'mod tests {' '#[cfg(test)]' 'mod real;' '}' '#[cfg(test)]' \
  'mod stand_in;' 'mod real;' > src/link/mod.rs
commit 'test(link): a module of tests'
echo 'pub fn real() { let _ = 1; }' > src/link/real.rs
commit 'test(link): the real one says more'
add_test plain '#[test]'
commit 'test(src): pin that it is plain'
expect 1 main declared-in-tests "touches src/link/real.rs, which isn't a test's alone" \
  "a line in the declaring file's tests module declares nothing for tests alone"
# A file's first line that opens `#!` with no attribute after it is
# none of Rust's, and a comment it seems to open is none: each
# reader of a whole file reads it so, as the reader of a change
# does. Read as code, with all below it a comment's, a tests module
# there would be no module, a stand-in its parent declares there
# code, a helper above a pin among the pin's own words, and a file
# that code there names for the compiler named by nothing.
git checkout -q -b banged-base main
mkdir src/shut data
printf '%s\n' '#!/bin/true /*' 'fn code() {}' '#[cfg(test)]' 'mod tests {' '    use super::*;' '}' \
  > src/banged.rs
printf '%s\n' '#!/bin/true /*' '#[cfg(test)]' 'mod stand_in;' > src/shut/mod.rs
echo 'pub fn fake() {}' > src/shut/stand_in.rs
printf '%s\n' '#!/bin/true /*' '#[allow(unused)]' 'fn helper() {}' > src/shut/tests.rs
echo 'rows' > data/rows.txt
printf '%s\n' '#!/bin/true /*' 'pub const ROWS: &str = include_str!("../data/rows.txt");' \
  > src/rows.rs
commit 'feat(src): files whose first line Rust drops'
git checkout -q -b banged-unit banged-base
printf '%s\n' '#!/bin/true /*' 'fn code() {}' '#[cfg(test)]' 'mod tests {' '    use super::*;' \
  '    #[test]' '    fn plain() {}' '}' > src/banged.rs
commit 'test(banged): pin that it is plain'
expect 0 banged-base banged-unit "the change, 1 pin, touches tests alone" \
  "a pin in the tests module of a file whose first line Rust drops is a pin"
git checkout -q -b banged-stand-in banged-base
echo 'pub fn fake() { let _ = 1; }' > src/shut/stand_in.rs
commit 'test(shut): the stand-in says more'
add_test plain '#[test]'
commit 'test(src): pin that it is plain'
expect 0 banged-base banged-stand-in "the change, 1 pin, touches tests alone" \
  "a file declared for tests alone below a first line Rust drops is a test's"
git checkout -q -b banged-helped banged-base
printf '%s\n' '#[test]' 'fn plain() {}' >> src/shut/tests.rs
commit 'test(shut): pin that it is plain'
printf '%s\n' '#!/bin/true /*' '#[allow(unused)]' 'fn helper() { let _ = 1; }' '#[test]' \
  'fn plain() {}' > src/shut/tests.rs
commit 'test(shut): the helper says more'
expect 0 banged-base banged-helped "the change, 1 pin, touches tests alone" \
  "a pin below a first line Rust drops is as its commit left it where a helper above it changed"
git checkout -q -b banged-named banged-base
echo 'more rows' > data/rows.txt
commit 'test(rows): the rows say more'
add_test plain '#[test]'
commit 'test(src): pin that it is plain'
expect 1 banged-base banged-named "touches data/rows.txt, which isn't a test's alone" \
  "a file that code below a first line Rust drops names sets every pin aside"
git checkout -q -b two-crates-base main
printf '%s\n' '#[cfg(test)]' 'mod shared;' >> src/lib.rs
printf '%s\n' 'mod shared;' 'fn main() {}' > src/main.rs
echo 'pub fn shared() {}' > src/shared.rs
commit 'feat(src): a binary beside the library'
git checkout -q -b two-crates two-crates-base
echo 'pub fn shared() { let _ = 1; }' > src/shared.rs
commit 'test(src): the shared one says more'
add_test plain '#[test]'
commit 'test(src): pin that it is plain'
expect 1 two-crates-base two-crates "touches src/shared.rs, which isn't a test's alone" \
  "a file one crate declares bare is code though the other declares it for tests"
# A lifetime named `r` before a quote opens no raw string:
git checkout -q -b lifetime-r main
unit '    use super::*;' "    m!('r\"\\\"\");" '    #[test]' '    fn plain() {}'
commit 'test(unit): pin that the unit is plain'
expect 0 main lifetime-r "the change, 1 pin, touches tests alone" \
  "a pin after a lifetime named r before a string is a pin"
git checkout -q -b lifetime-r-and-after main
unit '    use super::*;' "    m!('r\"\\\"\");" '    #[test]' '    fn plain() {}'
printf '%s\n' 'fn sneaked() {}' '// "' 'struct After;' 'impl After {' '}' >> src/unit.rs
commit 'test(unit): pin that the unit is plain'
expect 1 main lifetime-r-and-after "says it pins, but touches src/unit.rs" \
  "a pin commit that adds code after a module holding such a lifetime is judged"
# A pin that fails on main's code is told what the run said of it:
expect 1 main pin-red "  thread 'tests::holds' panicked: it held nothing here" \
  "a pin that fails on main's code is told the run's own words for it"

# More pins of 7 December 2026, each found by changing a line of the
# change after and seeing no case fail. A stand-in the crate's own
# file declares is a test's whole, and so is one a comment above
# declares bare:
git checkout -q -b lib-base main
printf '%s\n' '#[cfg(test)]' 'mod helper;' >> src/lib.rs
echo 'pub fn fake() {}' > src/helper.rs
commit 'feat(src): a stand-in the crate declares'
git checkout -q -b lib-stand-in lib-base
echo 'pub fn fake() { let _ = 1; }' > src/helper.rs
commit 'test(src): the stand-in says more'
add_test plain '#[test]'
commit 'test(src): pin that it is plain'
expect 0 lib-base lib-stand-in "the change, 1 pin, touches tests alone" \
  "a stand-in the crate's own file declares is a test's whole"
git checkout -q -b noted-base main
printf '%s\n' '/* once:' 'mod stand_in;' '*/' '#[cfg(test)]' 'mod stand_in;' 'mod real;' \
  > src/link/mod.rs
commit 'docs(link): say how it was'
git checkout -q -b noted-stand-in noted-base
echo 'pub fn fake() { let _ = 1; }' > src/link/stand_in.rs
commit 'test(link): the stand-in says more'
add_test plain '#[test]'
commit 'test(src): pin that it is plain'
expect 0 noted-base noted-stand-in "the change, 1 pin, touches tests alone" \
  "a stand-in a comment declares bare is a test's whole still"
# A fix that changes a file's code beside the test its change adds
# to the file's tests module leaves a pin a pin:
git checkout -q -b fix-beside main
unit '    use super::*;' '    #[test]' '    fn holds() {}'
commit 'test(unit): hold it'
printf '%s\n' 'fn code() { let _ = 1; }' '#[cfg(test)]' 'mod tests {' '    use super::*;' \
  '    #[test]' '    fn holds() {}' '}' > src/unit.rs
echo 'plain weak holds' > src/lib.rs
commit 'fix(unit): make it hold'
add_test plain '#[test]'
commit 'test(src): pin that it is plain'
expect 0 main fix-beside "1 red first, 1 pin that passed before." \
  "a fix to a file's code beside a test in its tests module leaves a pin a pin"
# As does a first tests module laid between two lines of code, under
# a blank line:
git checkout -q -b two-base main
printf '%s\n' 'fn one() {}' 'fn two() {}' > src/two.rs
commit 'feat(two): two of them'
git checkout -q -b module-between two-base
printf '%s\n' 'fn one() {}' '' '#[cfg(test)]' 'mod tests {' '    #[test]' '    fn plain() {}' '}' \
  'fn two() {}' > src/two.rs
commit 'test(two): pin that the two are plain'
expect 0 two-base module-between "the change, 1 pin, touches tests alone" \
  "a pin commit that lays a first tests module between lines of code pins"
# A test commit that changes a file's code stands in every pin's
# way, and a pin's commit that then touches the file's tests module
# alone is laid nothing of its own:
git checkout -q -b code-then-pin main
printf '%s\n' 'fn code() { let _ = 1; }' '#[cfg(test)]' 'mod tests {' '    use super::*;' '}' \
  > src/unit.rs
commit 'test(unit): the code says more'
printf '%s\n' 'fn code() { let _ = 1; }' '#[cfg(test)]' 'mod tests {' '    use super::*;' \
  '    #[test]' '    fn plain() {}' '}' > src/unit.rs
commit 'test(unit): pin that the unit is plain'
expect 1 main code-then-pin \
  "touches src/unit.rs, which isn't a test's alone, so every pin is judged" \
  "a test commit that changes a file's code sets a later pin in that file aside"
silent main code-then-pin "says it pins, but touches src/unit.rs" \
  "and the pin's own commit is laid nothing"
# A test red beside a pin that failed is said as red, and no more:
git checkout -q -b pin-red-beside pin-red
add_test waits '#[test]'
commit 'test(src): it waits'
silent main pin-red-beside "thread 'tests::waits' panicked" \
  "a test red beside a failed pin isn't said as the pin's"

# More of the change after, each written after it for a change to a
# line of the check that no case failed on. A line in the declaring
# file's tests module declares nothing where the file's own line
# reads as none this knows, and a file declared for tests and for
# all else is code:
git checkout -q -b in-base main
printf '%s\n' '// what the link holds' '#[cfg(test)]' 'mod stand_in;' \
  'pub(in crate::link) mod real;' > src/link/mod.rs
commit 'refactor(link): the real one is the folder'"'"'s'
git checkout -q -b in-tests in-base
printf '%s\n' '#[cfg(test)]' 'mod tests {' '#[cfg(test)]' 'mod real;' '}' \
  '// what the link holds' '#[cfg(test)]' 'mod stand_in;' 'pub(in crate::link) mod real;' \
  > src/link/mod.rs
commit 'test(link): a module of tests'
echo 'pub fn real() { let _ = 1; }' > src/link/real.rs
commit 'test(link): the real one says more'
add_test plain '#[test]'
commit 'test(src): pin that it is plain'
expect 1 in-base in-tests "touches src/link/real.rs, which isn't a test's alone" \
  "a line in a tests module declares nothing though no other line is read to"
git checkout -q -b both-base main
printf '%s\n' '#[cfg(test)]' 'mod stand_in;' '#[cfg(test)]' 'mod real;' '#[cfg(not(test))]' \
  'mod real;' > src/link/mod.rs
commit 'refactor(link): the real one is declared twice'
git checkout -q -b both-ways both-base
echo 'pub fn real() { let _ = 1; }' > src/link/real.rs
commit 'test(link): the real one says more'
add_test plain '#[test]'
commit 'test(src): pin that it is plain'
expect 1 both-base both-ways "touches src/link/real.rs, which isn't a test's alone" \
  "a file declared for tests and again for all else is code"
# A file Rust names is found from the folder of the file that names
# it:
git checkout -q -b example-base main
mkdir examples
echo 'const ROWS: &str = include_str!("rows.txt");' > examples/show.rs
echo 'rows' > examples/rows.txt
commit 'feat(examples): show the rows'
git checkout -q -b example-rows example-base
echo 'more rows' > examples/rows.txt
commit 'test(examples): more rows'
add_test plain '#[test]'
commit 'test(src): pin that it is plain'
expect 1 example-base example-rows "touches examples/rows.txt, which isn't a test's alone" \
  "a file Rust names beside itself, out of src, sets every pin aside"
# A git that can't search main's code is no search that found
# nothing:
real_git=$(command -v git)
mkdir "${work}/bin"
printf '#!%s\n' "${BASH}" > "${work}/bin/git"
cat >> "${work}/bin/git" << EOF
if [[ " \$* " == *" grep "*"-l "* ]]; then
  exit 128
fi
exec "${real_git}" "\$@"
EOF
chmod +x "${work}/bin/git"
PATH="${work}/bin:${PATH}" expect 2 main red "git couldn't search main's code" \
  "a search of main's code that fails can't be judged"
# What the run said of a failed pin is said in its first lines:
expect 1 main pin-red "    at step 11" "a failed pin is told the run's first lines for it"
silent main pin-red "    at step 12" "and no more than those"

# Pins of 7 December 2026, for what a council found no case held.
# What is said of a failed pin ends where libtest's list of the
# failed begins, however short what the run said under its name:
git checkout -q -b pin-red-brief pin-red
echo holds > brief
commit 'test(src): it says little'
expect 1 main pin-red-brief "  thread 'tests::holds' panicked: it held nothing here" \
  "a failed pin that said one line is told it"
silent main pin-red-brief "  failures:" "and nothing of the list of the failed under it"
silent main pin-red-brief "      tests::holds" "nor its own name there"
silent main pin-red-brief "lines the run said under it" "nor that any of it was cut"
# A `src/mod.rs` no build reads declares nothing, though it declares
# the file at its margin and the crate's own file doesn't:
git checkout -q -b unread-parent-bare main
printf '%s\n' '#[cfg(test)]' 'mod bare;' > src/mod.rs
commit 'test(src): a file no build reads'
echo 'fn bare() { let _ = 1; }' > src/bare.rs
commit 'test(bare): the bare one says more'
add_test plain '#[test]'
commit 'test(src): pin that it is plain'
expect 1 main unread-parent-bare "touches src/bare.rs, which isn't a test's alone" \
  "a file only a src/mod.rs declares for tests is code"
# Each way Rust names a file for the compiler is read: bytes, a file
# of Rust laid in, a module's own path, two on a line, a path with a
# `.` in it, and one that climbs past the top, which is the top's:
named=0
while read -r file words; do
  named=$((named + 1))
  git checkout -q -b "named-${named}" main
  # The last climbs to the repository's top, wherever the crate
  # lies, and the file it names lies there.
  [[ ${file} != OVER.md ]] || file=${crate_ups}${file}
  mkdir -p "$(dirname "${file}")"
  echo 'words' > "${file}"
  echo "${words}" >> src/tests.rs
  commit 'test(src): read it'
  add_test plain '#[test]'
  commit 'test(src): pin that it is plain'
  expect 1 main "named-${named}" "touches ${file}, which isn't a test's alone" \
    "a file named as ${words} sets every pin aside"
done << 'EOF'
BYTES.bin const BYTES: &[u8] = include_bytes!("../BYTES.bin");
made.inc include! { "../made.inc" }
inner.inc #![path = "../inner.inc"]
TWO.md const BOTH: (&str, &str) = (include_str!("../ONE.md"), include_str!("../TWO.md"));
near/rows.txt const ROWS: &str = include_str!("./../near/./rows.txt");
OVER.md const OVER: &str = include_str!("../../../OVER.md");
EOF
# A folder's README under `src` stands where Rust names it, and one
# under `benches` that nothing names leaves a pin a pin:
git checkout -q -b folder-note-named main
echo 'words' > src/link/README.md
echo 'const NOTE: &str = include_str!("link/README.md");' >> src/tests.rs
commit 'test(link): read what the folder holds'
add_test plain '#[test]'
commit 'test(src): pin that it is plain'
expect 1 main folder-note-named "touches src/link/README.md, which isn't a test's alone" \
  "a folder's README that Rust names sets every pin aside"
git checkout -q -b bench-note main
mkdir benches
echo 'words' > benches/README.md
commit 'test(benches): say what the folder holds'
add_test plain '#[test]'
commit 'test(src): pin that it is plain'
expect 0 main bench-note "0 red first, 1 pin that passed before." \
  "a folder's README under benches leaves a pin a pin"
# A file under a `tests` folder that a test's own lines name is a
# test's still: named from a file under `tests`, from one named
# `tests.rs`, from one built for tests alone, from a line straight
# under a `#[cfg(test)]` at the margin, and from a file's tests
# module:
git checkout -q -b kit-base main
mkdir tests
echo 'pub fn kit() {}' > tests/kit.rs
echo 'rows' > tests/rows.txt
printf '%s\n' '#[path = "kit.rs"]' 'mod kit;' > tests/uses.rs
printf '%s\n' '#[cfg(test)]' '#[path = "../tests/kit.rs"]' 'mod kit;' >> src/lib.rs
unit '    use super::*;' '    const ROWS: &str = include_str!("../tests/rows.txt");'
echo 'const ROWS: &str = include_str!("../tests/rows.txt");' >> src/tests.rs
echo 'const ROWS: &str = include_str!("../../tests/rows.txt");' >> src/link/stand_in.rs
commit 'feat(tests): a kit the tests share'
git checkout -q -b kit-more kit-base
echo 'pub fn kit() { let _ = 1; }' > tests/kit.rs
echo 'more rows' > tests/rows.txt
commit 'test(kit): the kit says more'
add_test plain '#[test]'
commit 'test(src): pin that it is plain'
expect 0 kit-base kit-more "the change, 1 pin, touches tests alone" \
  "a file under tests that a test's own lines name is a test's still"
# An attribute whose string wraps, a `;` at a line's end inside it or
# a blank line, and a name whose string stands two lines under it,
# are read whole where nothing changed them:
git checkout -q -b pin-wrapped main
printf '%s\n' '// tests' '#[should_panic(expected = "first;' '' 'second")]' '#[test]' \
  'fn plain() {}' > src/tests.rs
commit 'test(src): pin that it is plain'
expect 0 main pin-wrapped "the change, 1 pin, touches tests alone" \
  "a pin under an attribute whose string wraps is a pin"
git checkout -q -b named-under main
echo 'words' > UNDER.md
printf '%s\n' 'const UNDER: &str = include_str!(' '    // the words' '    "../UNDER.md"' ');' \
  >> src/tests.rs
commit 'test(src): read it'
add_test plain '#[test]'
commit 'test(src): pin that it is plain'
expect 1 main named-under "touches UNDER.md, which isn't a test's alone" \
  "a file named two lines under the macro sets every pin aside"

# What a council of 7 December 2026 found the check passed by. A
# file a commit reverted here had moved is under another name in
# main's code, where nobody judged what a `test` commit did to it:
git checkout -q -b engulfed-moved wide-base
git mv src/wide.rs src/wider.rs
printf '%s\n' 'fn code() {}' '#[cfg(test)]' 'mod tests {' '// one' '// two' '// three' '// four' \
  'fn helper() -> u8 { 1 }' '// five' '// six' '// seven' '// eight' '    use super::*;' '}' \
  > src/wider.rs
commit 'refactor(wide): the helper is for tests now, and wider'
printf '%s\n' 'fn code() {}' '#[cfg(test)]' 'mod tests {' '// one' '// two' '// three' '// four' \
  'fn helper() -> u8 { 2 }' '// five' '// six' '// seven' '// eight' '    use super::*;' '}' \
  > src/wider.rs
commit 'test(wide): the helper says more'
add_test plain '#[test]'
commit 'test(src): pin that it is plain'
expect 1 wide-base engulfed-moved \
  "touches src/wider.rs, which isn't a test's alone, so every pin is judged" \
  "code under a name a reverted commit gave it is code where the pin runs"
expect 1 wide-base engulfed-moved "or the name it goes by, isn't there." \
  "and the check says the file is read as main's code holds it"
# A character outside ASCII in quotes opens no string under an awk
# that counts bytes, whatever its length:
wide=0
for char in $'\303\251' $'\342\202\254' $'\360\237\230\200'; do
  wide=$((wide + 1))
  git checkout -q -b "wide-${wide}" main
  unit '    use super::*;' "    m!('${char}','\"');" '    #[test]' '    fn plain() {}'
  printf '%s\n' 'fn sneaked() {}' '// "' 'struct After;' 'impl After {' '}' >> src/unit.rs
  commit 'test(unit): pin that the unit is plain'
  LC_ALL=C expect 1 main "wide-${wide}" "says it pins, but touches src/unit.rs" \
    "code after a module holding a character of $((wide + 1)) bytes is seen by an awk of bytes"
done
# A file code names for the compiler is code wherever it lies: under
# a `tests` folder, as Rust or not, and where another line declares
# it for tests alone:
git checkout -q -b borrowed-base main
mkdir tests
echo 'pub fn kit() {}' > tests/kit.rs
echo 'rows' > tests/rows.txt
printf '%s\n' 'const ROWS: &str = include_str!("../tests/rows.txt");' '#[path = "../tests/kit.rs"]' \
  'mod kit;' '#[path = "link/stand_in.rs"]' 'mod borrowed;' >> src/bare.rs
commit 'feat(bare): the bare one borrows what the tests hold'
git checkout -q -b borrowed-rows borrowed-base
echo 'more rows' > tests/rows.txt
commit 'test(rows): more rows'
add_test plain '#[test]'
commit 'test(src): pin that it is plain'
expect 1 borrowed-base borrowed-rows "touches tests/rows.txt, which isn't a test's alone" \
  "a file under tests that code reads sets every pin aside"
git checkout -q -b borrowed-kit borrowed-base
echo 'pub fn kit() { let _ = 1; }' > tests/kit.rs
commit 'test(kit): the kit says more'
add_test plain '#[test]'
commit 'test(src): pin that it is plain'
expect 1 borrowed-base borrowed-kit "touches tests/kit.rs, which isn't a test's alone" \
  "a file of Rust under tests that code builds sets every pin aside"
git checkout -q -b borrowed-stand-in borrowed-base
echo 'pub fn fake() { let _ = 1; }' > src/link/stand_in.rs
commit 'test(link): the stand-in says more'
add_test plain '#[test]'
commit 'test(src): pin that it is plain'
expect 1 borrowed-base borrowed-stand-in \
  "touches src/link/stand_in.rs, which isn't a test's alone" \
  "a stand-in that code builds under another name sets every pin aside"
# An attribute whose string wraps is the pin's words whole, past a
# `;` at a line's end inside it and past a blank line:
git checkout -q -b pin-wrapped-ended pin-wrapped
printf '%s\n' '// tests' '#[should_panic(expected = "other;' '' 'second")]' '#[test]' \
  'fn plain() {}' > src/tests.rs
commit 'test(src): it says another thing'
expect 1 main pin-wrapped-ended "isn't as that commit left it" \
  "a pin whose wrapped attribute changed above a line's end in its string is seen rewritten"
git checkout -q -b pin-wrapped-blank main
printf '%s\n' '// tests' '#[should_panic(expected = "first' '' 'second")]' '#[test]' \
  'fn plain() {}' > src/tests.rs
commit 'test(src): pin that it is plain'
printf '%s\n' '// tests' '#[should_panic(expected = "other' '' 'second")]' '#[test]' \
  'fn plain() {}' > src/tests.rs
commit 'test(src): it says another thing'
expect 1 main pin-wrapped-blank "isn't as that commit left it" \
  "a pin whose wrapped attribute changed above a blank line in its string is seen rewritten"
# A name with no string within its three lines names a file nobody
# can say, so every pin is set aside and the line is said:
git checkout -q -b named-far-base main
printf '%s\n' 'const FAR: &str = include_str!(' '    // one' '    // two' '    "far.txt"' ');' \
  >> src/bare.rs
echo 'words' > src/far.txt
commit 'feat(bare): read what is far'
git checkout -q -b named-far named-far-base
add_test plain '#[test]'
commit 'test(src): pin that it is plain'
expect 1 named-far-base named-far \
  "src/bare.rs line 2 of main's code here names a file for the compiler with no string" \
  "a name whose string stands too far under it sets every pin aside"
# So does a name whose file ends before a string comes, and one
# with another name under it before any string, whose string was
# taken for the first's:
git checkout -q -b named-last-base main
printf '%s\n' 'const LAST: &str = include_str!(' '    // said elsewhere' >> src/bare.rs
commit 'feat(bare): read what is said elsewhere'
git checkout -q -b named-last named-last-base
add_test plain '#[test]'
commit 'test(src): pin that it is plain'
expect 1 named-last-base named-last \
  "src/bare.rs line 2 of main's code here names a file for the compiler with no string" \
  "a name whose file ends before its string sets every pin aside"
git checkout -q -b named-twice-base main
printf '%s\n' 'const ONE: &str = include_str!(' '    // said elsewhere' \
  'const TWO: &str = include_str!("near.txt");' >> src/bare.rs
echo 'words' > src/near.txt
commit 'feat(bare): read two'
git checkout -q -b named-twice named-twice-base
add_test plain '#[test]'
commit 'test(src): pin that it is plain'
expect 1 named-twice-base named-twice \
  "src/bare.rs line 2 of main's code here names a file for the compiler with no string" \
  "a name with another under it before any string sets every pin aside"
# Asked only what a commit's Rust names, each such line is said of
# the commit named, whatever is checked out, with no change to judge
# and no cargo to run; a commit with none ends well, saying so, and
# one asked of no commit is told to name one:
RED_FIRST_CARGO="${work}/no-such-cargo" expect 1 --reads named-far-base \
  "src/bare.rs line 2 names a file for the compiler with no string on that line or the two" \
  "asked what a commit's Rust names, a name whose string stands too far under it is said"
expect 1 --reads named-last-base \
  "src/bare.rs line 2 names a file for the compiler with no string on that line or the two" \
  "asked what a commit's Rust names, a name whose file ends before its string is said"
expect 1 --reads named-twice-base \
  "src/bare.rs line 2 names a file for the compiler with no string on that line or the two" \
  "asked what a commit's Rust names, a name with another under it before any string is said"
RED_FIRST_CARGO="${work}/no-such-cargo" expect 0 --reads main \
  "No line of Rust at" \
  "asked what a commit's Rust names, one that names no file ends well, whatever is checked out"
expect 1 --reads "" "Name the commit: red-first.sh BASE HEAD | red-first.sh --reads COMMIT" \
  "asked what a commit's Rust names of no commit, it says how it is asked"
# A string that stands before a second name on its line is the
# first name's own, and each is read:
git checkout -q -b named-beside-base main
printf '%s\n' 'const ONE: &str = include_str!(' \
  '    "one.txt"); const TWO: &str = include_str!("../tests/two.txt");' >> src/bare.rs
mkdir -p tests
echo 'words' > src/one.txt
echo 'words' > tests/two.txt
commit 'feat(bare): read two on a line'
git checkout -q -b named-beside named-beside-base
add_test plain '#[test]'
commit 'test(src): pin that it is plain'
expect 0 named-beside-base named-beside "the change, 1 pin, touches tests alone" \
  "a string before a second name on its line is the first name's"
expect 0 --reads named-beside-base "No line of Rust at" \
  "asked what a commit's Rust names, one whose every name has its string ends well"
git checkout -q -b named-beside-touched named-beside-base
echo 'more words' > tests/two.txt
commit 'test(two): more words'
add_test plain '#[test]'
commit 'test(src): pin that it is plain'
expect 1 named-beside-base named-beside-touched \
  "touches tests/two.txt, which isn't a test's alone" \
  "and the second name on the line is read too"
# What only looks like a comment hides no name: a `//` in a string,
# one in a string that wraps onto the name's line, and a block
# comment that closes before the name or opens after it, closed on
# that line or not; nor does a `//` after the name, or a string
# after it that wraps on. Each file lies under tests, where only code's
# reading it makes it more than a test's.
git checkout -q -b named-past-base main
printf '%s\n' \
  'const WEB: &str = "https://example.test"; const A: &str = include_str!("../tests/a.txt");' \
  'const WRAPS: &str = "one' '// two"; const B: &str = include_str!("../tests/b.txt");' \
  '/* three */ const C: &str = include_str!("../tests/c.txt");' \
  'const D: &str = include_str!("../tests/d.txt"); /* four */' \
  'const E: &str = include_str!("../tests/e.txt"); /* five' '   six */' \
  'const F: &str = include_str!("../tests/f.txt"); // seven' \
  'const G: &str = concat!(include_str!("../tests/g.txt"), "eight' '   nine");' >> src/bare.rs
mkdir -p tests
for past in a b c d e f g; do
  echo 'words' > "tests/${past}.txt"
done
commit 'feat(bare): read seven past what looks like a comment'
for past in a b c d e f g; do
  git checkout -q -b "named-past-${past}" named-past-base
  echo 'more words' > "tests/${past}.txt"
  commit "test(${past}): more words"
  add_test plain '#[test]'
  commit 'test(src): pin that it is plain'
  expect 1 named-past-base "named-past-${past}" \
    "touches tests/${past}.txt, which isn't a test's alone" \
    "a name past what only looks like a comment is read (${past})"
done
# A name in a comment names nothing for the compiler: one with no
# string sets no pin aside, and the file one names there is no code's.
git checkout -q -b named-in-prose-base main
printf '%s\n' '// Read with include_str!( once the build knows where.' \
  '/// As include_str!("../tests/near.txt") would.' '/* or include_bytes!(' \
  '   include_str!("../tests/near.txt") as one wholly within would,' \
  '   "../tests/near.txt") */ const NEAR: usize = 1;' >> src/bare.rs
mkdir -p tests
echo 'words' > tests/near.txt
commit 'feat(bare): say what could be read'
git checkout -q -b named-in-prose named-in-prose-base
add_test plain '#[test]'
commit 'test(src): pin that it is plain'
expect 0 named-in-prose-base named-in-prose "the change, 1 pin, touches tests alone" \
  "a name in a comment, with no string, sets no pin aside"
git checkout -q -b named-in-prose-touched named-in-prose-base
echo 'more words' > tests/near.txt
commit 'test(near): more words'
add_test plain '#[test]'
commit 'test(src): pin that it is plain'
expect 0 named-in-prose-base named-in-prose-touched "the change, 1 pin, touches tests alone" \
  "and a file a comment names is no code's"
# A name with another beside it on its line before any string names
# a file nobody can say, as one with another under it does:
git checkout -q -b named-abreast-base main
printf '%s\n' \
  'const ONE: &str = include_str!(concat!()); const TWO: &str = include_str!("near.txt");' \
  >> src/bare.rs
echo 'words' > src/near.txt
commit 'feat(bare): read two abreast'
git checkout -q -b named-abreast named-abreast-base
add_test plain '#[test]'
commit 'test(src): pin that it is plain'
expect 1 named-abreast-base named-abreast \
  "src/bare.rs line 2 of main's code here names a file for the compiler with no string" \
  "a name with another beside it before any string sets every pin aside"
# A git that can't show a file that names others stops the run,
# whichever of them it is:
git checkout -q -b unshown example-base
echo 'words' > NOTE.md
echo 'const NOTE: &str = include_str!("../NOTE.md");' >> src/tests.rs
commit 'test(src): read the note'
add_test plain '#[test]'
commit 'test(src): pin that it is plain'
mkdir "${work}/bin-show"
printf '#!%s\n' "${BASH}" > "${work}/bin-show/git"
cat >> "${work}/bin-show/git" << EOF
if [[ " \$* " == *" show "*":./examples/show.rs "* ]]; then
  exit 128
fi
exec "${real_git}" "\$@"
EOF
chmod +x "${work}/bin-show/git"
PATH="${work}/bin-show:${PATH}" expect 2 example-base unshown \
  "git couldn't read examples/show.rs as main's code holds it" \
  "a naming file git can't show, though not the last, can't be judged"
# What the run said of a failed pin is cut to twelve lines and says
# so: from the line it panicked on, the last twelve where fewer
# stand from there, and the first twelve where it never panicked:
expect 1 main pin-red \
  "  (From the one it panicked on, 12 of the 14 lines the run said under it.)" \
  "a failed pin is told how much of the run's words was cut"
git checkout -q -b pin-red-chatty pin-red
echo holds > chatty
commit 'test(src): it says much first'
expect 1 main pin-red-chatty \
  "  (From the one it panicked on, 12 of the 27 lines the run said under it.)" \
  "a failed pin that said much first is told from its panic"
expect 1 main pin-red-chatty "    at step 11" "eleven lines under the panic among them"
silent main pin-red-chatty "    said 12" "and none of what it said before"
git checkout -q -b pin-red-late pin-red-chatty
echo holds > brief
commit 'test(src): and little after'
expect 1 main pin-red-late "  (The last 12 of the 14 lines the run said under it.)" \
  "a failed pin whose panic is its last line is told the last twelve"
expect 1 main pin-red-late "    said 3" "from the third"
silent main pin-red-late "    said 2" "and not the second"
expect 1 main pin-red-late "  thread 'tests::holds' panicked: it held nothing here" \
  "to the panic"
git checkout -q -b pin-red-erring pin-red-chatty
echo holds > erring
commit 'test(src): and it never panics'
expect 1 main pin-red-erring "  (The first 12 of the 27 lines the run said under it.)" \
  "a failed pin that never panicked is told the first twelve"
expect 1 main pin-red-erring "    said 12" "to the twelfth"
silent main pin-red-erring "    said 13" "and no further"

# Cases of 7 December 2026 that a changed line of the check asked
# for, each written after changing the line and seeing none fail. A
# `;` at a line's end inside a wrapped string, with no blank line
# beside it, ends no code; nor does one in a comment after the line
# the string closes on:
git checkout -q -b pin-wrapped-semi main
printf '%s\n' '// tests' '#[should_panic(expected = "first;' 'second")]' '#[test]' \
  'fn plain() {}' > src/tests.rs
commit 'test(src): pin that it is plain'
printf '%s\n' '// tests' '#[should_panic(expected = "other;' 'second")]' '#[test]' \
  'fn plain() {}' > src/tests.rs
commit 'test(src): it says another thing'
expect 1 main pin-wrapped-semi "isn't as that commit left it" \
  "a pin whose wrapped attribute changed above a line's end alone is seen rewritten"
git checkout -q -b pin-wrapped-noted main
printf '%s\n' '// tests' '#[should_panic(expected = "first' 'second")] // why;' '#[test]' \
  'fn plain() {}' > src/tests.rs
commit 'test(src): pin that it is plain'
printf '%s\n' '// tests' '#[should_panic(expected = "other' 'second")] // why;' '#[test]' \
  'fn plain() {}' > src/tests.rs
commit 'test(src): it says another thing'
expect 1 main pin-wrapped-noted "isn't as that commit left it" \
  "a pin whose wrapped attribute closes before a comment is seen rewritten"
# While a line that closes a string and then ends its code parts a
# pin from what stands above:
git checkout -q -b pin-under-wrapped main
printf '%s\n' '// tests' '#[doc = "first' 'second"] fn other() {}' '#[test]' 'fn plain() {}' \
  > src/tests.rs
commit 'test(src): pin that it is plain'
printf '%s\n' '// tests' '#[doc = "other' 'second"] fn other() {}' '#[test]' 'fn plain() {}' \
  > src/tests.rs
commit 'test(src): the other says another thing'
expect 0 main pin-under-wrapped "the change, 1 pin, touches tests alone" \
  "a pin under an item whose wrapped string changed is a pin still"
# A file of tests is one under any `tests` folder or named
# `tests.rs` wherever it lies, in what it names as in what it is:
git checkout -q -b kit-deep-base kit-base
mkdir src/link/tests
echo 'const ROWS: &str = include_str!("../../../tests/rows.txt");' > src/link/tests/uses.rs
echo 'const ROWS: &str = include_str!("tests/rows.txt");' > tests.rs
commit 'feat(tests): more of them read the rows'
git checkout -q -b kit-deep kit-deep-base
echo 'more rows' > tests/rows.txt
commit 'test(rows): more rows'
add_test plain '#[test]'
commit 'test(src): pin that it is plain'
expect 0 kit-deep-base kit-deep "the change, 1 pin, touches tests alone" \
  "a file that tests in a deeper folder and at the top name is a test's still"
# Only a `#[cfg(test)]` at the margin makes the line under it a
# test's own; under one set in, the name is code's:
git checkout -q -b borrowed-inner-base main
mkdir tests
echo 'rows' > tests/rows.txt
printf '%s\n' 'mod inner {' '    #[cfg(test)]' \
  '    const ROWS: &str = include_str!("../tests/rows.txt");' '}' >> src/bare.rs
commit 'feat(bare): an inner module reads the rows'
git checkout -q -b borrowed-inner borrowed-inner-base
echo 'more rows' > tests/rows.txt
commit 'test(rows): more rows'
add_test plain '#[test]'
commit 'test(src): pin that it is plain'
expect 1 borrowed-inner-base borrowed-inner "touches tests/rows.txt, which isn't a test's alone" \
  "a file named under a cfg(test) set in from the margin is code's"
# A `test` commit that takes a test's file away touches no code:
git checkout -q -b kit-gone kit-base
git rm -q tests/uses.rs
commit 'test(kit): nothing uses it that way'
add_test plain '#[test]'
commit 'test(src): pin that it is plain'
expect 0 kit-base kit-gone "the change, 1 pin, touches tests alone" \
  "a test's file a test commit removed leaves a pin a pin"
# Nor does a test's file one `test` commit adds and a later one
# renames or takes away: main's code here doesn't hold it under the
# name the first gave it, and no commit reverted here moved it.
git checkout -q -b cases-renamed main
mkdir -p tests
echo '// cases' > tests/first.rs
commit 'test(first): cases of their own'
git mv tests/first.rs tests/second.rs
commit 'test(first): under a truer name'
add_test plain '#[test]'
commit 'test(src): pin that it is plain'
expect 0 main cases-renamed "0 red first, 1 pin that passed before." \
  "a test's file a later test commit renamed leaves a pin a pin"
git checkout -q -b cases-dropped main
mkdir -p tests
echo '// cases' > tests/first.rs
commit 'test(first): cases of their own'
git rm -q tests/first.rs
commit 'test(first): they go again'
add_test plain '#[test]'
commit 'test(src): pin that it is plain'
expect 0 main cases-dropped "the change, 1 pin, touches tests alone" \
  "a test's file a later test commit took away leaves a pin a pin"
# Not where any commit that is no `test` commit laid the path or
# took it away, though `test` commits did so after it: reverted
# here, a taking away lays the file again as a `test` commit left
# it, and a move carries that into main's code under another name.
git checkout -q -b rode-past main
mkdir -p tests
git mv src/lib.rs tests/lib.rs
commit 'refactor(lib): the root moves'
echo 'plain weak calm still carried' > tests/lib.rs
commit 'test(lib): it says more'
git rm -q tests/lib.rs
commit 'refactor(lib): and goes'
mkdir -p tests
echo '// nothing' > tests/lib.rs
commit 'test(lib): a file of that name'
git rm -q tests/lib.rs
commit 'test(lib): and it goes again'
add_test carried '#[test]'
commit 'test(src): pin that it is carried'
expect 1 main rode-past "touches tests/lib.rs, which isn't a test's alone" \
  "a file a reverted commit lays again under a test's add and delete sets every pin aside"
git checkout -q -b rode-wide wide-base
mkdir -p tests
git mv src/wide.rs tests/wide.rs
commit 'refactor(wide): it lies with the tests'
printf '%s\n' 'fn code() {}' '#[cfg(test)]' 'mod tests {' '// one' '// two' '// three' '// four' \
  'fn helper() -> u8 { 2 }' '// five' '// six' '// seven' '// eight' '    use super::*;' '}' \
  > tests/wide.rs
commit 'test(wide): the helper says more'
git mv tests/wide.rs src/wide.rs
commit 'refactor(wide): and back'
mkdir -p tests
echo '// cases' > tests/wide.rs
commit 'test(wide): a file of that name'
git rm -q tests/wide.rs
commit 'test(wide): and it goes again'
add_test plain '#[test]'
commit 'test(src): pin that it is plain'
expect 1 wide-base rode-wide "touches tests/wide.rs, which isn't a test's alone" \
  "a file a reverted commit moved there and back under a test's add and delete sets every pin aside"
# Nor where one that is no `test` commit laid the path before the
# `test` commit that changed it, whoever took it away:
git checkout -q -b laid-by-code main
mkdir -p tests
echo '// cases' > tests/laid.rs
commit 'feat(laid): a file for cases'
echo '// more' >> tests/laid.rs
commit 'test(laid): it says more'
git rm -q tests/laid.rs
commit 'test(laid): and it goes'
add_test plain '#[test]'
commit 'test(src): pin that it is plain'
expect 1 main laid-by-code "touches tests/laid.rs, which isn't a test's alone" \
  "a file a reverted commit laid, changed and dropped by test commits, sets every pin aside"
# Where a commit that is no `test` commit laid it again after, the
# file is there only by a commit reverted here, and stands as before:
git checkout -q -b cases-laid-again cases-dropped
mkdir -p tests
echo '// cases, again' > tests/first.rs
commit 'feat(first): the cases come back'
expect 1 main cases-laid-again "touches tests/first.rs, which isn't a test's alone" \
  "a test's file a commit reverted here laid again sets every pin aside"
# A `test` commit that takes a file of code away touches code, though
# an earlier one of the change touched that file's tests alone:
git checkout -q -b code-gone main
unit '    use super::*;' '    // more'
commit 'test(unit): more in its tests'
git rm -q src/unit.rs
commit 'test(unit): and the file goes'
add_test plain '#[test]'
commit 'test(src): pin that it is plain'
expect 1 main code-gone "touches src/unit.rs, which isn't a test's alone" \
  "a file of code a test commit removed sets every pin aside"
# Twelve lines said of a failed pin are said whole, and thirteen
# are cut by one:
git checkout -q -b pin-red-twelve pin-red
echo 11 > steps
commit 'test(src): it says twelve lines'
expect 1 main pin-red-twelve "    at step 11" "a failed pin that said twelve lines is told all"
silent main pin-red-twelve "lines the run said under it" "and of no cut"
git checkout -q -b pin-red-thirteen pin-red
echo 12 > steps
commit 'test(src): it says thirteen lines'
expect 1 main pin-red-thirteen \
  "  (From the one it panicked on, 12 of the 13 lines the run said under it.)" \
  "a failed pin that said thirteen lines is told twelve were kept"
silent main pin-red-thirteen "    at step 12" "and not the thirteenth"
# A panic said as a newer libtest says it is found, and the first
# of two is the one told from:
git checkout -q -b pin-red-located pin-red-chatty
echo holds > located
commit 'test(src): and it says where'
expect 1 main pin-red-located \
  "  (From the one it panicked on, 12 of the 30 lines the run said under it.)" \
  "a failed pin whose panic names a place is told from it"
expect 1 main pin-red-located "  thread 'tests::holds' panicked at src/tests.rs:1:1:" \
  "the first panic first"
silent main pin-red-located "again as it fell" "and nothing of the second"
# What a council of 7 December 2026 found the check passed by, again.
# A file a reverted commit moved onto a name a `test` commit had laid
# and a reverted one dropped is in main's code here under both names:
# the test's file as first laid, and the code's as a later `test`
# commit rewrote it, which no commit's own reading finds.
git checkout -q -b laid-anew main
mkdir -p tests
echo '// cases' > tests/lib.rs
commit 'test(lib): cases of their own'
git rm -q tests/lib.rs
commit 'refactor(lib): they go'
mkdir -p tests
git mv src/lib.rs tests/lib.rs
commit 'refactor(lib): the root moves'
echo 'plain weak calm still carried' > tests/lib.rs
commit 'test(lib): it says more'
add_test carried '#[test]'
commit 'test(src): pin that it is carried'
expect 1 main laid-anew \
  "commit reverted, holds src/lib.rs other than BASE does and other than as a test's alone" \
  "code a reverted move carried a test commit's work into, under a name a test laid, is no pin's"
# So where BASE held the test's file a reverted commit dropped:
git checkout -q -b held-anew kit-base
git rm -q tests/uses.rs
commit 'refactor(kit): nothing uses it that way'
git mv src/lib.rs tests/uses.rs
commit 'refactor(lib): the root moves'
echo 'plain weak calm still carried' > tests/uses.rs
commit 'test(lib): it says more'
add_test carried '#[test]'
commit 'test(src): pin that it is carried'
expect 1 kit-base held-anew \
  "commit reverted, holds src/lib.rs other than BASE does and other than as a test's alone" \
  "nor under a name BASE held"
silent main code-gone "every commit that is no \`test\` commit reverted, holds" \
  "and where a commit is named for touching code, main's code here is asked no more"
# A writer's own settings change no answer. A commit reverted here
# that renamed a test's file laid the path it has since, and a git
# set to follow a lone path through its moves reads that as no
# laying, and finds only the `test` commit that laid the old name.
git checkout -q -b cases-moved main
mkdir -p tests
echo '// cases' > tests/first.rs
commit 'test(first): cases of their own'
git mv tests/first.rs tests/second.rs
commit 'refactor(first): under a truer name'
echo '// more' >> tests/second.rs
commit 'test(first): more of them'
add_test plain '#[test]'
commit 'test(src): pin that it is plain'
expect 1 main cases-moved "touches tests/second.rs, which isn't a test's alone" \
  "a test's file a reverted commit renamed sets every pin aside"
printf '%s\n' '[log]' '  follow = true' > "${work}/follows"
GIT_CONFIG_GLOBAL="${work}/follows" expect 1 main cases-moved \
  "touches tests/second.rs, which isn't a test's alone" \
  "and under a git set to follow a path's moves"
# A path git quotes whatever it is told is no file to pass over:
git checkout -q -b quoted-code main
echo 'fn code() {}' > 'src/li"b.rs'
commit 'test(lib): code under a name git quotes'
add_test plain '#[test]'
commit 'test(src): pin that it is plain'
expect 1 main quoted-code 'li\"b.rs", which isn'"'"'t a test'"'"'s alone' \
  "code under a name git quotes sets every pin aside"
# Wherever it lies: a test's own file under such a name is unread
# too, and its writer is told to name it otherwise.
git checkout -q -b quoted-test main
mkdir -p tests
echo 'rows' > 'tests/ro"ws.txt'
commit 'test(lib): rows under a name git quotes'
add_test plain '#[test]'
commit 'test(src): pin that it is plain'
expect 1 main quoted-test "give the file a name that holds no quote, no backslash" \
  "a test's file under a name git quotes sets every pin aside, and is told the way out"

# Nor does a tool a writer has git hand its patches to, by a setting
# or by the shell's, nor one that reads a file its own way, nor an
# attribute that calls Rust no text, as a head itself can lay: each
# hid every test a change adds, and the check said there were none.
printf '#!%s\nexit 0\n' "${BASH}" > "${work}/differ"
chmod +x "${work}/differ"
GIT_EXTERNAL_DIFF="${work}/differ" expect 1 main green "prove nothing of HEAD's change: weak" \
  "a tool the shell has git hand patches to hides no test"
printf '%s\n' '[diff]' "  external = ${work}/differ" > "${work}/differs"
GIT_CONFIG_GLOBAL="${work}/differs" expect 1 main green \
  "prove nothing of HEAD's change: weak" \
  "nor one a writer's settings name"
echo '*.rs diff=hush' > "${work}/attributes"
printf '%s\n' '[core]' "  attributesFile = ${work}/attributes" '[diff "hush"]' \
  "  textconv = ${work}/differ" > "${work}/reads"
GIT_CONFIG_GLOBAL="${work}/reads" expect 1 main green \
  "prove nothing of HEAD's change: weak" \
  "nor one that reads a file of Rust its own way"
git checkout -q -b untexted green
echo '*.rs -diff' > .gitattributes
commit 'chore: call Rust no text'
expect 1 main untexted "prove nothing of HEAD's change: weak" \
  "an attribute a head lays that calls Rust no text hides no test"
# A git that fails listing what a commit touched has not said it
# touched tests alone, so nothing is judged.
git checkout -q -b listed main
add_test plain '#[test]'
commit 'test(src): pin that it is plain'
expect 0 main listed "pin, not run here: plain" "a pin alone is a pin"
mkdir "${work}/bin-list"
cat > "${work}/bin-list/git" << EOF
#!${BASH}
if [[ " \$* " == *" diff --no-renames --name-only "* && " \$* " != *" -- "* ]]; then
  echo "fatal: the objects can't be read" >&2
  exit 128
fi
exec "${real_git}" "\$@"
EOF
chmod +x "${work}/bin-list/git"
PATH="${work}/bin-list:${PATH}" expect 2 main listed "git couldn't list what changed" \
  "a git that fails listing what a commit touched counts no pin"
# Nor has one that fails showing what a pin's commit added said the
# pin stands as its commit left it.
mkdir "${work}/bin-unshown"
cat > "${work}/bin-unshown/git" << EOF
#!${BASH}
if [[ " \$* " == *" diff "*" :(literal)"* && " \$* " != *" --no-renames "* ]]; then
  echo "fatal: the objects can't be read" >&2
  exit 128
fi
exec "${real_git}" "\$@"
EOF
chmod +x "${work}/bin-unshown/git"
PATH="${work}/bin-unshown:${PATH}" expect 2 main listed "git couldn't list what changed" \
  "nor one that fails showing what a pin's commit added"
# Nor one that fails listing the Rust a pin's commit touched.
mkdir "${work}/bin-unlisted"
cat > "${work}/bin-unlisted/git" << EOF
#!${BASH}
if [[ " \$* " == *" diff --no-renames --name-only "*" -- "* ]]; then
  echo "fatal: the objects can't be read" >&2
  exit 128
fi
exec "${real_git}" "\$@"
EOF
chmod +x "${work}/bin-unlisted/git"
PATH="${work}/bin-unlisted:${PATH}" expect 2 main listed "git couldn't list what changed" \
  "nor one that fails listing the Rust a pin's commit touched"
# And a tool git hands patches to hides nothing of a pin: what its
# commit adds, what that touches out of its tests, and whether the
# pin stands as it was left.
GIT_EXTERNAL_DIFF="${work}/differ" expect 0 main listed "pin, not run here: plain" \
  "a pin read under a tool git hands patches to is still a pin"
GIT_EXTERNAL_DIFF="${work}/differ" expect 0 main unit-first \
  "the change, 1 pin, touches tests alone" \
  "one put among a file's tests is still read as among them"
GIT_EXTERNAL_DIFF="${work}/differ" expect 1 main pin-above \
  "says it pins, but touches src/unit.rs, which isn't a test's alone" \
  "one whose commit changes code above its tests is still judged"
GIT_EXTERNAL_DIFF="${work}/differ" expect 1 main pin-rewritten "isn't as that commit left it" \
  "and one a fix rewrote is still said"

# Nor does what a writer's shell holds for git bend what is read: a
# path asked for matched by its letters alone, or a star stopped at a
# folder's edge, left no file of Rust to read, and lines kept either
# side of a change set a pin among its file's tests aside.
GIT_LITERAL_PATHSPECS=1 expect 1 main green "prove nothing of HEAD's change: weak" \
  "a shell that has git match a path by its letters alone hides no test"
GIT_GLOB_PATHSPECS=1 expect 1 main green "prove nothing of HEAD's change: weak" \
  "nor one that has it stop a star at a folder's edge"
GIT_NOGLOB_PATHSPECS=1 expect 1 main green "prove nothing of HEAD's change: weak" \
  "nor one that has it read no pattern"
GIT_DIFF_OPTS=--unified=5 expect 0 main unit-first \
  "the change, 1 pin, touches tests alone" \
  "lines the shell has git keep either side of a change set no pin aside"
# Nor one that has it match a path whatever its case, which read a
# file that is no Rust as Rust.
git checkout -q -b shouted main
mkdir notes
printf '%s\n' '#[test]' 'fn shouted() {}' > notes/CASES.RS
commit 'docs: cases, shouted'
GIT_ICASE_PATHSPECS=1 expect 0 main shouted "HEAD adds no test over BASE" \
  "nor one that has it match a path whatever its case"
# Nor a git set to pair a new file with one it copies: the copy's
# tests are new by name, and read as added.
git checkout -q -b copied green
cp src/tests.rs src/twin.rs
echo '// and more' >> src/tests.rs
commit 'test(src): the tests again, under another name'
expect 1 green copied "prove nothing of HEAD's change: weak" \
  "a file that copies another's tests adds them"
printf '%s\n' '[diff]' '  renames = copies' > "${work}/copies"
GIT_CONFIG_GLOBAL="${work}/copies" expect 1 green copied \
  "prove nothing of HEAD's change: weak" \
  "and under a git set to pair a file with its copy"
# And a file is paired with the one it was renamed from, whatever
# git is set to: the tests it carried over are not read as added.
git checkout -q -b renamed green
git mv src/tests.rs src/twin.rs
echo '// and more' >> src/twin.rs
commit 'refactor(src): the tests, under another name'
expect 0 green renamed "HEAD adds no test over BASE" \
  "a file renamed carries its tests over, and adds none"
printf '%s\n' '[diff]' '  renames = false' > "${work}/unpaired"
GIT_CONFIG_GLOBAL="${work}/unpaired" expect 0 green renamed \
  "HEAD adds no test over BASE" \
  "and under a git set to pair no file with the one it was"
# Nor one set to colour all it says, which named no file as it is.
printf '%s\n' '[color]' '  ui = always' > "${work}/coloured"
GIT_CONFIG_GLOBAL="${work}/coloured" expect 0 main red "red: holds" \
  "a git set to colour all it says changes no verdict"
GIT_CONFIG_GLOBAL="${work}/coloured" expect 1 main climbed-beside \
  "touches PROTOCOL.md, which isn't a test's alone" \
  "nor what file Rust names for the compiler to read"
# An attribute a head lays reaches every read, a pin's among them.
git checkout -q -b untexted-pin unit-first
echo '*.rs -diff' > .gitattributes
commit 'chore: call Rust no text'
expect 0 main untexted-pin "0 red first, 1 pin that passed before." \
  "an attribute that calls Rust no text sets no pin among its file's tests aside"
# A name is read whole, a space at its end with it: one that is the
# tests' own file's but for that space is code as any under `src`.
git checkout -q -b spaced main
echo 'fn code() {}' > 'src/tests.rs '
commit 'test(lib): a file named as the tests are, but for a space'
add_test plain '#[test]'
commit 'test(src): pin that it is plain'
expect 1 main spaced "touches src/tests.rs , which isn't a test's alone" \
  "a name that ends in a space is read whole"
# So is a folder's that opens with one: a pin under it that a fix
# rewrote is still read there, and said.
git checkout -q -b led main
mkdir ' src'
printf '%s\n' '// tests' '#[test]' 'fn plain() {}' > ' src/tests.rs'
commit 'test(src): pin that it is plain'
printf '%s\n' '// tests' '#[test]' 'fn plain() {' '    let _ = 1;' '}' > ' src/tests.rs'
echo 'plain weak more' > src/lib.rs
commit 'fix(src): more, and the pin rewritten'
expect 1 main led "isn't as that commit left it" \
  "a pin in a folder whose name opens with a space is read where it lies"
# A pin whose own commit brings a file under a name git quotes is
# told the way out as well.
git checkout -q -b quoted-own main
mkdir -p tests
echo 'rows' > 'tests/ro"ws.txt'
add_test plain '#[test]'
commit 'test(src): pin that it is plain, rows beside'
expect 1 main quoted-own "give the file a name that holds no quote, no backslash" \
  "a pin whose own commit brings a file git quotes is told the way out"
# A git that fails showing what a commit changed in one file has not
# said the commit touched code there, and one that fails showing
# what a change or a commit adds has named no test: nothing is
# judged, and the run says so.
mkdir "${work}/bin-hunks"
cat > "${work}/bin-hunks/git" << EOF
#!${BASH}
if [[ " \$* " == *" diff "*" --no-renames "*" :(literal)"* ]]; then
  echo "fatal: the objects can't be read" >&2
  exit 128
fi
exec "${real_git}" "\$@"
EOF
chmod +x "${work}/bin-hunks/git"
PATH="${work}/bin-hunks:${PATH}" expect 2 main unit-first "git couldn't list what changed" \
  "a git that fails showing what a commit changed in a file blames no pin"
mkdir "${work}/bin-found"
cat > "${work}/bin-found/git" << EOF
#!${BASH}
if [[ " \$* " == *" diff "*" -- *.rs "* && " \$* " != *" --name-only "* ]]; then
  echo "fatal: the objects can't be read" >&2
  exit 128
fi
exec "${real_git}" "\$@"
EOF
chmod +x "${work}/bin-found/git"
PATH="${work}/bin-found:${PATH}" expect 2 main listed "git couldn't list what changed" \
  "nor one that fails showing what the change adds"
mkdir "${work}/bin-adds"
cat > "${work}/bin-adds/git" << EOF
#!${BASH}
if [[ " \$* " == *" diff "*"^ "*" -- *.rs "* && " \$* " != *" --name-only "* ]]; then
  echo "fatal: the objects can't be read" >&2
  exit 128
fi
exec "${real_git}" "\$@"
EOF
chmod +x "${work}/bin-adds/git"
PATH="${work}/bin-adds:${PATH}" expect 2 main listed "git couldn't list what changed" \
  "nor one that fails showing what a commit adds"
# Nor has one that fails saying which commits laid or dropped a
# path said that only `test` commits did: its empty answer read as
# a commit that is none, and a pin was set aside for it.
mkdir "${work}/bin-laid"
cat > "${work}/bin-laid/git" << EOF
#!${BASH}
if [[ " \$* " == *" log "*" --diff-filter=AD "* ]]; then
  echo "fatal: the objects can't be read" >&2
  exit 128
fi
exec "${real_git}" "\$@"
EOF
chmod +x "${work}/bin-laid/git"
PATH="${work}/bin-laid:${PATH}" expect 2 main cases-renamed "git couldn't list what changed" \
  "nor one that fails saying which commits laid a path"

# Nor does what a shell holds of where git's repository lies, as git
# gives a hook, move the work out of the check's own clone: the
# writer's checkout is left on its branch, as it was.
git checkout -q red
GIT_DIR="${work}/tree/.git" expect 0 main red "red: holds" \
  "a shell that names the repository changes no verdict"
on=$(git symbolic-ref -q HEAD) || on=""
if [[ ${on} != refs/heads/red ]] || ! git diff --quiet HEAD ||
  ! git diff --cached --quiet HEAD; then
  echo "FAIL a shell that names the repository leaves the writer's checkout as it was" >&2
  failed=1
fi
git checkout -q -f red
GIT_INDEX_FILE="${work}/an-index" expect 0 main red "red: holds" \
  "nor does one that names an index"
if [[ -e ${work}/an-index ]]; then
  echo "FAIL a shell that names an index has none written there" >&2
  failed=1
fi
GIT_WORK_TREE="${work}/tree" expect 0 main red "red: holds" \
  "nor one that names the folder a repository is checked out in"
mkdir "${work}/no-objects" "${work}/no-common"
GIT_OBJECT_DIRECTORY="${work}/no-objects" expect 0 main red "red: holds" \
  "nor one that names a folder of objects"
GIT_COMMON_DIR="${work}/no-common" expect 0 main red "red: holds" \
  "nor one that names a folder repositories share"

# Nor does one that names another repository have that one read or
# moved, or one that names none: the check reads the repository it
# is asked in.
git init -q -b main "${work}/elsewhere"
git -C "${work}/elsewhere" commit -q --allow-empty -m "another repository's own"
elsewhere=$(git -C "${work}/elsewhere" rev-parse HEAD)
GIT_DIR="${work}/elsewhere/.git" expect 0 main red "red: holds" \
  "a shell that names another repository has this one judged"
moved=$(git -C "${work}/elsewhere" rev-parse HEAD)
strays=$(git -C "${work}/elsewhere" status --porcelain)
if [[ ${moved} != "${elsewhere}" || -n ${strays} ]]; then
  echo "FAIL a shell that names another repository leaves that one as it was" >&2
  failed=1
fi
GIT_DIR="${work}/no-repository" expect 0 main red "red: holds" \
  "nor one that names a repository that isn't there"
GIT_IMPLICIT_WORK_TREE=0 expect 0 main red "red: holds" \
  "nor one that says no folder is checked out"
# A shell that names none is told nothing of one.
told=$(bash "${check}" main red 2>&1) || true
if [[ ${told} == *"names a repository"* ]]; then
  echo "FAIL a shell that names no repository is told nothing of one" >&2
  failed=1
fi

# And the shell is told which repository was read.
asked_in=$(git rev-parse --show-toplevel)
GIT_DIR="${work}/elsewhere/.git" expect 0 main red \
  "the shell names a repository, ${work}/elsewhere/.git, which is set aside: this reads the one it is asked in, ${asked_in}." \
  "and is told which repository was read"
told=$(GIT_DIR="${work}/elsewhere/.git" bash "${check}" main red 2>&1 > /dev/null) || true
if [[ ${told} != *"which is set aside"* ]]; then
  echo "FAIL and is told apart from the verdict, where what reads that takes it whole" >&2
  failed=1
fi

# Nor do the other names git lists as a repository's own bend what
# is read: a file of grafts or of shallow commits that cuts the
# head off its base, replaced objects that read the head as main,
# or settings handed on as git hands them to a hook's child, here
# a folder of hooks whose one hook fails every checkout.
cut_at=$(git rev-parse red~1)
echo "${cut_at}" > "${work}/cuts"
GIT_GRAFT_FILE="${work}/cuts" expect 0 main red "red: holds" \
  "a shell that names a file of grafts changes no verdict"
GIT_SHALLOW_FILE="${work}/cuts" expect 0 main red "red: holds" \
  "nor one that names a file of shallow commits"
red_at=$(git rev-parse red)
git update-ref "refs/elsewhere/${red_at}" main
GIT_REPLACE_REF_BASE=refs/elsewhere/ expect 0 main red "red: holds" \
  "nor one that names where replaced objects are kept"
git update-ref -d "refs/elsewhere/${red_at}"
mkdir "${work}/hooks"
printf '%s\n' "#!${BASH}" 'exit 1' > "${work}/hooks/post-checkout"
chmod +x "${work}/hooks/post-checkout"
GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=core.hooksPath \
  GIT_CONFIG_VALUE_0="${work}/hooks" expect 0 main red "red: holds" \
  "nor one that hands git a setting by count"
GIT_CONFIG_PARAMETERS="'core.hooksPath=${work}/hooks'" \
  expect 0 main red "red: holds" \
  "nor one that hands git a setting as git hands its own on"

# Nor does a hook reach the check's clone by a name git doesn't
# list: a folder of templates the shell names or a writer's own
# settings name, which lays its hooks in every repository made,
# or a folder of hooks those settings name. The clone is made
# with no template and names no folder of hooks.
mkdir -p "${work}/template/hooks"
cp "${work}/hooks/post-checkout" "${work}/template/hooks/post-checkout"
GIT_TEMPLATE_DIR="${work}/template" expect 0 main red "red: holds" \
  "nor does a folder of templates the shell names lay a hook in the check's clone"
printf '[init]\n\ttemplateDir = %s\n' "${work}/template" > "${work}/settings-template"
GIT_CONFIG_GLOBAL="${work}/settings-template" expect 0 main red "red: holds" \
  "nor one a writer's own settings name"
printf '[core]\n\thooksPath = %s\n' "${work}/hooks" > "${work}/settings-hooks"
GIT_CONFIG_GLOBAL="${work}/settings-hooks" expect 0 main red "red: holds" \
  "nor a folder of hooks those settings name"
# Nor do the settings a folder of templates holds run anything
# there: with its `config` and its `info/attributes` laid in the
# clone, a filter of its naming ran at every file checked out.
mkdir -p "${work}/template-runs/info"
printf '[filter "mark"]\n\tsmudge = "touch %s; cat"\n' "${work}/a-filter-ran" \
  > "${work}/template-runs/config"
echo '* filter=mark' > "${work}/template-runs/info/attributes"
GIT_TEMPLATE_DIR="${work}/template-runs" expect 0 main red "red: holds" \
  "nor do the settings such a folder holds change a verdict"
if [[ -e "${work}/a-filter-ran" ]]; then
  echo "FAIL nor does a filter such a folder names run in the check's clone" >&2
  failed=1
fi

# Nor are objects the repository itself has replaced read in their
# stead: the check's clone holds no such word, so the head would be
# read one way where it is asked and another where it is run. The
# commits asked of are read, whatever the shell says of replacing.
git update-ref "refs/replace/${red_at}" main
expect 0 main red "red: holds" \
  "a commit the repository has replaced is read as itself"
GIT_NO_REPLACE_OBJECTS=1 expect 0 main red "red: holds" \
  "and is where the shell has git replace none"
git update-ref -d "refs/replace/${red_at}"

# A shell that names the very repository this is asked in, as git
# does for a hook of it, is told nothing: none was set aside for
# another.
told=$(GIT_DIR="${asked_in}/.git" bash "${check}" main red 2>&1) || true
if [[ ${told} == *"names a repository"* || ${told} != *"red: holds"* ]]; then
  echo "FAIL a shell that names the repository it asks in is told nothing of one" >&2
  failed=1
fi
told=$(GIT_DIR="${crate_ups}.git" bash "${check}" main red 2>&1) || true
if [[ ${told} == *"names a repository"* || ${told} != *"red: holds"* ]]; then
  echo "FAIL nor one that names it from where it stands" >&2
  failed=1
fi
# One that names a repository and asks in none is told so before
# git says it finds none: until this change the word came after
# the first things read, so never where they failed.
mkdir "${work}/nowhere"
told=$(cd "${work}/nowhere" && GIT_CEILING_DIRECTORIES="${work}" \
  GIT_DIR="${work}/elsewhere/.git" bash "${check}" main red 2>&1) || true
words="the shell names a repository, ${work}/elsewhere/.git, which is set aside,"
words+=" and git reads no repository's files from where this is asked, as it says above."
if [[ ${told} != *"${words}"* ]]; then
  echo "FAIL a shell that names a repository and asks in none is told so" >&2
  failed=1
fi
# And one that hands git settings is told they were set aside,
# however it hands them; one that hands none is told nothing.
GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=core.abbrev GIT_CONFIG_VALUE_0=9 \
  expect 0 main red \
  "the shell hands git settings by GIT_CONFIG_COUNT, which are set aside:" \
  "a shell that hands git a setting by count is told it was set aside"
GIT_CONFIG_PARAMETERS="'core.abbrev=9'" expect 0 main red \
  "the shell hands git settings by GIT_CONFIG_PARAMETERS, which are set aside:" \
  "and one that hands it as git hands its own on"
told=$(GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=core.abbrev GIT_CONFIG_VALUE_0=9 \
  bash "${check}" main red 2>&1 > /dev/null) || true
if [[ ${told} != *"which are set aside"* ]]; then
  echo "FAIL and is told apart from the verdict" >&2
  failed=1
fi
told=$(bash "${check}" main red 2>&1) || true
if [[ ${told} == *"hands git settings"* ]]; then
  echo "FAIL a shell that hands git no setting is told nothing of one" >&2
  failed=1
fi

# The word of a repository set aside comes before the commits asked
# of are read, so it is said where one of them can't be; and a run
# asked in no repository ends as git did, which is no verdict.
code=0
told=$(GIT_DIR="${work}/elsewhere/.git" bash "${check}" no-such-base red 2>&1) || code=$?
words="the shell names a repository, ${work}/elsewhere/.git, which is set aside:"
if ((code == 0)) || [[ ${told} != *"${words}"* ]]; then
  echo "FAIL a shell that names a repository is told so where the base can't be read:" \
    "it exited ${code}, saying: ${told}" >&2
  failed=1
fi
code=0
told=$(cd "${work}/nowhere" && GIT_CEILING_DIRECTORIES="${work}" \
  GIT_DIR="${work}/elsewhere/.git" bash "${check}" main red 2>&1) || code=$?
if ((code != 128)); then
  echo "FAIL a run asked in no repository ends as git did: it exited ${code}" >&2
  failed=1
fi

# A cargo config above the repository as well as the clone is the
# writer's own surroundings, which any cargo run there reads, and
# so is cargo's own home: neither stops a verdict.
mkdir -p "${work}/.cargo" "${work}/tmp-own"
touch "${work}/.cargo/config.toml"
TMPDIR="${work}/tmp-own" expect 0 main red "red: holds" \
  "a cargo config above the repository too stops no verdict"
rm -r "${work}/.cargo"
mkdir -p "${work}/tmp-home/.cargo"
touch "${work}/tmp-home/.cargo/config.toml"
CARGO_HOME="${work}/tmp-home/.cargo" TMPDIR="${work}/tmp-home" \
  expect 0 main red "red: holds" "nor does cargo's own home above the clone"
# Nor where that home goes unnamed and is the seat's own `.cargo`,
# as most seats have it, nor does a `Cargo.toml` above the
# repository too, which cargo reads from there as well.
mkdir -p "${work}/tmp-seat/.cargo"
touch "${work}/tmp-seat/.cargo/config.toml"
CARGO_HOME="" HOME="${work}/tmp-seat" TMPDIR="${work}/tmp-seat" \
  expect 0 main red "red: holds" "nor does a seat's own cargo home, unnamed"
touch "${work}/Cargo.toml"
TMPDIR="${work}/tmp-own" expect 0 main red "red: holds" \
  "nor does a Cargo.toml above the repository too"
rm "${work}/Cargo.toml"
# A run git finds a repository for and reads no files of, as in one
# with none checked out, ends as git did too, under git's own words,
# which are asked for in the tongue this looks for them in.
git init -q --bare "${work}/bare.git"
code=0
told=$(cd "${work}/bare.git" && GIT_DIR="${work}/elsewhere/.git" LC_ALL=C \
  bash "${check}" main red 2>&1) || code=$?
if ((code != 128)) || [[ ${told} != *"must be run in a work tree"*"which is set aside,"* ]]; then
  echo "FAIL a run asked where no files are checked out ends as git did, under its words:" \
    "it exited ${code}, saying: ${told}" >&2
  failed=1
fi

# Cargo reads a config from every folder above the one it runs in,
# and the clone lies under a folder for temporary files that others
# may write: a config laid above the clone and not above the
# repository may be another's, naming a program cargo would run, so
# nothing is judged.
mkdir -p "${work}/tmp-shared/.cargo"
touch "${work}/tmp-shared/.cargo/config.toml"
TMPDIR="${work}/tmp-shared" expect 2 main red \
  "/tmp-shared/.cargo/config.toml, which lies above the folder this check clones into" \
  "a cargo config above the clone alone is judged past by no run"
mv "${work}/tmp-shared/.cargo/config.toml" "${work}/tmp-shared/.cargo/config"
TMPDIR="${work}/tmp-shared" expect 2 main red \
  "/tmp-shared/.cargo/config, which lies above the folder this check clones into" \
  "nor one by the name cargo read before"
mkdir "${work}/tmp-shared/inner"
ln -s tmp-shared/inner "${work}/tmp-link"
TMPDIR="${work}/tmp-link" expect 2 main red \
  "/tmp-shared/.cargo/config, which lies above the folder this check clones into" \
  "nor one folders above where a link for temporary files leads"
# A folder for temporary files whose name is the beginning of the
# repository's is no folder above it, and a config that is a link
# to nothing is one cargo would follow once it led somewhere. The
# look is made before the reverts are tried, so a run that can't
# be judged for it ends before one that won't revert is found.
mkdir -p "${work}/tr/.cargo" "${work}/tmp-dangling/.cargo"
touch "${work}/tr/.cargo/config.toml"
TMPDIR="${work}/tr" expect 2 main red \
  "/tr/.cargo/config.toml, which lies above the folder this check clones into" \
  "nor one in a folder whose name is the beginning of the repository's"
TMPDIR="${work}/tr" expect 2 main tangled \
  "/tr/.cargo/config.toml, which lies above the folder this check clones into" \
  "and it is said before the reverts are tried"
ln -s nowhere "${work}/tmp-dangling/.cargo/config.toml"
TMPDIR="${work}/tmp-dangling" expect 2 main red \
  "/tmp-dangling/.cargo/config.toml, which lies above the folder this check clones into" \
  "nor one that is a link to nothing"

# Cargo reads a `Cargo.toml` in each folder above the one it runs
# in as well, looking for a workspace the crate is of, and one
# that names it so sets what cargo builds and from where: laid
# above the clone alone it is judged past by no run, in cargo's
# home's own folder or not.
mkdir "${work}/tmp-manifest"
touch "${work}/tmp-manifest/Cargo.toml"
TMPDIR="${work}/tmp-manifest" expect 2 main red \
  "/tmp-manifest/Cargo.toml, which lies above the folder this check clones into" \
  "a Cargo.toml above the clone alone is judged past by no run"
touch "${work}/tmp-home/Cargo.toml"
CARGO_HOME="${work}/tmp-home/.cargo" TMPDIR="${work}/tmp-home" expect 2 main red \
  "/tmp-home/Cargo.toml, which lies above the folder this check clones into" \
  "nor one beside cargo's own home"
rm "${work}/tmp-home/Cargo.toml"
# One laid after the clone is made and before cargo runs is looked
# for again as cargo is about to: here it is laid as the pins are
# told from the other tests, by the last program run before cargo
# is. And only once a file is laid in the clone, which is laid
# out straight after the first look and not before: laid at a
# `comm -23` that came before the clone, the first look would catch
# it and the case hold nothing of the second. The file is found by a glob the
# shell lays itself: the bash of nix's sandbox holds no `compgen`.
mkdir "${work}/late" "${work}/tmp-late"
real_comm=$(command -v comm)
printf '#!%s\n' "${BASH}" > "${work}/late/comm"
cat >> "${work}/late/comm" << LATE
cloned=("${work}/tmp-late"/*/tree/*)
if [[ \$1 == -23 && -e \${cloned[0]} ]]; then
  mkdir -p "${work}/tmp-late/.cargo"
  touch "${work}/tmp-late/.cargo/config.toml"
fi
exec "${real_comm}" "\$@"
LATE
chmod +x "${work}/late/comm"
PATH="${work}/late:${PATH}" TMPDIR="${work}/tmp-late" expect 2 main red \
  "/tmp-late/.cargo/config.toml, which lies above the folder this check clones into" \
  "a config laid after the clone is made is looked for again before cargo runs"
# Cargo's own home is its own where the seat's `.cargo` is a link
# to it, as a seat that keeps it on another disk has it.
mkdir -p "${work}/cargo-kept" "${work}/tmp-linked"
touch "${work}/cargo-kept/config.toml"
ln -s ../cargo-kept "${work}/tmp-linked/.cargo"
CARGO_HOME="" HOME="${work}/tmp-linked" TMPDIR="${work}/tmp-linked" \
  expect 0 main red "red: holds" "cargo's own home reached by a link stops no verdict"
# Nor one named with a stroke after it, nor one in a folder the
# seat names by a link.
CARGO_HOME="${work}/tmp-linked/.cargo/" TMPDIR="${work}/tmp-linked" \
  expect 0 main red "red: holds" "nor one named with a stroke after it"
ln -s tmp-linked "${work}/home-by-a-link"
CARGO_HOME="" HOME="${work}/home-by-a-link" TMPDIR="${work}/tmp-linked" \
  expect 0 main red "red: holds" "nor one in a folder the seat names by a link"
# A cargo home named otherwise than `.cargo` is found by no going
# up, so a `.cargo` in it is no home's, and its config is another's.
mkdir -p "${work}/tmp-named/.cargo"
touch "${work}/tmp-named/.cargo/config.toml"
CARGO_HOME="${work}/tmp-named" TMPDIR="${work}/tmp-named" expect 2 main red \
  "/tmp-named/.cargo/config.toml, which lies above the folder this check clones into" \
  "a config in a folder of cargo's home that is no home is judged past by no run"
# A `.cargo` above the clone that only leads to cargo's home is a
# link another may have laid there: cargo reads the config through
# it as that folder's, and reads each path it names from there.
mkdir "${work}/tmp-led"
ln -s ../cargo-kept "${work}/tmp-led/.cargo"
CARGO_HOME="" HOME="${work}/tmp-linked" TMPDIR="${work}/tmp-led" expect 2 main red \
  "/tmp-led/.cargo/config.toml, which lies above the folder this check clones into" \
  "a link to cargo's home laid above the clone has its config judged past by no run"
# A cargo that is rustup's reads a toolchain file in each folder
# above the one it runs in, and one may name a folder of programs.
mkdir "${work}/tmp-chain" "${work}/tmp-chain-toml"
touch "${work}/tmp-chain/rust-toolchain" "${work}/tmp-chain-toml/rust-toolchain.toml"
TMPDIR="${work}/tmp-chain" expect 2 main red \
  "/tmp-chain/rust-toolchain, which lies above the folder this check clones into" \
  "a toolchain file above the clone alone is judged past by no run"
TMPDIR="${work}/tmp-chain-toml" expect 2 main red \
  "/tmp-chain-toml/rust-toolchain.toml, which lies above the folder this check clones" \
  "nor one named as a toml file"
touch "${work}/tmp-home/rust-toolchain"
CARGO_HOME="${work}/tmp-home/.cargo" TMPDIR="${work}/tmp-home" expect 2 main red \
  "/tmp-home/rust-toolchain, which lies above the folder this check clones into" \
  "nor one beside cargo's own home"
rm "${work}/tmp-home/rust-toolchain"
# A cargo home named by no path from the root is one cargo reads
# from the folder it runs in, which is the clone and not where
# this is asked: a config found from here by that name is no
# home's.
mkdir -p "${work}/tmp-from-here/.cargo"
touch "${work}/tmp-from-here/.cargo/config.toml"
CARGO_HOME="../tmp-from-here/.cargo" TMPDIR="${work}/tmp-from-here" expect 2 main red \
  "/tmp-from-here/.cargo/config.toml, which lies above the folder this check clones" \
  "a cargo home named from where this is asked has its config judged past by no run"

# Nor does a program a writer's own settings name to watch a
# repository's files run in the check's clone: git runs it as a
# hook wherever it reads an index, whatever folder of hooks is named.
printf '#!%s\npwd >> %s\nexit 1\n' "${BASH}" "${work}/watch-ran" > "${work}/watch"
chmod +x "${work}/watch"
printf '[core]\n\tfsmonitor = %s\n' "${work}/watch" > "${work}/settings-watch"
GIT_CONFIG_GLOBAL="${work}/settings-watch" expect 0 main red "red: holds" \
  "a watch a writer's own settings name changes no verdict"
if grep -q -v -x -F "${asked_in}" "${work}/watch-ran" 2> /dev/null; then
  echo "FAIL nor does it run in the check's clone" >&2
  failed=1
fi
# That holds only where git runs such a program at all: asked
# where the writer stands, with those settings, it does.
rm -f "${work}/watch-ran"
GIT_CONFIG_GLOBAL="${work}/settings-watch" git status > /dev/null
if ! grep -q -x -F "${asked_in}" "${work}/watch-ran" 2> /dev/null; then
  echo "FAIL a watch a writer's settings name runs where the writer asks git" >&2
  failed=1
fi

# A shell's CDPATH doesn't have the repository it names from where
# it stands read as another, nor does a name that begins with a
# dash: it is told nothing, as none was set aside. Asked of a crate
# under a folder the repository is named by the way up to it, which
# a shell looks for under no CDPATH, so the first of these judges
# only where the crate is the top.
mkdir -p "${work}/cdpath/.git"
told=$(CDPATH="${work}/cdpath" GIT_DIR="${crate_ups}.git" bash "${check}" main red 2>&1) || true
if [[ ${told} == *"names a repository"* || ${told} != *"red: holds"* ]]; then
  echo "FAIL a shell with a CDPATH that names the repository it asks in is told nothing" >&2
  failed=1
fi
ln -s "${crate_ups}.git" "${crate_at}/-P"
told=$(GIT_DIR=-P bash "${check}" main red 2>&1) || true
rm "${crate_at}/-P"
if [[ ${told} == *"names a repository"* || ${told} != *"red: holds"* ]]; then
  echo "FAIL nor one that names it by a name beginning with a dash" >&2
  failed=1
fi
ln -s "${crate_ups}.git" "${crate_at}/-"
told=$(OLDPWD="${work}" GIT_DIR=- bash "${check}" main red 2>&1) || true
rm "${crate_at}/-"
if [[ ${told} == *"names a repository"* || ${told} != *"red: holds"* ]]; then
  echo "FAIL nor one that names it by a dash alone" >&2
  failed=1
fi

# A git that fails saying whether a commit holds a file has said
# neither, of the head or of main's code, and nothing is judged.
mkdir "${work}/bin-held"
cat > "${work}/bin-held/git" << EOF
#!${BASH}
if [[ " \$* " == *" ls-tree --name-only "* ]]; then
  kind=\$("${real_git}" cat-file -t "\$3")
  if [[ \${kind} == "\${FAIL_OF}" && ! -e "${work}/asked-held" ]]; then
    : > "${work}/asked-held"
    echo "fatal: the objects can't be read" >&2
    exit 128
  fi
fi
exec "${real_git}" "\$@"
EOF
chmod +x "${work}/bin-held/git"
# The two are told apart by what is asked of: a commit is the
# head's, a tree is main's code, and the stand-in fails the first
# asked of the one kind and no other, so a script that read either
# failure as no such file would go on to a verdict.
FAIL_OF=commit PATH="${work}/bin-held:${PATH}" expect 2 main cases-renamed \
  "git couldn't say whether" \
  "a git that fails saying whether the head holds a file judges nothing"
rm -f "${work}/asked-held"
FAIL_OF=tree PATH="${work}/bin-held:${PATH}" expect 2 main cases-renamed \
  "git couldn't say whether" \
  "nor one that fails saying whether main's code does"
rm -f "${work}/asked-held"

# It is git's own list that is set aside, not names written out
# here: a name a later git lists is set aside as well. The stand-in
# lists one more and fails wherever it is still held.
mkdir "${work}/bin-later"
cat > "${work}/bin-later/git" << EOF
#!${BASH}
if [[ "\$*" == "rev-parse --local-env-vars" ]]; then
  "${real_git}" "\$@"
  echo GIT_A_LATER_NAME
  exit
fi
if [[ -n \${GIT_A_LATER_NAME:-} ]]; then
  echo "fatal: a later name is held" >&2
  exit 128
fi
exec "${real_git}" "\$@"
EOF
chmod +x "${work}/bin-later/git"
GIT_A_LATER_NAME=held PATH="${work}/bin-later:${PATH}" expect 0 main red "red: holds" \
  "a name a later git lists as a repository's own is set aside too"

# A change that touches any line a node runs is never taken for one
# of tests alone, whatever its commits are named: it is built, and
# judged, as before. Each of these holds `test` commits alone, every
# test it adds in a commit that says it pins: a line of code in the
# pin's own commit; one in a `test` commit beside it; cargo's own
# file; a file under `src` that is no Rust; one Rust names by a path
# out of its folder; a file of another kind that no build reads,
# which leaves a pin a pin and is no test's alone all the same; a pin
# under an attribute that could leave it out; a test that is no pin
# beside one; and a line of code one commit laid and the next took
# back, where the tree is HEAD's own and commits were reverted to
# make it.
built() {
  local base=$1 branch=$2 why=$3 said
  rm -f "${work}/built-into"
  said=$(BUILT_INTO="${work}/built-into" bash "${check}" "${base}" "${branch}" 2>&1) || true
  if [[ ! -e ${work}/built-into || ${said} == *"Nothing judged"* ]]; then
    echo "FAIL ${why}: it said: ${said}" >&2
    failed=1
  fi
}
built main pin-after-close "a line of code in a pin's own commit is built"
git checkout -q -b code-beside main
echo 'fn sneaked() {}' >> src/unit.rs
commit 'test(unit): what the tests lean on'
add_test plain '#[test]'
commit 'test(src): pin that it is plain'
built main code-beside "as is one in a test commit beside the pin's"
expect 1 main code-beside "touches src/unit.rs, which isn't a test's alone, so every pin is judged" \
  "and its pin is judged as any test is, as before"
built main list-beside "and cargo's own file in a test commit"
built main table-beside "and a file under src that is no Rust"
built main climbed-beside "and a file Rust names by a path out of its folder"
git checkout -q -b script-beside main
echo ': more cases' >> scripts/cases-test.sh
commit 'test(scripts): more cases'
add_test plain '#[test]'
commit 'test(src): pin that it is plain'
built main script-beside "a file of another kind beside a pin is built"
expect 0 main script-beside "0 red first, 1 pin that passed before." \
  "its pin run and counted, as before"
expect 0 main script-beside \
  "built here all the same, since the change touches scripts/cases-test.sh, which isn't a test's" \
  "and the check says which file had it built"
git checkout -q -b pin-under-cfg main
add_test plain '#[test]' '#[cfg(unix)]'
commit 'test(src): pin that it is plain'
built main pin-under-cfg "a pin under an attribute that could leave it out is built"
git checkout -q -b pin-and-unsaid main
add_test plain '#[test]'
commit 'test(src): pin that it is plain'
add_test weak '#[test]'
commit 'test(src): it is weak too'
built main pin-and-unsaid "a test that is no pin beside a pin is built"
expect 1 main pin-and-unsaid "prove nothing of HEAD's change: weak" \
  "and fails the check, as before"
git checkout -q -b undone main
echo 'plain weak calm still more' > src/lib.rs
commit 'fix(src): more'
echo 'plain weak calm still' > src/lib.rs
commit 'fix(src): no more'
add_test plain '#[test]'
commit 'test(src): pin that it is plain'
built main undone "a line of code laid and taken back in the range is built"
expect 0 main undone "0 red first, 1 pin that passed before." "its pin run and counted, as before"
# And a change of pins alone is not built, by the same reading.
rm -f "${work}/built-into"
BUILT_INTO="${work}/built-into" expect 0 main pin-alone "Nothing judged" \
  "a change of pins alone says it judged nothing"
if [[ -e ${work}/built-into ]]; then
  echo "FAIL a change of pins alone runs no cargo: it built into $(< "${work}/built-into")" >&2
  failed=1
fi

# Where main's code is laid and built, with a build folder named: a
# place kept under it, the same whatever tree asks, since the compiler
# keeps its work by the path a tree is built at and a fresh tree is
# what every change is asked from. `kept_run TREE BASE BRANCH` asks the
# check from TREE and leaves what it said in `said`, how it ended in
# `got`, and what the stand-in cargo was given: the build folder in
# `built-into`, the folder it ran in in `laid-at`, and the targets of
# each run, a line apiece, in `built-for`.
shared=$(cd "${work}" && pwd -P)/shared
kept_run() {
  local tree=$1 base=$2 branch=$3
  rm -f "${work}/built-into" "${work}/laid-at" "${work}/built-for"
  got=0
  said=$(cd "${tree}" && BUILT_INTO="${work}/built-into" LAID_AT="${work}/laid-at" \
    BUILT_FOR="${work}/built-for" CARGO_TARGET_DIR="${shared}" \
    bash "${check}" "${base}" "${branch}" 2>&1) || got=$?
}
# Whether the last run ended `code`, said `words`, and left `file`
# reading `wanted`.
kept() {
  local code=$1 words=$2 file=$3 wanted=$4 why=$5 read=""
  [[ ! -e ${work}/${file} ]] || read=$(< "${work}/${file}")
  if ((got != code)) || [[ ${said} != *"${words}"* || ${read} != "${wanted}" ]]; then
    echo "FAIL ${why}: it exited ${got} with ${file} reading '${read}', saying: ${said}" >&2
    failed=1
  fi
}
git clone -q "${work}/tree" "${work}/second"
kept_run "${work}/tree" main red
kept 0 "red: holds" built-into "${shared}/red-first-kept/1/built" \
  "main's code is built in a place kept under the build folder named"
kept 0 "red: holds" laid-at "${shared}/red-first-kept/1/${laid_as}" \
  "and laid in that place, at a path that stays"
if [[ -e ${shared}/red-first-kept/1/tree ]]; then
  echo "FAIL main's code is taken away as the run ends: it lies in ${shared}/red-first-kept/1/tree" >&2
  failed=1
fi
kept_run "${work}/second" origin/main origin/red
kept 0 "red: holds" built-into "${shared}/red-first-kept/1/built" \
  "a second tree builds where the first did, so it builds on the first's work"
kept 0 "red: holds" laid-at "${shared}/red-first-kept/1/${laid_as}" \
  "and lays main's code at the path the first did"
# Main's code is laid anew for every run: what a run left in its
# place, were it left, is never the tree the next one builds.
mkdir -p "${shared}/red-first-kept/1/${laid_as}/src"
echo 'plain weak holds' > "${shared}/red-first-kept/1/${laid_as}/src/lib.rs"
kept_run "${work}/tree" main red
kept 0 "red: holds" laid-at "${shared}/red-first-kept/1/${laid_as}" \
  "a tree left in the place is taken away and main's code laid anew"
# One run holds a place at a time: a run that finds the first held
# takes the second, and one that finds all four held, or no flock to
# hold one by, builds as a tree's first run did before, in a folder
# named for the asking tree with main's code laid under TMPDIR.
echo 1 > "${work}/held"
kept_run "${work}/tree" main red
kept 0 "red: holds" built-into "${shared}/red-first-kept/2/built" \
  "a run that finds the first place held builds in the second"
kept 0 "red: holds" laid-at "${shared}/red-first-kept/2/${laid_as}" "and lays main's code there"
apart() {
  local why=$1 into at
  into=$(< "${work}/built-into")
  at=$(< "${work}/laid-at")
  if ((got != 0)) || [[ ${said} != *"red: holds"* || ${into} != "${shared}/red-first-"[0-9]* ||
    ${at} == "${shared}/"* || ${said} != *"no place under CARGO_TARGET_DIR could be held"* ]]; then
    echo "FAIL ${why}: it exited ${got}, built into ${into} from ${at}, saying: ${said}" >&2
    failed=1
  fi
}
echo 4 > "${work}/held"
kept_run "${work}/tree" main red
apart "a run that finds every place held builds in a folder of its tree's own, and says so"
rm "${work}/held"
RED_FIRST_FLOCK="${work}/no-such-flock" kept_run "${work}/tree" main red
apart "and so does one with no flock to hold a place by"
# A run in which cargo says results but not that it compiled the tree
# laid here read a build made of another tree, as one did on
# 5 December: it is not judged.
BUILT_BEFORE=1 kept_run "${work}/tree" main red
kept 2 "cargo said results without saying it compiled main's code as laid here" \
  laid-at "${shared}/red-first-kept/1/${laid_as}" "a build cargo didn't make of the tree laid is not judged"
if [[ ${said##*$'\n'} != "Next: run this again"* ]]; then
  echo "FAIL and its last line says what to run next: ${said##*$'\n'}" >&2
  failed=1
fi
BUILT_BEFORE=1 expect 2 main red "without saying it compiled main's code as laid here" \
  "nor is one judged where no build folder is named"
expect 0 main red "CARGO_TARGET_DIR names no build folder" \
  "a run with no build folder named says its build goes with it"

# Only the targets that hold the tests added are built: the library's
# tests for one added under `src`, a program under `tests` for one
# added in its file, and every target for one added anywhere else, or
# where the targets built name no result for a test main's code holds.
kept 2 "" built-for "--lib" "a test added under src has the library's tests built alone"
git checkout -q -b program main
mkdir tests
printf '%s\n' '#[test]' 'fn holds() {}' > tests/outside.rs
commit 'test(tests): hold it from outside'
echo 'plain weak holds' > src/lib.rs
commit 'fix(src): make it hold'
kept_run "${work}/tree" main program
kept 0 "red: holds" built-for "--test outside" \
  "a test added in a program under tests has that program built alone"
git checkout -q -b both main
add_test holds '#[test]'
mkdir tests
printf '%s\n' '#[test]' 'fn stands() {}' > tests/outside.rs
commit 'test: hold it within and without'
echo 'plain weak holds stands' > src/lib.rs
commit 'fix(src): make it hold and stand'
kept_run "${work}/tree" main both
kept 0 "2 red first" built-for "--lib --test outside" \
  "tests added under src and in a program have both built"
# The command's cases lie in its own file and in the folder beside it,
# src/main, so one added in that folder is no test of the library's.
while IFS='|' read -r branch file why; do
  git checkout -q -b "${branch}" main
  mkdir -p "$(dirname "${file}")"
  printf '%s\n' '#[test]' 'fn holds() {}' > "${file}"
  commit "test: hold it in ${file}"
  echo 'plain weak holds' > src/lib.rs
  commit 'fix(src): make it hold'
  kept_run "${work}/tree" main "${branch}"
  kept 0 "red: holds" built-for "every target" \
    "a test added in ${why} has every target built"
done << 'ADDED'
command|src/main.rs|the command's own file
commands|src/main/tests/guarded.rs|a file under the command's folder
kit|tests/kit/mod.rs|a folder under tests
ADDED
git checkout -q -b elsewhere main
add_test holds '#[test]'
echo holds > elsewhere
commit 'test(src): hold it where no target here names it'
echo 'plain weak holds' > src/lib.rs
commit 'fix(src): make it hold'
kept_run "${work}/tree" main elsewhere
kept 0 "name no result for some of them (holds), so every target is built" built-for \
  "--lib"$'\n'"every target" "a test the targets built never name has every target built"
kept 0 "red: holds" built-for "--lib"$'\n'"every target" "and is judged by that run"

# A test added by a commit reverted here went with the code it tests,
# so no build names it: where that is every test added nothing is
# built, and where it is some, the targets built aren't taken for the
# wrong ones on its account. Each says what to do next.
git checkout -q -b one-commit main
add_test holds '#[test]'
echo 'plain weak holds' > src/lib.rs
commit 'feat(src): hold it, tests and all'
RED_FIRST_CARGO="${work}/no-such-cargo" kept_run "${work}/tree" main one-commit
kept 2 "main's code here holds none of the tests HEAD adds (holds)" built-into "" \
  "tests that went with their commit can't be judged, and nothing is built to say so"
if [[ ${said##*$'\n'} != "Next: put the tests in a \`test\` commit of their own"* ]]; then
  echo "FAIL and its last line says what to do next: ${said##*$'\n'}" >&2
  failed=1
fi
git checkout -q -b half-gone main
add_test holds '#[test]'
echo later > unbuilt
commit 'test(src): hold it'
add_test later '#[test]'
echo 'plain weak holds later' > src/lib.rs
commit 'fix(src): make it hold, with a test more'
kept_run "${work}/tree" main half-gone
kept 2 "named no result for later" built-for "--lib" \
  "a test that went with its commit has no further target built"

# The two ends that left a writer with no next step say one, last.
ends() {
  local base=$1 branch=$2 words=$3 why=$4 said
  said=$(bash "${check}" "${base}" "${branch}" 2>&1) || true
  if [[ ${said##*$'\n'} != "${words}"* ]]; then
    echo "FAIL ${why}: its last line was: ${said##*$'\n'}" >&2
    failed=1
  fi
}
ends compiles fixed-build "Next: a test must build on the code its change starts from." \
  "a tree that doesn't compile ends saying what its test commit needs"
RED_FIRST_CARGO="${work}/no-such-cargo" ends main red "Next: no test program said a result:" \
  "a cargo that never runs ends saying how to hear cargo's own words"
git checkout -q -b silent main
add_test holds '#[test]'
touch silent
commit 'test(src): hold it where the build leaves it out'
echo 'plain weak holds' > src/lib.rs
commit 'fix(src): make it hold'
expect 2 main silent "the run said no test's result" "a run that names no test can't be judged"
ends main silent "Next: cargo ran, and no test it built is one HEAD adds." \
  "and ends saying where a test the build leaves out is to be looked for"

# How main's code is built, which is the check's own build and no
# tree's: with no debug lines, the units of machine code unmerged, and
# the crate's own targets through a program, kept beside the build,
# that runs the compiler on as many threads as the build has jobs,
# sixteen at most. `BUILT_AS` has the stand-in cargo write how each
# run was asked.
as_built() {
  local wanted=$1 why=$2 read=""
  [[ ! -e ${work}/built-as ]] || read=$(< "${work}/built-as")
  if [[ ${read} != "${wanted}" ]]; then
    echo "FAIL ${why}: cargo was asked: ${read}" >&2
    failed=1
  fi
  rm -f "${work}/built-as"
}
rm -f "${work}/built-as"
through="${shared}/red-first-kept/1/built/red-first-compiler"
on_threads='RUSTC_BOOTSTRAP=1 exec "$@" -Zthreads='
BUILT_AS="${work}/built-as" RED_FIRST_THREADS=4 kept_run "${work}/tree" main red
as_built "debug=0 units=10000 through=${through}: ${on_threads}4" \
  "main's code is built with no debug lines, its units unmerged, on the threads asked"
BUILT_AS="${work}/built-as" RED_FIRST_THREADS="" CARGO_BUILD_JOBS=3 kept_run "${work}/tree" main red
as_built "debug=0 units=10000 through=${through}: ${on_threads}3" \
  "the threads are the build's jobs where none are asked"
BUILT_AS="${work}/built-as" RED_FIRST_THREADS=64 kept_run "${work}/tree" main red
as_built "debug=0 units=10000 through=${through}: ${on_threads}16" "and sixteen at most"
BUILT_AS="${work}/built-as" RED_FIRST_THREADS=1 kept_run "${work}/tree" main red
as_built "debug=0 units=10000 through=none" "one thread asked runs the compiler as it comes"
BUILT_AS="${work}/built-as" RED_FIRST_THREADS=4 RUSTC_WORKSPACE_WRAPPER=/a/writers/own \
  kept_run "${work}/tree" main red
as_built "debug=0 units=10000 through=/a/writers/own" \
  "a shell that names a program for the compiler keeps its own"
# A compiler that breaks on its threads has said nothing of the code:
# it is run once more as it comes, and that run is judged. One that
# says the code doesn't compile is believed the first time.
git checkout -q -b breaks main
add_test holds '#[test]'
touch breaks
commit 'test(src): hold it where the compiler breaks on its threads'
echo 'plain weak holds' > src/lib.rs
commit 'fix(src): make it hold'
BUILT_AS="${work}/built-as" RED_FIRST_THREADS=4 kept_run "${work}/tree" main breaks
kept 0 "the compiler broke building main's code on 4 threads" built-for "--lib"$'\n'"--lib" \
  "a compiler that breaks on its threads is run once more"
as_built "debug=0 units=10000 through=${through}: ${on_threads}4"$'\n'"debug=0 units=10000 through=none" \
  "and that once as it comes, which is the run judged"
if [[ ${said} != *"red: holds"* ]]; then
  echo "FAIL and the run on one thread is judged: ${said}" >&2
  failed=1
fi
BUILT_AS="${work}/built-as" RED_FIRST_THREADS=4 kept_run "${work}/tree" compiles fixed-build
as_built "debug=0 units=10000 through=${through}: ${on_threads}4" \
  "code that doesn't compile is built once, threads or none"

# What is built is every target a `test` commit touches, not only
# those it adds a test to: an old test changed to ask what only the
# fix adds doesn't build on main's code, and a run that left its target
# unbuilt would end well. What tests share, in a folder under `tests`, or what the
# crate is built by, has every target built.
git checkout -q -b older main
mkdir -p tests/shared
echo '// an old test' > tests/old.rs
echo '// what old tests share' > tests/shared/mod.rs
commit 'feat: an old test, and what such tests share'
git checkout -q -b old-edited older
add_test holds '#[test]'
echo '// an old test, asking what only the fix adds' > tests/old.rs
commit 'test(src): hold it, and ask more of an old test'
echo 'plain weak holds' > src/lib.rs
commit 'fix(src): make it hold'
kept_run "${work}/tree" older old-edited
kept 0 "red: holds" built-for "--lib --test old" \
  "a program a test commit edits, adding no test to it, is built too"
while IFS='|' read -r branch file text why; do
  git checkout -q -b "${branch}" older
  add_test holds '#[test]'
  mkdir -p "$(dirname "${file}")"
  echo "${text}" > "${file}"
  commit "test(src): hold it, and ask more of ${file}"
  echo 'plain weak holds' > src/lib.rs
  commit 'fix(src): make it hold'
  kept_run "${work}/tree" older "${branch}"
  kept 0 "red: holds" built-for "every target" \
    "${why}, edited by a test commit, has every target built"
done << 'EDITED'
shared-edited|tests/shared/mod.rs|// shared, asking what only the fix adds|what tests share
built-by|Cargo.toml|# what the crate is built by|what the crate is built by
commands-edited|src/main/tests/guarded.rs|// asking more|a file under the command's folder
EDITED

# The kept place lies straight above the tree cargo runs in, and
# outlives every run, so a config another laid in it is looked for
# as one above it is. Until that change the look began a folder up,
# as it could while the folder was this run's own.
mkdir -p "${shared}/red-first-kept/1/.cargo"
touch "${shared}/red-first-kept/1/.cargo/config.toml"
kept_run "${work}/tree" main red
kept 2 "/red-first-kept/1/.cargo/config.toml, which lies above the folder this check clones" \
  built-for "" "a cargo config in the kept place itself is judged past by no run"
kept 2 "name a build folder by CARGO_TARGET_DIR with none such above it" built-for "" \
  "and the run says to name another build folder"
rm -r "${shared}/red-first-kept/1/.cargo"

# A test that dies by a signal is no compiler breaking on its
# threads, though cargo says both in the same words: it is built
# once, and nothing is said of the compiler.
git checkout -q -b aborts main
add_test holds '#[test]'
touch aborts
commit 'test(src): hold it where the test dies by a signal'
echo 'plain weak holds' > src/lib.rs
commit 'fix(src): make it hold'
RED_FIRST_THREADS=4 kept_run "${work}/tree" main aborts
kept 2 "said no test's result" built-for "--lib"$'\n'"every target" \
  "a test that dies by a signal is built once for each run of it"
if [[ ${said} == *"the compiler broke"* ]]; then
  echo "FAIL and isn't laid to the compiler: ${said}" >&2
  failed=1
fi

# A build folder named from where the run is asked, with no place
# held, is the same folder to cargo, which runs in the clone: the
# program the compiler is run through is named whole, and is there.
got=0
rm -f "${work}/built-as"
said=$(cd "${work}/tree" && BUILT_AS="${work}/built-as" RED_FIRST_THREADS=4 \
  RED_FIRST_FLOCK="${work}/no-such-flock" CARGO_TARGET_DIR=built-here \
  bash "${check}" main red 2>&1) || got=$?
read=""
[[ ! -e ${work}/built-as ]] || read=$(< "${work}/built-as")
if ((got != 0)) || [[ ${read} != "debug=0 units=10000 through=/"*"/red-first-compiler: ${on_threads}4" ]]; then
  echo "FAIL a build folder named from the tree is named whole to cargo: it exited ${got}," \
    "cargo was asked: ${read}, and it said: ${said}" >&2
  failed=1
fi
rm -rf "${work}/tree/built-here" "${work}/built-as"

# Cargo's words are read as plain ones, whatever colour the shell
# asks them in.
CARGO_TERM_COLOR=always expect 0 main red "red: holds" \
  "a shell that asks cargo's words in colour is judged all the same"

# A compiler that won't take its threads is refused as cargo first
# asks it what it builds for, before any crate is built, so cargo
# never says it couldn't compile one: it too is run once more as it
# comes, and that run is judged.
git checkout -q -b refuses main
add_test holds '#[test]'
touch refuses
commit 'test(src): hold it where the compiler takes no threads'
echo 'plain weak holds' > src/lib.rs
commit 'fix(src): make it hold'
RED_FIRST_THREADS=4 kept_run "${work}/tree" main refuses
kept 0 "red: holds" built-for "--lib" \
  "a compiler that takes no threads is run once more as it comes, and judged"
if [[ ${said} != *"the compiler broke building main's code on 4 threads"* ]]; then
  echo "FAIL and the run says the compiler was run again: ${said}" >&2
  failed=1
fi

# An old test changed to ask what only the fix adds ends the run as
# one that doesn't compile, which is what building its target is for.
git checkout -q -b old-broken older
add_test holds '#[test]'
echo '// an old test, asking what only the fix adds' > tests/old.rs
echo '--test old' > broken-in
commit 'test(src): hold it, and ask of an old test what breaks it'
echo 'plain weak holds' > src/lib.rs
commit 'fix(src): make it hold'
kept_run "${work}/tree" older old-broken
kept 2 "main's code with HEAD's tests doesn't compile" built-for "--lib --test old" \
  "an old test a test commit edits to need the fix ends the run unjudged"

# What a `test` commit touches that names no one target has every
# target built: a file under `src` or `tests` that is no Rust, which
# a test of any target may take in whole; a file whose name git
# quotes; a program it removes, which cargo can't be asked for by
# name; and Rust that lies outside both folders.
git checkout -q -b rows-edited older
add_test holds '#[test]'
echo 'rows' > tests/rows.txt
commit 'test(src): hold it, with rows a test takes in whole'
echo 'plain weak holds' > src/lib.rs
commit 'fix(src): make it hold'
kept_run "${work}/tree" older rows-edited
kept 0 "red: holds" built-for "every target" \
  "a file under tests that is no Rust, edited by a test commit, has every target built"
git checkout -q -b quoted-base older
echo '// an old test' > 'tests/o"ld.rs'
commit 'feat: an old test git quotes the name of'
git checkout -q -b quoted-edited quoted-base
add_test holds '#[test]'
echo '// an old test, asking more' > 'tests/o"ld.rs'
commit 'test(src): hold it, and ask more of a test git quotes'
echo 'plain weak holds' > src/lib.rs
commit 'fix(src): make it hold'
kept_run "${work}/tree" quoted-base quoted-edited
kept 0 "red: holds" built-for "every target" \
  "a file whose name git quotes, edited by a test commit, has every target built"
git checkout -q -b old-removed older
add_test holds '#[test]'
git rm -q tests/old.rs
commit 'test(src): hold it, and drop an old test'
echo 'plain weak holds' > src/lib.rs
commit 'fix(src): make it hold'
kept_run "${work}/tree" older old-removed
kept 0 "red: holds" built-for "every target" \
  "a program a test commit removes is asked of cargo by no name"
git checkout -q -b bench-edited older
add_test holds '#[test]'
mkdir benches
echo '// how fast it holds' > benches/speed.rs
commit 'test(src): hold it, and time it'
echo 'plain weak holds' > src/lib.rs
commit 'fix(src): make it hold'
kept_run "${work}/tree" older bench-edited
kept 0 "red: holds" built-for "every target" \
  "Rust a test commit touches outside src and tests has every target built"
git checkout -q -b lib-edited older
printf '%s\n' '#[test]' 'fn holds() {}' > tests/added.rs
echo '// tests, asking what only the fix adds' >> src/tests.rs
commit 'test: hold it from outside, and ask more of an old test within'
echo 'plain weak holds' > src/lib.rs
commit 'fix(src): make it hold'
kept_run "${work}/tree" older lib-edited
kept 0 "red: holds" built-for "--lib --test added" \
  "an old test under src a test commit edits has the library's tests built too"

# A compiler that dies by a signal on its threads, where cargo says
# it couldn't compile a crate, is run once more as it comes too.
git checkout -q -b falls main
add_test holds '#[test]'
touch falls
commit 'test(src): hold it where the compiler dies by a signal'
echo 'plain weak holds' > src/lib.rs
commit 'fix(src): make it hold'
RED_FIRST_THREADS=4 kept_run "${work}/tree" main falls
kept 0 "red: holds" built-for "--lib"$'\n'"--lib" \
  "a compiler that dies by a signal on its threads is run once more as it comes, and judged"
if [[ ${said} != *"the compiler broke building main's code on 4 threads"* ||
  ${said} != *"RED_FIRST_THREADS=1"* ]]; then
  echo "FAIL and the run says so, and how to ask for one thread from the start: ${said}" >&2
  failed=1
fi

# A file under `src` that is no Rust has every target built as one
# under `tests` has; a folder's README.md no Rust names is read by
# no build, so it asks for no target; one Rust takes in whole has
# every target built.
git checkout -q -b src-rows-edited older
add_test holds '#[test]'
echo 'rows' > src/rows.txt
commit 'test(src): hold it, with rows the library takes in whole'
echo 'plain weak holds' > src/lib.rs
commit 'fix(src): make it hold'
kept_run "${work}/tree" older src-rows-edited
kept 0 "red: holds" built-for "every target" \
  "a file under src that is no Rust, edited by a test commit, has every target built"
git checkout -q -b note-edited older
add_test holds '#[test]'
mkdir -p src/deep
echo 'What this folder holds.' > src/deep/README.md
echo 'What these tests ask.' > tests/README.md
commit 'test(src): hold it, and say so in the folders it touches'
echo 'plain weak holds' > src/lib.rs
commit 'fix(src): make it hold'
kept_run "${work}/tree" older note-edited
kept 0 "red: holds" built-for "--lib" \
  "a folder's README.md no Rust names, edited by a test commit, asks for no target"
git checkout -q -b note-read-base older
echo 'What this crate holds.' > src/README.md
echo 'const SAID: &str = include_str!("README.md");' >> src/tests.rs
commit 'feat: say what the crate holds, where its tests read it'
git checkout -q -b note-read-edited note-read-base
add_test holds '#[test]'
echo 'What this crate holds, and more.' > src/README.md
commit 'test(src): hold it, and say so where the crate reads it'
echo 'plain weak holds' > src/lib.rs
commit 'fix(src): make it hold'
kept_run "${work}/tree" note-read-base note-read-edited
kept 0 "red: holds" built-for "every target" \
  "a README.md a test's own Rust takes in whole, edited by a test commit, has every target built"
# Where main's Rust names a file for the compiler in words this
# can't read, the list of what Rust names isn't whole, so no note is
# passed by.
git checkout -q -b note-unread-base older
echo 'const FAR: &str = include_str!(concat!());' >> src/tests.rs
commit 'feat: take in a file named by no string'
git checkout -q -b note-unread-edited note-unread-base
add_test holds '#[test]'
mkdir -p src/deep
echo 'What this folder holds.' > src/deep/README.md
commit 'test(src): hold it, and say so beside a name none can read'
echo 'plain weak holds' > src/lib.rs
commit 'fix(src): make it hold'
kept_run "${work}/tree" note-unread-base note-unread-edited
kept 0 "red: holds" built-for "every target" \
  "a README.md is passed by only where every file Rust names could be read"
# Only a note of that one name is passed by: another such file under
# `src` or `tests`, which a test may take in whole in a way this
# doesn't read, has every target built.
git checkout -q -b notes-edited older
add_test holds '#[test]'
mkdir -p src/deep
echo 'What was found here.' > src/deep/NOTES.md
commit 'test(src): hold it, and note what was found'
echo 'plain weak holds' > src/lib.rs
commit 'fix(src): make it hold'
kept_run "${work}/tree" older notes-edited
kept 0 "red: holds" built-for "every target" \
  "a note of another name under src, edited by a test commit, has every target built"

# A build folder named from a folder under the top is the one cargo
# itself would read those words as, asked there.
got=0
rm -f "${work}/built-as"
said=$(cd "${crate_at}/src" && BUILT_AS="${work}/built-as" RED_FIRST_THREADS=4 \
  RED_FIRST_FLOCK="${work}/no-such-flock" CARGO_TARGET_DIR=built-here \
  bash "${check}" main red 2>&1) || got=$?
read=""
[[ ! -e ${work}/built-as ]] || read=$(< "${work}/built-as")
if ((got != 0)) || [[ ${read} != *"/${laid_as}/src/built-here/red-first-"*"/red-first-compiler: ${on_threads}4" ]]; then
  echo "FAIL a build folder named from a folder under the top is named from there: it exited" \
    "${got}, cargo was asked: ${read}, and it said: ${said}" >&2
  failed=1
fi
rm -rf "${work}/tree/built-here" "${crate_at}/src/built-here" "${work}/built-as"

# With the flock a host has, where it has one: a place another shell
# holds is passed over for as long as that shell holds it, and taken
# once it lets go.
if command -v flock > /dev/null 2>&1; then
  mkdir -p "${work}/real/red-first-kept/1"
  exec {other}>> "${work}/real/red-first-kept/1/lock"
  flock -n "${other}"
  real_run() {
    rm -f "${work}/built-into"
    got=0
    said=$(RED_FIRST_FLOCK=flock BUILT_INTO="${work}/built-into" CARGO_TARGET_DIR="${work}/real" \
      bash "${check}" main red 2>&1) || got=$?
  }
  real_run
  kept 0 "red: holds" built-into "${work}/real/red-first-kept/2/built" \
    "a place another shell really holds is passed over"
  exec {other}>&-
  real_run
  kept 0 "red: holds" built-into "${work}/real/red-first-kept/1/built" \
    "and taken once that shell lets go"
else
  echo "red-first-test: no flock here, so the two cases of a place really held weren't run." >&2
fi

exit "${failed}"
