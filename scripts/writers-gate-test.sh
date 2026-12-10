#!/usr/bin/env bash
# The cases of scripts/writers-gate.sh, a writer's own run of a head
# before it lands, in repositories made here and with programs that
# stand in for nix, nix-offload, cargo, rumdl and rustc: each stand-in
# keeps what it was asked and answers as the case orders, so a case
# reads what the run asked for and what it said of the answers. What
# they hold: which checks are asked of a tip and which of a head, whose
# gate names them, when the tests in nix's sandbox are owed at the
# head, when the Mac's type-check is run, falls away or is said as not
# run, that a red lint ends the run before anything else, that a red
# test or a test program that said nothing is a red, what the run
# refuses, that red-first is handed no main but the one fetched, that
# a main that can't be fetched ends the run, that the log says what
# the shell that asked named for it, and that red-first's own word of
# why a head isn't read as a taking back is kept, and no other's.
#
#   writers-gate-test.sh RUN
set -euo pipefail

usage="writers-gate-test.sh RUN"
gate=$(realpath "${1:?Name the run: ${usage}}")
# A shell that names a main or a cargo to red-first, or a place to
# fetch main from, names none to these cases.
unset RED_FIRST_MAIN RED_FIRST_CARGO WRITERS_GATE_FROM
# shellcheck source=scripts/gate-test-kit.sh
source "$(dirname "${BASH_SOURCE[0]}")/gate-test-kit.sh"

# The stand-ins, first on the path. STUB names the folder a case's
# orders lie in and what each was asked is kept in.
export STUB="${work}/orders" XDG_STATE_HOME="${work}/state"
mkdir "${work}/bin"
printf '#!%s\n' "${BASH}" > "${work}/bin/nix"
cat >> "${work}/bin/nix" << 'NIX'
case ${1-} in
  develop)
    shift
    while (($#)) && [[ $1 != -c ]]; do shift; done
    shift
    exec "$@"
    ;;
  eval)
    [[ -f ${STUB}/mac-path ]] || exit 1
    cat "${STUB}/mac-path"
    ;;
  log) echo "test a_check_went_red ... FAILED" ;;
  *) exit 1 ;;
esac
NIX
printf '#!%s\n' "${BASH}" > "${work}/bin/nix-offload"
cat >> "${work}/bin/nix-offload" << 'OFFLOAD'
echo "$*" >> "${STUB}/offload"
sha=${4##*/}
sha=${sha##*rev=}
shift 4
if [[ -f ${STUB}/offload-red ]]; then
  echo "error: Cannot build '/nix/store/a-check.drv'."
  exit 1
fi
mkdir -p "${XDG_STATE_HOME}/nix-offload/passed"
printf '{"check":"%s","dir":null}\n' "$@" > "${XDG_STATE_HOME}/nix-offload/passed/${sha}"
OFFLOAD
printf '#!%s\n' "${BASH}" > "${work}/bin/cargo"
cat >> "${work}/bin/cargo" << 'CARGO'
echo "$*" >> "${STUB}/cargo"
ordered() {
  local code=0
  [[ ! -f ${STUB}/rc-$1 ]] || code=$(< "${STUB}/rc-$1")
  exit "${code}"
}
said() {
  if [[ -f ${STUB}/$1 ]]; then cat "${STUB}/$1"; else printf '%s\n' "${@:2}"; fi
}
case "$*" in
  "fmt --check") ordered fmt ;;
  clippy*) ordered clippy ;;
  metadata*) echo '{"targets":[{"kind":["lib"]},{"kind":["bin"]},{"kind":["test"]},{"kind":["bench"]}]}' ;;
  check*)
    [[ ! -f ${STUB}/rc-mac ]] || printf '%s\n' "error[E0425]: a name only a Mac reads" "  --> src/lib.rs:1:1"
    ordered mac
    ;;
  *--no-run*) ;;
  *--lib)
    said lib "test result: ok. 5 passed; 0 failed; 0 ignored"
    ordered lib
    ;;
  *--doc) echo "test result: ok. 1 passed; 0 failed; 0 ignored" ;;
  *) said rest "test result: ok. 2 passed; 0 failed; 0 ignored" "test result: ok. 2 passed; 0 failed; 0 ignored" ;;
esac
CARGO
# rumdl's says whether the last run's `rc` still stood as a step ran.
printf '#!%s\n' "${BASH}" > "${work}/bin/rumdl"
cat >> "${work}/bin/rumdl" << 'RUMDL'
[[ ! -e ${STUB%/*}/out/rc ]] || echo "rc stood" > "${STUB}/stale"
exit 0
RUMDL
printf '#!%s\n%s\n' "${BASH}" 'exit 1' > "${work}/bin/nix-store"
printf '#!%s\n' "${BASH}" > "${work}/bin/rustc"
cat >> "${work}/bin/rustc" << 'RUSTC'
echo "${STUB}/host"
RUSTC
chmod +x "${work}"/bin/*
export PATH="${work}/bin:${PATH}"

# A gate that names the checks given as those a merge waits for, and
# one more as left for main, laid in the tree here.
names_checks() {
  {
    echo "waits=($*)"
    cat << 'NAMES'
left=(mycelium mycelium-tests-pass-in-dev)
if [[ ${1-} == --asks && ${2-} == --after ]]; then
  printf 'checks.x86_64-linux.%s\n' "${left[@]}"
elif [[ ${1-} == --asks ]]; then
  printf 'checks.x86_64-linux.%s\n' "${waits[@]}"
fi
NAMES
  } > scripts/merge-gate.sh
  git add scripts
}
# A branch cut at a commit, to lay a head on.
cut_at() {
  git checkout -q -b "$1" "$2"
}

# The repository: a main whose gate named eleven, then the main after
# it, whose gate names the Mac's type-check as a twelfth.
git init -q -b main "${work}/origin"
cd "${work}/origin"
mkdir -p nix scripts src/share tests
printf '%s\n' 'exit 0' > nix/counts.sh
printf '%s\n' 'exit 0' > nix/tree.sh
# The stand-in for red-first says which main and which cargo it was
# named, a word of why as red-first opens one, on the other stream,
# unless the case orders it calm, and its last line. A shell's hook
# says the same words first, further along its line. The opening is
# red-first's own, which the script beside the run must hold: until
# the change after 10 December 2026's fourth nothing tied these words
# to those, and the run kept the first line that held them anywhere.
why="red-first: HEAD isn't read as one that only takes main back"
if ! grep -qF "echo \"${why}, since " "${gate%/*}/red-first.sh"; then
  echo "FAIL red-first.sh beside the run opens its word of why as the run reads it: ${why}" >&2
  failed=1
fi
# So are the two lines the run keeps beside: the words a name the
# plain reading alone has is said in, and those a file the reader
# lost its place in is said in, are red-first's own.
alone_said=' is named by the plain reading alone"'
lost_said='" is read here with no place kept in it: '
for words in "${alone_said}" "${lost_said}"; do
  if ! grep -qF "${words}" "${gate%/*}/red-first.sh"; then
    echo "FAIL red-first.sh beside the run says a line the run keeps as the run reads it: ${words}" >&2
    failed=1
  fi
done
cat > scripts/red-first.sh << EOF
echo "a hook says: ${why}, since a hook said so."
[[ -e \${STUB}/calm ]] || echo "${why}, since this stands in; it is judged." >&2
echo "main named by \${RED_FIRST_MAIN-nothing}, cargo by \${RED_FIRST_CARGO-nothing}"
echo "src/tests.rs: draft is named by the plain reading alone"
echo "a hook says: draft is named by the plain reading alone, it says"
echo "red-first: src/ahead.rs is read here with no place kept in it: it stands in." >&2
echo "0 red first, 0 pins that passed before. Named by the plain reading alone: 1."
EOF
printf '%s\n' '[package]' 'name = "fixture"' > Cargo.toml
echo 'pub fn lent() {}' > src/lib.rs
echo 'pub fn given() {}' > src/share/mod.rs
echo '#[test] fn holds() {}' > tests/held.rs
git add nix scripts src tests Cargo.toml
eleven=(counts-only-fall merge-gate-holds mycelium-passes-clippy rust-is-formatted)
names_checks "${eleven[*]}"
before=$(commit "a main whose gate names no check for a Mac")
names_checks "${eleven[*]}" mycelium-type-checks-for-a-mac
main=$(commit "a main whose gate names the Mac's type-check")
# The heads. One cut before the check joined, and its tip on that main.
cut_at older "${before}"
echo 'pub fn older() {}' >> src/lib.rs
git add src
older=$(commit "a head cut before the check joined")
git checkout -q -b old-main "${before}"
git merge -q --no-ff -m "the older head on its main" older
old_tip=$(git rev-parse HEAD)
# One cut on main, and its tip.
cut_at plain "${main}"
echo 'pub fn plain() {}' >> src/lib.rs
git add src
plain=$(commit "a head that changes the library")
git checkout -q main
git checkout -q -b tip
git merge -q --no-ff -m "the head on main" plain
tip=$(git rev-parse HEAD)
# One whose gate can't say its list.
cut_at mute "${main}"
echo 'echo any check at all' > scripts/merge-gate.sh
git add scripts
mute=$(commit "a head whose gate names nothing whole")
# One that changes what main's gate holds to the tests in a debug build.
cut_at shares "${main}"
echo 'pub fn taken() {}' >> src/share/mod.rs
git add src
shares=$(commit "a head that changes src/share")
# One whose test names a file nix's sandbox doesn't hold, and one whose
# test only says the name in a comment.
cut_at names "${main}"
echo '#[test] fn reads() { let _ = include_str!("../README.md"); }' >> tests/held.rs
git add tests
names=$(commit "a head whose test reads a file outside")
cut_at says "${main}"
echo '// README.md says the same' >> tests/held.rs
git add tests
says=$(commit "a head whose test names a file in a comment")
# One a quick lint is red at.
cut_at unkempt "${main}"
printf '%s\n' 'exit 1' > nix/counts.sh
git add nix
unkempt=$(commit "a head whose counts rose")
git checkout -q main
# The same repository as it stood before the check joined, to fetch
# main from.
git clone -q "${work}/origin" "${work}/older-origin" 2> /dev/null
git -C "${work}/older-origin" checkout -q -B main "${before}"
git -C "${work}/older-origin" branch -q old-main "${old_tip}"

# A case's orders, emptied; and the Mac's library and the dev shell's
# laid where the stand-ins say they are.
orders() {
  rm -rf "${STUB}" "${XDG_STATE_HOME}"
  mkdir -p "${STUB}"
}
mac_fetched() {
  mkdir -p "${STUB}/mac/lib/rustlib/aarch64-apple-darwin/lib"
  printf '%s' "${STUB}/mac" > "${STUB}/mac-path"
}
shell_says() {
  mkdir -p "${STUB}/host/lib/rustlib/x86_64-unknown-linux-gnu"
}
# The run, in a checkout cloned of `from` and standing on no branch,
# asked of the shas after it: `code` is how it ended, `log` its log,
# `asked` what nix-offload was asked for and `cargos` what cargo was.
code=0
log=
asked=
cargos=
ran() {
  local from=$1
  shift
  rm -rf "${work}/run" "${work}/out"
  git clone -q "${from}" "${work}/run" 2> /dev/null
  git -C "${work}/run" checkout -q --detach
  attempt "$@"
}
attempt() {
  code=0
  cd "${work}/run"
  WRITERS_GATE_OUT="${work}/out" CARGO_TARGET_DIR="${work}/target" \
    bash "${gate}" "$@" > "${work}/said" 2>&1 || code=$?
  cd "${work}"
  log=$(< "${work}/said")
  [[ ! -f ${work}/out/gate-${1:0:8}.log ]] || log+=$(< "${work}/out/gate-${1:0:8}.log")
  asked=
  [[ ! -f ${STUB}/offload ]] || asked=$(< "${STUB}/offload")
  cargos=
  [[ ! -f ${STUB}/cargo ]] || cargos=$(< "${STUB}/cargo")
}
# Whether the run ended as meant and `words` stand in `where`, or, with
# `lacks`, don't.
check() {
  local meant=$1 has=$2 where=$3 words=$4 why=$5 found=has
  [[ ${where} == *"${words}"* ]] || found=lacks
  if [[ ${code} != "${meant}" || ${found} != "${has}" ]]; then
    echo "FAIL ${why}: it ended ${code}, and what was read ${found} «${words}»: ${where}" >&2
    echo "its log: ${log}" >&2
    failed=1
  fi
}
twelve="checks.x86_64-linux.counts-only-fall checks.x86_64-linux.merge-gate-holds"
twelve+=" checks.x86_64-linux.mycelium-passes-clippy checks.x86_64-linux.rust-is-formatted"
twelve+=" checks.x86_64-linux.mycelium-type-checks-for-a-mac"
at_head="checks.x86_64-linux.counts-only-fall checks.x86_64-linux.merge-gate-holds"
at_head+=" checks.x86_64-linux.rust-is-formatted"

# With a tip, the checks main's gate names are asked of the tip, whole,
# the Mac's type-check among them, and the run's own isn't run.
orders
mac_fetched
shell_says
ran "${work}/origin" "${plain}" "${tip}"
check 0 has "${asked}" "mycelium/${tip} ${twelve}" "a tip is asked for each check main's gate names"
check 0 has "${log}" "the 5 checks a merge waits for, as main's gate names them, at the tip ${tip}" \
  "and the log says whose list and where"
check 0 has "${log}" "type-checked for a Mac on Linux by that check and this step is not run" \
  "the Mac's step falls away where the tip's checks hold it"
check 0 lacks "${cargos}" "aarch64-apple-darwin" "and cargo is asked for no Mac's check"
check 0 lacks "${asked}" "mycelium/${plain}" "nothing is built at the head where it owes no tests there"
check 0 has "${log}" "at-tip-rc=0" "the tip's checks say how they ended"
check 0 has "${log}" "at the tip: Cannot build said 0 times" "and how often nix could not build"
check 0 has "${log}" "tests: programs 4 of 4 listed, passed 10, failed 0" "the tests are counted"
check 0 has "${log}" "0 red first, 0 pins that passed before. Named by the plain reading alone: 1." \
  "red-first's last line is kept, its count of names the plain reading alone has with it"
check 0 has "${log}" $'\n'"src/tests.rs: draft is named by the plain reading alone"$'\n' \
  "and each line that says such a name"
check 0 has "${log}" $'\n'"red-first: src/ahead.rs is read here with no place kept in it: it stands in."$'\n' \
  "and each that says a file red-first's reader lost its place in"
check 0 lacks "${log}" "it says" "and no line that holds those words and ends otherwise"
check 0 has "${log}" $'\n'"${why}, since this stands in; it is judged."$'\n' \
  "and its word of why a head isn't read as a taking back, a line of its own"
check 0 lacks "${log}" "a hook said so" "and no line that holds those words further along"
check 0 lacks "${log}" "RED_FIRST_MAIN was set" "a run asked with no main named says nothing of one"
check 0 lacks "${log}" "WRITERS_GATE_FROM" "nor of where main is fetched from, where it is origin"
check 0 lacks "${log}" "RED_FIRST_CARGO" "nor of a cargo named to red-first"
kept=$(sha256sum "${XDG_STATE_HOME}/nix-offload/passed/${tip}" | cut -d' ' -f1)
carried="not carried"
summed="no sum"
if [[ -f ${work}/out/passed-${tip} && -f ${work}/out/passed-sum ]]; then
  carried=$(sha256sum "${work}/out/passed-${tip}" | cut -d' ' -f1)
  summed=$(< "${work}/out/passed-sum")
fi
if [[ "${carried} ${summed}" != "${kept} ${kept}" ]]; then
  echo "FAIL the keeper's record of the tip is brought out unchanged with its sum: ${kept} ${carried} ${summed}" >&2
  failed=1
fi
said_rc=$(< "${work}/out/rc")
if [[ ${said_rc} != rc=0 ]]; then
  echo "FAIL a run that ended well says rc=0 in its rc file: ${said_rc}" >&2
  failed=1
fi
# A second run in that folder reads nothing the first left: not its
# `rc` while a step runs, nor what nix said of the tip then.
echo "error: Cannot build '/nix/store/the-last-runs.drv'." >> "${work}/out/at-tip-${tip:0:8}.log"
orders
mac_fetched
shell_says
attempt "${plain}" "${tip}"
check 0 has "${log}" "at the tip: Cannot build said 0 times" \
  "a run in a folder used before counts none of the last run's words"
if [[ -e ${STUB}/stale ]]; then
  echo "FAIL the last run's rc is gone before a step of the next runs: it stood" >&2
  failed=1
fi

# A main named to red-first where the run is asked is named to no
# step of it, and the log says so: until the change after 10 December
# 2026's third the run handed it on, and a head was read against
# whatever line the shell named.
orders
mac_fetched
shell_says
RED_FIRST_MAIN=theirs RED_FIRST_CARGO="" ran "${work}/origin" "${plain}" "${tip}"
check 0 has "${log}" "RED_FIRST_MAIN was set where this was asked, to «theirs», and is unset here" \
  "a run asked with a main named to red-first says which, and that it is unset"
check 0 lacks "${log}" "RED_FIRST_CARGO" \
  "and a cargo named as nothing, which red-first reads as none named, is not said"
named="nothing kept"
[[ ! -f ${work}/out/red-first.out ]] || named=$(< "${work}/out/red-first.out")
check 0 has "${named}" "main named by nothing" "and red-first is named none"

# A red-first that says no word of why leaves its last line alone in
# the log, and the run ends as its steps did. And what the shell
# that asked names for the run is said: a cargo for red-first, which
# is handed on, a main named as nothing, and where main is fetched
# from. A place main can't be fetched from ends the run before a
# step: until the change after 10 December 2026's fourth it went on,
# reading the head against the main its checkout last held.
orders
mac_fetched
shell_says
: > "${STUB}/calm"
RED_FIRST_MAIN="" RED_FIRST_CARGO=cargo WRITERS_GATE_FROM="${work}/origin" \
  ran "${work}/origin" "${plain}" "${tip}"
check 0 has "${log}" "0 red first, 0 pins that passed before." \
  "a red-first that says no word of why has its last line kept"
check 0 lacks "${log}" "isn't read as one that only takes main back" "and no word of why beside it"
check 0 has "${log}" "RED_FIRST_MAIN was set where this was asked, to «», and is unset here" \
  "a main named as nothing is said as set and unset"
check 0 has "${log}" "RED_FIRST_CARGO names cargo: red-first runs that as cargo" \
  "a cargo named to red-first is said"
check 0 has "${log}" "WRITERS_GATE_FROM names ${work}/origin: main is fetched from there" \
  "and so is where main is fetched from, where it isn't origin"
named="nothing kept"
[[ ! -f ${work}/out/red-first.out ]] || named=$(< "${work}/out/red-first.out")
check 0 has "${named}" "main named by nothing, cargo by cargo" "and the cargo is handed on"
orders
WRITERS_GATE_FROM="${work}/nowhere" ran "${work}/origin" "${plain}" "${tip}"
check 1 has "${log}" "main can't be fetched from ${work}/nowhere, so nothing here says what main holds" \
  "a main that can't be fetched ends the run"
check 1 lacks "${log}" "fmt-rc=" "before any step of it"
said_rc=$(< "${work}/out/rc")
if [[ ${said_rc} != rc=no-main ]]; then
  echo "FAIL a run that couldn't fetch main says so in its rc file: ${said_rc}" >&2
  failed=1
fi

# With no tip the head's own gate names what is built at the head, but
# clippy and the Mac's type-check, which cargo runs.
orders
mac_fetched
shell_says
ran "${work}/origin" "${plain}"
check 0 has "${asked}" "mycelium/${plain} ${at_head}" "a head with no tip is asked for its own gate's checks but cargo's two"
check 0 lacks "${asked}" "mycelium-passes-clippy" "clippy isn't built in nix at a head"
check 0 has "${log}" "the head's own gate is asked what a merge waits for: 5 checks (main's gate names 5)" \
  "and the log says whose list"
check 0 has "${log}" "mac: the head is type-checked for a Mac on Linux" "the Mac's step is run at a head"
check 0 has "${cargos}" "check --locked --keep-going --target aarch64-apple-darwin --all-targets" \
  "by cargo, for the Mac"
check 0 has "${log}" "so the tests in nix's sandbox are not owed at the head and are not run" \
  "a head that changes the library alone owes no tests in nix"
# A head cut before a check joined main's list is asked for its own.
orders
ran "${work}/origin" "${older}"
check 0 has "${log}" "the head's own gate is asked what a merge waits for: 4 checks (main's gate names 5)" \
  "a head cut before a check joined is asked for the checks its own gate names"
check 0 lacks "${asked}" "mycelium-type-checks-for-a-mac" "and never for the one its flake doesn't hold"
check 0 has "${log}" "MAC NOT RUN: the cache lacks the Mac's rustc path" \
  "a Mac's library the cache lacks is said as not run, and is no red"
# One whose gate can't say its list is asked for main's.
orders
ran "${work}/origin" "${mute}"
check 0 has "${log}" "the head's own gate did not say its list, so main's is asked of the head" \
  "a head whose gate names nothing whole is asked for main's list"
check 0 has "${asked}" "mycelium/${mute} ${at_head}" "main's, but cargo's two"

# The tests in nix's sandbox are owed where the head changes what main's
# gate holds to them, and where a test it adds reads outside the sandbox.
orders
ran "${work}/origin" "${shares}"
check 0 has "${log}" "the head changes src/share/mod.rs, which main's gate holds to the tests in a debug build" \
  "a head that changes src/share is read as owing the tests in nix"
check 0 has "${asked}" "mycelium/${shares} ${at_head} checks.x86_64-linux.mycelium-tests-pass-in-dev" \
  "and they are built at the head with the rest, as one build"
orders
ran "${work}/origin" "${names}"
check 0 has "${log}" "tests/held.rs: +#[test] fn reads()" "a test line naming a file outside the sandbox is said"
check 0 has "${asked}" "checks.x86_64-linux.mycelium-tests-pass-in-dev" "and owes the tests in nix"
orders
ran "${work}/origin" "${says}"
check 0 lacks "${asked}" "mycelium-tests-pass-in-dev" "a comment's line owes none"

# A red lint ends the run before anything else is asked.
orders
ran "${work}/origin" "${unkempt}"
check 1 has "${log}" "counts-rc=1" "a head whose counts rose is red"
check 1 has "${log}" "a quick lint is red, so clippy, red-first" "and the run says nothing else was run"
check 1 lacks "${cargos}" "clippy" "clippy isn't run after a red lint"
if [[ -n ${asked} ]]; then
  echo "FAIL nix is asked for nothing after a red lint: ${asked}" >&2
  failed=1
fi
orders
echo 1 > "${STUB}/rc-fmt"
ran "${work}/origin" "${plain}"
check 1 has "${log}" "fmt-rc=1" "a head rustfmt would change is red"

# A red test is a red, named in the log; so is clippy; so is a test
# program that said no result.
orders
printf '%s\n' "test a_lend_is_refused ... FAILED" "test result: FAILED. 4 passed; 1 failed; 0 ignored" > "${STUB}/lib"
echo 101 > "${STUB}/rc-lib"
ran "${work}/origin" "${plain}"
check 1 has "${log}" "test a_lend_is_refused ... FAILED" "a failed test is named in the log"
check 1 has "${log}" "tests: programs 4 of 4 listed, passed 9, failed 1" "and counted"
orders
echo 101 > "${STUB}/rc-clippy"
ran "${work}/origin" "${plain}"
check 1 has "${log}" "CLIPPY IS RED" "a red clippy is a red"
check 1 has "${log}" "tests: programs 4 of 4 listed" "and the tests are still run and counted"
orders
echo "test result: ok. 2 passed; 0 failed; 0 ignored" > "${STUB}/rest"
ran "${work}/origin" "${plain}"
check 1 has "${log}" "COUNT IS RED: 3 test programs said a result and cargo lists 4" \
  "a test program that said no result is a red"

# The Mac's step: red where cargo's check is; not run, and no red,
# where the dev shell's rustc doesn't say where its library is.
orders
mac_fetched
shell_says
echo 101 > "${STUB}/rc-mac"
ran "${work}/origin" "${plain}"
check 1 has "${log}" "MAC IS RED: the head does not type-check for a Mac" "a head a Mac can't compile is red"
check 1 has "${log}" "error[E0425]: a name only a Mac reads" "and the log says what cargo said first"
orders
mac_fetched
ran "${work}/origin" "${plain}"
check 0 has "${log}" "MAC NOT RUN: the dev shell's own rustc did not say where its library is" \
  "a dev shell that doesn't say where its library is leaves the step not run, and is no red"
# Where main's gate doesn't name the check, the step reads the tip's tree.
orders
mac_fetched
shell_says
ran "${work}/older-origin" "${older}" "${old_tip}"
check 0 has "${log}" "mac: the tip ${old_tip:0:12} (the head as it lands on main) is type-checked for a Mac on Linux" \
  "where main's gate names no check for a Mac the run type-checks the tip's tree"
check 0 has "${log}" "the 4 checks a merge waits for, as main's gate names them, at the tip ${old_tip}" \
  "and the tip is asked for the checks that main names"

# A tip nix can't build a check at is a red.
orders
touch "${STUB}/offload-red"
ran "${work}/origin" "${plain}" "${tip}"
check 1 has "${log}" "at-tip-rc=1" "a tip a check fails at is red"
check 1 has "${log}" "at the tip: Cannot build said 1 times" "and the log counts what nix could not build"
tips_log=$(< "${work}/out/at-tip-${tip:0:8}.log")
check 1 has "${tips_log}" "test a_check_went_red ... FAILED" "and the failed check's own words are kept beside it"

# What it refuses: a sha that isn't whole, a word too many, and a
# checkout standing on a branch at another commit, which is somebody's
# work. One standing on a branch at the head itself is run.
orders
ran "${work}/origin" "${plain:0:12}"
check 2 has "${log}" "${plain:0:12} isn't a whole sha" "a short sha is refused"
ran "${work}/origin" "${plain}" "${tip}" "${tip}"
check 2 has "${log}" "it takes a head and, where one is made, its tip" "a word too many is refused"
ran "${work}/origin" "${plain}" main
check 2 has "${log}" "main isn't a whole sha" "a tip named by a branch is refused"
rm -rf "${work}/run" "${work}/out"
git clone -q "${work}/origin" "${work}/run" 2> /dev/null
attempt "${plain}"
check 2 has "${log}" "stands on main, which isn't ${plain:0:12}" "a checkout on a branch at another commit is refused"
stood=$(git -C "${work}/run" symbolic-ref -q --short HEAD) || stood="no branch"
if [[ ${stood} != main ]]; then
  echo "FAIL a refused checkout is left on its branch: it stands on ${stood}" >&2
  failed=1
fi
orders
attempt "${main}"
check 0 has "${log}" "head ${main} base ${main} tip none" "a checkout on a branch at the head itself is run"

finish
