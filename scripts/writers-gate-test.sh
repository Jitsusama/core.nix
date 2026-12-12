#!/usr/bin/env bash
# The cases of scripts/writers-gate.sh, a writer's own run of a head
# before it lands, in repositories made here and with programs that
# stand in for nix, nix-offload, cargo, rumdl and rustc: each stand-in
# keeps what it was asked and answers as the case orders, so a case
# reads what the run asked for and what it said of the answers. The
# stand-in for cargo also keeps the commit and the state of the tree
# it was run in, counts a test program for each file under tests/
# there, and fails the test `breaks_on_plain` where the tree holds
# both it and what the head `plain` changes. What
# they hold: that with a tip the tests and their count are the tip's
# tree's, in a checkout kept for it, moved from tip to tip and left
# with nothing of an earlier run, and with no tip the head's; that a
# tip which doesn't hold the head, or can't be had, ends the run
# before a step; which checks are asked of a tip and which of a head, whose
# gate names them, when the tests in nix's sandbox are owed at the
# head, when the Mac's type-check is run, falls away or is said as not
# run, that a red lint ends the run before anything else, that a red
# test or a test program that said nothing is a red, what the run
# refuses, that red-first is handed no main but the one fetched, that
# a main that can't be fetched ends the run, that the log says what
# the shell that asked named for it, and that red-first's own word of
# why a head isn't read as a taking back is kept, and no other's.
#
# Long because each case runs in the one repository and with the one
# set of stand-ins made at the top, and the cases of the tip's
# checkout lean on what the run before them left there: split, each
# half would make them again.
#
#   writers-gate-test.sh RUN
set -euo pipefail

usage="writers-gate-test.sh RUN"
gate=$(realpath "${1:?Name the run: ${usage}}")
# The folder the run lies in, where red-first lies beside it: kept
# before the kit below names a copy of the run where a crate under a
# folder is asked of.
beside_run=${gate%/*}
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
    of=
    while (($#)) && [[ $1 != -c ]]; do
      of+=" $1"
      shift
    done
    echo "shell${of}" >> "${STUB}/shells"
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
stands=$(git rev-parse HEAD 2> /dev/null) || stands=nowhere
left=$(git status --short 2> /dev/null | grep -c .) || left=0
echo "${stands} left=${left} $*" >> "${STUB}/cargo-at"
echo "${CARGO_TARGET_DIR:-none} $*" >> "${STUB}/cargo-kept"
# Whether the run handed this program the file it holds its own
# checkout by, and whether that file is held as this is asked.
if { true >&9; } 2> /dev/null; then echo "open $*"; else echo "closed $*"; fi >> "${STUB}/cargo-fd"
if [[ -n ${HELD_ASKED:-} ]]; then
  exec {probe}>> "${HELD_ASKED}"
  if flock -n "${probe}" 2> /dev/null; then echo "free $*"; else echo "held $*"; fi >> "${STUB}/cargo-held"
  exec {probe}>&-
fi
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
  metadata*)
    printf '{"targets":[{"kind":["lib"]},{"kind":["bin"]}'
    for each in tests/*.rs; do
      [[ ! -e ${each} ]] || printf ',{"kind":["test"]}'
    done
    echo ',{"kind":["bench"]}]}'
    ;;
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
  *)
    if [[ -f ${STUB}/rest ]]; then
      cat "${STUB}/rest"
      exit 0
    fi
    # The command's own tests, then each file under tests/ in the tree
    # this is run in.
    code=0
    echo "test result: ok. 2 passed; 0 failed; 0 ignored"
    for each in tests/*.rs; do
      [[ -e ${each} ]] || continue
      if grep -q breaks_on_plain "${each}" && grep -q 'fn plain' src/lib.rs; then
        echo "test breaks_on_plain ... FAILED"
        echo "test result: FAILED. 0 passed; 1 failed; 0 ignored"
        code=101
      else
        echo "test result: ok. 2 passed; 0 failed; 0 ignored"
      fi
    done
    exit "${code}"
    ;;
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
# A host with no flock, as a Mac's check is, is given one that says
# a file is held while ${work}/held-said stands: the gate ends every
# run with a tip where it finds none. The cases of a file another
# shell really holds run only with the host's own.
real_flock=1
if ! command -v flock > /dev/null 2>&1; then
  real_flock=0
  printf '#!%s\n' "${BASH}" > "${work}/bin/flock"
  cat >> "${work}/bin/flock" << 'FLOCK'
[[ ! -e ${STUB%/*}/held-said ]]
FLOCK
  echo "writers-gate-test: no flock here, so the cases of a hold really held weren't run." >&2
fi
holds() {
  exec {others}> "$1"
  if ((real_flock)); then flock -n "${others}"; else : > "${work}/held-said"; fi
}
lets_go() {
  exec {others}>&-
  rm -f "${work}/held-said"
}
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
into "${work}/origin"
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
if ! grep -qF "echo \"${why}, since " "${beside_run}/red-first.sh"; then
  echo "FAIL red-first.sh beside the run opens its word of why as the run reads it: ${why}" >&2
  failed=1
fi
# So are the two lines the run keeps beside: the words a name the
# plain reading alone has is said in, and those a file the reader
# lost its place in is said in, are red-first's own.
alone_said=' is named by the plain reading alone"'
lost_said='" is read here with no place kept in it: '
# And the words a case that only changed file is said in, which the
# run looks for where the tests ran.
moved_said='echo "moved, the same words in another file: '
for words in "${alone_said}" "${lost_said}" "${moved_said}"; do
  if ! grep -qF "${words}" "${beside_run}/red-first.sh"; then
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
[[ ! -f \${STUB}/moved ]] || cat "\${STUB}/moved"
echo "0 red first, 0 pins that passed before. Named by the plain reading alone: 1."
EOF
printf '%s\n' '[package]' 'name = "fixture"' > Cargo.toml
echo 'pub fn lent() {}' > src/lib.rs
echo 'pub fn given() {}' > src/share/mod.rs
echo '#[test] fn holds() {}' > tests/held.rs
echo '*.kept' > .gitignore
git add nix scripts src tests Cargo.toml .gitignore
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
# One whose last commit says it was made an hour before these cases.
cut_at aged "${main}"
echo 'pub fn aged() {}' >> src/lib.rs
git add src
hour_ago=$(($(date +%s) - 3600))
aged=$(GIT_COMMITTER_DATE="@${hour_ago} +0000" commit "a head an hour old")
TZ=UTC0 printf -v aged_said '%(%FT%TZ)T' "${hour_ago}"
# One whose last commit is dated two hours after these cases began.
cut_at ahead "${main}"
echo 'pub fn ahead() {}' >> src/lib.rs
git add src
ahead=$(GIT_COMMITTER_DATE="@$((hour_ago + 10800)) +0000" commit "a head dated two hours on")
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
# One whose test of that kind is a src file's own.
cut_at within "${main}"
printf '%s\n' '#[cfg(test)]' \
  'mod tests { #[test] fn reads() { let _ = include_str!("../README.md"); } }' >> src/lib.rs
git add src
within=$(commit "a head whose src file's own test reads a file outside")
# One a quick lint is red at.
cut_at unkempt "${main}"
printf '%s\n' 'exit 1' > nix/counts.sh
git add nix
unkempt=$(commit "a head whose counts rose")
# A main whose gate names two checks of a larger repository's own,
# which read the crate's folder, after the crate's own, and says
# them alone where asked for them; a head cut on it, and its tip.
cut_at roomy "${main}"
cat > scripts/merge-gate.sh << 'ROOMY'
own=(counts-only-fall merge-gate-holds mycelium-passes-clippy rust-is-formatted
  mycelium-type-checks-for-a-mac)
around=(reads-the-crate reads-it-too)
left=(mycelium mycelium-tests-pass-in-dev)
case "$*" in
  "--asks --after") printf 'checks.x86_64-linux.%s\n' "${left[@]}" ;;
  "--asks --around") printf 'checks.x86_64-linux.%s\n' "${around[@]}" ;;
  --asks) printf 'checks.x86_64-linux.%s\n' "${own[@]}" "${around[@]}" ;;
  *) ;;
esac
ROOMY
git add scripts
roomy=$(commit "a main whose gate names checks around the crate")
cut_at roomed "${roomy}"
echo 'pub fn roomed() {}' >> src/lib.rs
git add src
roomed=$(commit "a head on the main whose gate names checks around the crate")
git checkout -q -b roomed-tip "${roomy}"
git merge -q --no-ff -m "that head on its main" roomed
roomed_tip=$(git rev-parse HEAD)
# And a head on that main whose own gate says, among those around, a
# line that is no check's name.
cut_at shapeless "${roomy}"
sed -i 's|"--asks --around") printf|"--asks --around") echo "no check; a word of its own"; printf|' \
  scripts/merge-gate.sh
git add scripts
shapeless=$(commit "a head whose gate names no check among those around the crate")
# A main that gained a test program since `plain` was cut, and one
# after it that gained a test which breaks on what `plain` changes;
# and the tip of `plain` on each: only a tip's tree holds both what
# main gained and what the head changes. Each commit here adds a line
# to the one file `said`, so the two sides are merged taking main's.
cut_at more "${main}"
echo '#[test] fn more() {}' > tests/more.rs
git add tests
more=$(commit "a main that gained a test program")
git checkout -q -b more-tip
git merge -q --no-ff -X ours -m "the head on the main that gained a program" plain > /dev/null
more_tip=$(git rev-parse HEAD)
cut_at gained "${more}"
echo '#[test] fn breaks_on_plain() {}' > tests/gained.rs
git add tests
gained=$(commit "a main that gained a test the head breaks")
git checkout -q -b gained-tip
git merge -q --no-ff -X ours -m "the head on the main that gained a test it breaks" plain > /dev/null
gained_tip=$(git rev-parse HEAD)
git checkout -q main
# The same repository once main gained those, to fetch main from.
git clone -q "${work}/origin" "${work}/later-origin" 2> /dev/null
git -C "${work}/later-origin" checkout -q -B main "${gained}"
git -C "${work}/later-origin" branch -q more-tip "${more_tip}"
git -C "${work}/later-origin" branch -q gained-tip "${gained_tip}"
# The same repository where main's gate names checks around the
# crate, to fetch main from.
git clone -q "${work}/origin" "${work}/roomy-origin" 2> /dev/null
git -C "${work}/roomy-origin" checkout -q -B main "${roomy}"
git -C "${work}/roomy-origin" branch -q roomed-tip "${roomed_tip}"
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
# Where the run is told to keep its target folders.
target=${work}/target
# Where cargo was run: `tests_ran` how often for a test or the count
# of programs, `tests_elsewhere` how many of those anywhere but at the
# commit named with nothing changed or untracked there.
tests_ran=0
tests_elsewhere=0
ran_at() {
  local lines=
  [[ ! -f ${STUB}/cargo-at ]] || lines=$(grep -E ' (test|metadata) ' "${STUB}/cargo-at") || lines=
  tests_ran=$(grep -c . <<< "${lines}") || tests_ran=0
  tests_elsewhere=$(grep -c -v "^$1 left=0 " <<< "${lines}") || tests_elsewhere=0
  [[ -n ${lines} ]] || tests_elsewhere=0
}
# Where a run in the checkout named keeps its tip's checkout, under
# the target folder named: `tip-` and a short sum of where the run's
# checkout lies, as git says it.
kept_for() {
  local top named
  top=$(git -C "$1" rev-parse --show-toplevel)
  named=$(printf '%s' "${top}" | sha256sum)
  echo "$2/gate/tip-${named:0:12}"
}
# Whether each of cargo's five test askings kept its build under the
# folder named, and none anywhere else.
built_under() {
  local kept elsewhere lines=""
  [[ ! -f ${STUB}/cargo-kept ]] || lines=$(grep -E ' test ' "${STUB}/cargo-kept") || lines=
  kept=$(grep -c . <<< "${lines}") || kept=0
  elsewhere=$(grep -c -v -E "^$1/(lib|rest) " <<< "${lines}") || elsewhere=0
  [[ -n ${lines} ]] || elsewhere=0
  if [[ "${kept} ${elsewhere}" != "5 0" ]]; then
    echo "FAIL $2: cargo was asked ${kept} times for a test," \
      "${elsewhere} of them built anywhere but under ${1}" >&2
    cut -c1-160 "${STUB}/cargo-kept" >&2
    failed=1
  fi
}
# Whether every test and the count ran at the commit named, six
# askings of cargo in all.
tests_at() {
  ran_at "$1"
  if [[ "${tests_ran} ${tests_elsewhere}" != "6 0" ]]; then
    echo "FAIL $2: cargo was asked ${tests_ran} times for a test or the count," \
      "${tests_elsewhere} of them anywhere but at ${1:0:12} with nothing left there" >&2
    cut -c1-160 "${STUB}/cargo-at" >&2
    failed=1
  fi
}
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
  WRITERS_GATE_OUT="${work}/out" CARGO_TARGET_DIR="${target}" \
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
check 0 lacks "${log}" "of those 5" \
  "a gate that names no check around the crate has none counted apart, though it answers the asking for them with its whole list"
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
check 0 lacks "${log}" "WRITERS_GATE_FROM" "nor of a place named for main, where it is origin"
check 0 has "${log}" "main is fetched from ${work}/origin, as git reads origin by" \
  "and it says the address git reads origin as"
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
# An address handed for main that names someone and a key before its
# host is said without them, in each line that says it.
orders
WRITERS_GATE_FROM="https://someone:a-key@127.0.0.1:1/main" ran "${work}/origin" "${plain}" "${tip}"
check 1 has "${log}" "main can't be fetched from https://127.0.0.1:1/main, so nothing here says" \
  "a main that can't be fetched from an address handed with a key ends the run"
check 1 has "${log}" "WRITERS_GATE_FROM names https://127.0.0.1:1/main: main is fetched from there" \
  "and the address is said without who it names"
check 1 lacks "${log}" "a-key" "and the key is in no line of the log"
# The host is read where curl reads it: after the last @ before the
# first slash, question mark or hash. A key that holds an @ is so
# left out whole by each line the gate itself says, and by git's
# own word of the fetch, which leaves a key out only as far as its
# first @. An address whose @ stands past a question mark or a hash
# and before any slash is read as two hosts by git and by curl, and
# a key that holds either mark looks the same: it is not said.
orders
WRITERS_GATE_FROM="https://someone:a=k@ey@127.0.0.1:1/main" ran "${work}/origin" "${plain}" "${tip}"
check 1 has "${log}" "main can't be fetched from https://127.0.0.1:1/main, so nothing here says" \
  "a key that holds an @ is left out whole where the gate says main can't be fetched"
check 1 has "${log}" "WRITERS_GATE_FROM names https://127.0.0.1:1/main: main is fetched from there" \
  "and where it says what the asking shell named"
check 1 lacks "${log}" "ey@127.0.0.1" "and git's own word of the fetch says no tail of it"
orders
WRITERS_GATE_FROM="https://127.0.0.1:1?@host.invalid/main" ran "${work}/origin" "${plain}" "${tip}"
check 1 has "${log}" "WRITERS_GATE_FROM names an address not said: an @ stands past its host's end: main is" \
  "an address whose @ stands past a question mark and before any slash is not said"
check 1 lacks "${log}" "WRITERS_GATE_FROM names https://host.invalid/main" \
  "and no line of the gate's says main is fetched from a host it wasn't asked of"
orders
WRITERS_GATE_FROM="https://someone:a=k?ey@127.0.0.1:1/main" ran "${work}/origin" "${plain}" "${tip}"
check 1 has "${log}" "main can't be fetched from an address not said: an @ stands past its host's end, so" \
  "a key that holds a question mark is not said where the gate says main can't be fetched"
check 1 lacks "${log}" "a=k" "and no part of the key is in any line of the log"
# An address git hands to a helper of its own is the helper's to
# read: where an @ stands in it the log names the helper and says
# no more of it, and where none does it is said as handed, so the
# log still says where main was asked for. The helper here says
# the address it was handed, as one may.
printf '#!%s\n' "${BASH}" > "${work}/bin/git-remote-far"
cat >> "${work}/bin/git-remote-far" << 'FAR'
echo "far was handed $2" >&2
exit 1
FAR
chmod +x "${work}/bin/git-remote-far"
orders
WRITERS_GATE_FROM="far::someone:a-key@host.invalid/main" ran "${work}/origin" "${plain}" "${tip}"
check 1 has "${log}" \
  "WRITERS_GATE_FROM names an address not said: an @ stands in what git hands its helper far: main is" \
  "an address handed to a helper of git's with an @ in it is not said but for the helper"
check 1 has "${log}" $'\n'"far was handed host.invalid/main" \
  "what the helper says of the fetch is kept, without who stood before an @ in it"
check 1 lacks "${log}" "a-key" "and the key in it is in no line of the log"
orders
WRITERS_GATE_FROM="far::host.invalid/main" ran "${work}/origin" "${plain}" "${tip}"
rm -f "${work}/bin/git-remote-far"
check 1 has "${log}" "WRITERS_GATE_FROM names far::host.invalid/main: main is fetched from there" \
  "an address handed to a helper with no @ in it is said as handed"
check 1 has "${log}" "main can't be fetched from far::host.invalid/main, so nothing" \
  "in each line that says it"
# A helper's name may open with a digit, and a scheme git doesn't
# know is a helper's too: neither is said where an @ stands before
# its host's end.
orders
WRITERS_GATE_FROM="9far::someone:a-key@host.invalid/main" ran "${work}/origin" "${plain}" "${tip}"
check 1 has "${log}" "an address not said: an @ stands in what git hands its helper 9far: main is" \
  "a helper whose name opens with a digit is read as one"
check 1 lacks "${log}" "a-key" "and the key handed it is in no line of the log"
orders
WRITERS_GATE_FROM="nope://someone:a-key@host.invalid/main" ran "${work}/origin" "${plain}" "${tip}"
check 1 has "${log}" \
  "names an address not said: an @ or a percent sign stands before its host's end: main is" \
  "an address of a scheme that is neither curl's nor ssh's is not said where an @ stands in it"
check 1 lacks "${log}" "a-key" "and its key is in no line of the log"
# A shell that has git trace its askings has git say each address
# it is handed, whole: an address the gate doesn't say is named as
# one there too, so no reading of its host is laid in the log, and
# the key of one it does say is left out.
orders
GIT_TRACE=1 WRITERS_GATE_FROM="https://someone:a=k?ey@127.0.0.1:1/main" \
  ran "${work}/origin" "${plain}" "${tip}"
check 1 has "${log}" "ls-remote --get-url 'an address not said'" \
  "git's own trace of an asking is kept, with an address that isn't said named as one"
check 1 has "${log}" "fetch -q --no-tags 'an address not said'" \
  "as is its trace of the fetch"
check 1 lacks "${log}" "a=k" "so a traced run lays no part of the key in the log"
check 1 lacks "${log}" "127.0.0.1:1/main" "nor a host that only one reading of the address names"
if compgen -G "${work}/out/fetch-*.words" > /dev/null; then
  echo "FAIL git's own words of an asking are left in no file once they are read" >&2
  failed=1
fi
# Git hands ssh all that stands before an ssh address's first slash,
# and ssh reads its host after the last @ there, a question mark
# before it or none; in ssh's short form, before the first colon.
# The ssh here says who it was asked for, as ssh's own words do, and
# runs what it was asked to run on this machine.
mkdir -p "${work}/far"
printf '#!%s\n' "${BASH}" > "${work}/far/ssh"
cat >> "${work}/far/ssh" << 'SSH'
at=
asks=
for word; do
  at=${asks}
  asks=${word}
done
echo "${at}: a word of ssh's own" >&2
echo "asked as ssh://${at#*:}/ here" >&2
printf 'ssh://wh\377o@far.invalid/ is told too\n' >&2
echo "who@far.invalid: an @ of ssh's own" >&2
echo "what stood as [kestrel.invalid]@ is told" >&2
eval "exec git ${asks#git-}"
SSH
chmod +x "${work}/far/ssh"
orders
GIT_SSH="${work}/far/ssh" WRITERS_GATE_FROM="ssh://someone:a=k?ey@host.invalid/main" \
  ran "${work}/origin" "${plain}" "${tip}"
check 1 has "${log}" "WRITERS_GATE_FROM names ssh://host.invalid/main: main is fetched from there" \
  "an ssh address is said from the host ssh reads, past a key that holds a question mark"
check 1 has "${log}" $'\n'"host.invalid: a word of ssh's own" \
  "and what ssh says of the fetch is kept, without who it was asked for"
check 1 has "${log}" $'\n'"asked as ssh://host.invalid/ here" \
  "and a line that says an ssh address with part of a key before its host says the host alone"
check 1 lacks "${log}" "a=k" "so no part of the key is in any line of the log"
orders
GIT_SSH="${work}/far/ssh" WRITERS_GATE_FROM="a=k@ey@host.invalid:main" \
  ran "${work}/origin" "${plain}" "${tip}"
check 1 has "${log}" "WRITERS_GATE_FROM names host.invalid:main: main is fetched from there" \
  "an address in ssh's short form is said from its host"
check 1 has "${log}" $'\n'"host.invalid: a word of ssh's own" \
  "and what ssh says of that fetch is kept, without who it was asked for"
check 1 lacks "${log}" "a=k" "so no part of a key that stood before the host is in the log"
# Where no @ stands before the short form's first colon and one
# stands past it, git asks the host before that colon and hands it
# the rest as a path, so what stands before the @ may be a key: the
# address is not said, and git's own word of the path loses it. An
# @ in the path of one that names its host plainly is said as
# handed.
orders
GIT_SSH="${work}/far/ssh" WRITERS_GATE_FROM="someone:a-key@host.invalid:main" \
  ran "${work}/origin" "${plain}" "${tip}"
check 1 has "${log}" "WRITERS_GATE_FROM names an address not said: an @ stands past its host's end: main is" \
  "a short form with a colon before its @ is not said"
check 1 has "${log}" $'\n'"someone: a word of ssh's own" \
  "git having asked ssh for the host before that colon"
check 1 lacks "${log}" "a-key" "and no line of the log holds what stood between the colon and the @"
orders
GIT_SSH="${work}/far/ssh" WRITERS_GATE_FROM="who@host.invalid:kept/a@b" \
  ran "${work}/origin" "${plain}" "${tip}"
check 1 has "${log}" "WRITERS_GATE_FROM names host.invalid:kept/a@b: main is fetched from there" \
  "a short form that names its host plainly is said from it, an @ in its path with it"
# Git reads a percent sign and the two letters after it as one
# letter before it finds an ssh address's host, so one that holds
# such a sign before its first slash is not said, and the key is
# left out of ssh's words as git read it.
orders
GIT_SSH="${work}/far/ssh" WRITERS_GATE_FROM="ssh://a%2Dkey@host.invalid/main" \
  ran "${work}/origin" "${plain}" "${tip}"
check 1 has "${log}" \
  "names an address not said: a percent sign stands before its host's end: main is" \
  "an ssh address with a percent sign before its host's end is not said"
check 1 has "${log}" $'\n'"host.invalid: a word of ssh's own" \
  "and what ssh says of it is kept, without the key as git read it"
check 1 lacks "${log}" "a-key" "so the key is in no line as git read it"
check 1 lacks "${log}" "a%2Dkey" "nor as it was handed"
# Git asks the host that stands in brackets before an @, and not
# the one after it, so an ssh address with a bracket before an @ in
# its host is not said in either form, and no line names the host
# nothing was asked of; one whose brackets follow its @ names its
# host plainly and is said from it.
orders
GIT_SSH="${work}/far/ssh" WRITERS_GATE_FROM="[kestrel.invalid]@osprey.invalid:main" \
  ran "${work}/origin" "${plain}" "${tip}"
check 1 has "${log}" \
  "names an address not said: a bracket stands before an @ in its host: main is" \
  "a short form with a bracketed word before its @ is not said"
check 1 has "${log}" $'\n'"kestrel.invalid: a word of ssh's own" \
  "git having asked ssh for the host in the brackets"
check 1 lacks "${log}" "osprey.invalid" "and no line names the host after the @"
check 1 lacks "${log}" "[kestrel.invalid]@" "nor holds what stood before it as it was handed"
orders
GIT_SSH="${work}/far/ssh" WRITERS_GATE_FROM="ssh://[kestrel.invalid]@osprey.invalid/main" \
  ran "${work}/origin" "${plain}" "${tip}"
check 1 has "${log}" \
  "names an address not said: a bracket stands before an @ in its host: main is" \
  "nor is an ssh address whose host opens with one"
check 1 has "${log}" $'\n'"kestrel.invalid: a word of ssh's own" \
  "git having asked the bracketed host there too"
check 1 lacks "${log}" "osprey.invalid" "and the host after its @ is in no line either"
check 1 lacks "${log}" "[kestrel.invalid]@" "nor what stood before it as it was handed"
orders
GIT_SSH="${work}/far/ssh" WRITERS_GATE_FROM="who@[kestrel.invalid]:main" \
  ran "${work}/origin" "${plain}" "${tip}"
check 1 has "${log}" "WRITERS_GATE_FROM names [kestrel.invalid]:main: main is fetched from there" \
  "a short form whose brackets follow its @ is said from its host"
check 1 has "${log}" $'\n'"kestrel.invalid: a word of ssh's own" \
  "and what ssh says of it is kept, without who it was asked for"
orders
GIT_SSH="${work}/far/ssh" WRITERS_GATE_FROM="ssh://who@[kestrel.invalid]/main" \
  ran "${work}/origin" "${plain}" "${tip}"
check 1 has "${log}" "WRITERS_GATE_FROM names ssh://[kestrel.invalid]/main: main is fetched from there" \
  "as is an ssh address whose brackets follow its @"
# Git looks for the first @ with a bracket after it over the whole
# address, its path too, and asks the host in those brackets, so an
# address with one past its host's end is not said in either form,
# and what stood before that @ is left out of ssh's words.
orders
GIT_SSH="${work}/far/ssh" \
  WRITERS_GATE_FROM="ssh://who@osprey.invalid/a=k@[kestrel.invalid]/main" \
  ran "${work}/origin" "${plain}" "${tip}"
check 1 has "${log}" \
  "names an address not said: an @ stands before a bracket past its host's end: main is" \
  "an ssh address with an @ and a bracket in its path is not said"
check 1 has "${log}" $'\n'"kestrel.invalid: a word of ssh's own" \
  "git having asked ssh for the host in those brackets"
check 1 lacks "${log}" "osprey.invalid" "and no line names the host before the path"
check 1 lacks "${log}" "a=k" "nor holds what stood before that @"
orders
GIT_SSH="${work}/far/ssh" \
  WRITERS_GATE_FROM="who@osprey.invalid:a=k@[kestrel.invalid]:main" \
  ran "${work}/origin" "${plain}" "${tip}"
check 1 has "${log}" \
  "names an address not said: an @ stands before a bracket past its host's end: main is" \
  "nor is a short form with an @ and a bracket past its first colon"
check 1 has "${log}" $'\n'"kestrel.invalid: a word of ssh's own" \
  "git having asked the bracketed host there too"
check 1 lacks "${log}" "osprey.invalid" "and the host before the colon is in no line"
check 1 lacks "${log}" "a=k" "nor what stood between the colon and that @"
# A bracket that closes past the first colon holds the host git
# asks to its close, a port in it or an address of numbers: the
# short form is read to that close, so one with an @ after it is
# not said, and one that ends there is said from its host. Whoever
# stands before a bracketed host is left out of ssh's words.
orders
GIT_SSH="${work}/far/ssh" \
  WRITERS_GATE_FROM="a=k@[kestrel.invalid:22]@osprey.invalid:main" \
  ran "${work}/origin" "${plain}" "${tip}"
check 1 has "${log}" \
  "names an address not said: a bracket stands before an @ in its host: main is" \
  "a short form whose brackets hold a colon and stand before an @ is not said"
check 1 has "${log}" $'\n'"kestrel.invalid: a word of ssh's own" \
  "git having asked ssh for the host in the brackets, at the port there"
check 1 lacks "${log}" "osprey.invalid" "and no line names the host after the @"
check 1 lacks "${log}" "a=k" "nor holds what stood before the brackets"
orders
GIT_SSH="${work}/far/ssh" \
  WRITERS_GATE_FROM="ssh://someone:a=k@[kestrel.invalid]@osprey.invalid/main" \
  ran "${work}/origin" "${plain}" "${tip}"
check 1 has "${log}" $'\n'"kestrel.invalid: a word of ssh's own" \
  "what ssh says of a bracketed host is kept, without who stood before the brackets"
check 1 lacks "${log}" "a=k" "so no part of a key before them is in the log"
# Only who stands before an @ with a bracket after it is left out
# so: a bracket after plain letters takes no letter out of ssh's
# words, and a key with a bracket in it before such an @ goes whole.
orders
GIT_SSH="${work}/far/ssh" WRITERS_GATE_FROM="ssh://o[1]@osprey.invalid/main" \
  ran "${work}/origin" "${plain}" "${tip}"
check 1 has "${log}" \
  "names an address not said: a bracket stands before an @ in its host: main is" \
  "an ssh address with a bracket after plain letters before its @ is not said"
check 1 has "${log}" $'\n'"osprey.invalid: a word of ssh's own" \
  "and ssh's words keep every letter that stood before that bracket"
orders
GIT_SSH="${work}/far/ssh" WRITERS_GATE_FROM="o[1]@osprey.invalid:main" \
  ran "${work}/origin" "${plain}" "${tip}"
check 1 has "${log}" $'\n'"osprey.invalid: a word of ssh's own" \
  "as do ssh's words of a short form with one"
orders
GIT_SSH="${work}/far/ssh" \
  WRITERS_GATE_FROM="ssh://a=k[x@[kestrel.invalid]@osprey.invalid/main" \
  ran "${work}/origin" "${plain}" "${tip}"
check 1 has "${log}" $'\n'"kestrel.invalid: a word of ssh's own" \
  "a key with a bracket in it before a bracketed host is left out whole"
check 1 lacks "${log}" "[x@" "so no tail of it is in the log"
orders
GIT_SSH="${work}/far/ssh" WRITERS_GATE_FROM="who@[2001:db8::1]:main" \
  ran "${work}/origin" "${plain}" "${tip}"
check 1 has "${log}" "WRITERS_GATE_FROM names [2001:db8::1]:main: main is fetched from there" \
  "a short form whose brackets hold colons and follow its @ is said from its host"
check 1 has "${log}" $'\n'"2001:db8::1: a word of ssh's own" \
  "and what ssh says of it is kept, without who it was asked for"
# A bracket that opens an ssh address's host and closes past its
# first slash holds the host git asks, slash and all: not said.
orders
GIT_SSH="${work}/far/ssh" \
  WRITERS_GATE_FROM="ssh://[kestrel.invalid/x]@osprey.invalid/main" \
  ran "${work}/origin" "${plain}" "${tip}"
check 1 has "${log}" \
  "names an address not said: a bracket is open at its host's end: main is" \
  "an ssh address whose bracket closes past its first slash is not said"
check 1 lacks "${log}" "osprey.invalid" "and no line names the host after its @"
# Git reads the percent signs of an ssh address's path as well
# before it looks for that @ and bracket, so one with a percent
# sign past its host's end is not said either.
orders
GIT_SSH="${work}/far/ssh" \
  WRITERS_GATE_FROM="ssh://osprey.invalid/x%40%5Bkestrel.invalid%5D/main" \
  ran "${work}/origin" "${plain}" "${tip}"
check 1 has "${log}" \
  "names an address not said: a percent sign stands past its host's end: main is" \
  "an ssh address with a percent sign in its path is not said"
check 1 has "${log}" "x@kestrel.invalid: a word of ssh's own" \
  "git having asked ssh for the host those signs wrote"
# Git reads a slash that a percent sign wrote before the @ as the
# host's end: it asks the host before that slash and hands on the
# rest as a path, the @ in it, so what stood between the slash and
# the @ is left out of git's word of that path.
orders
GIT_SSH="${work}/far/ssh" WRITERS_GATE_FROM="ssh://some%2Fone@host.invalid/main" \
  ran "${work}/origin" "${plain}" "${tip}"
check 1 has "${log}" \
  "names an address not said: a percent sign stands before its host's end: main is" \
  "an ssh address whose key holds a slash a percent sign wrote is not said"
check 1 has "${log}" $'\n'"some: a word of ssh's own" \
  "git having asked ssh for the host before that slash"
check 1 lacks "${log}" "one@host.invalid" \
  "and git's word of the path holds nothing of what stood before the @"
# Nobody stands before an @ that opens an address, so nothing is
# left out for it, and an @ in what git says of the fetch stands.
orders
GIT_SSH="${work}/far/ssh" WRITERS_GATE_FROM="@host.invalid:main" \
  ran "${work}/origin" "${plain}" "${tip}"
check 1 has "${log}" "WRITERS_GATE_FROM names host.invalid:main: main is fetched from there" \
  "an address with nobody before its @ is said from its host"
check 1 has "${log}" "who@far.invalid: an @ of ssh's own" \
  "and an @ in what git says of that fetch stands as said"
orders
GIT_SSH="${work}/far/ssh" WRITERS_GATE_FROM="someone:@host.invalid:main" \
  ran "${work}/origin" "${plain}" "${tip}"
check 1 has "${log}" "WRITERS_GATE_FROM names an address not said: an @ stands past its host's end: main is" \
  "a short form with a colon and then an @ is not said"
check 1 has "${log}" "who@far.invalid: an @ of ssh's own" \
  "and an @ in what git says of it stands, nothing having stood between the colon and the @"
# Nor is an @ alone left out where a key ends in a slash that a
# percent sign wrote: git hands on the @ as the path's first letter.
orders
GIT_SSH="${work}/far/ssh" WRITERS_GATE_FROM="ssh://some%2F@host.invalid/main" \
  ran "${work}/origin" "${plain}" "${tip}"
check 1 has "${log}" $'\n'"some: a word of ssh's own" \
  "an ssh address whose key ends in a slash so written asks the host before it"
check 1 has "${log}" "who@far.invalid: an @ of ssh's own" \
  "and an @ in what git says of that fetch stands, no key's tail being the @ alone"
# Nor where a key is a percent sign's writing of no letter at all,
# which read as git reads the others leaves the @ alone.
orders
GIT_SSH="${work}/far/ssh" WRITERS_GATE_FROM="ssh://%00@host.invalid/main" \
  ran "${work}/origin" "${plain}" "${tip}"
check 1 has "${log}" "who@far.invalid: an @ of ssh's own" \
  "an @ in what git says stands where a key read by its percent signs is the @ alone"
check 1 lacks "${log}" "%00" "and the key is left out as it was handed"
# Ssh's short form is handed on as it stands, a percent sign in it
# no letter written otherwise: what stood between its colon and its
# @ is left out of git's words whole, not from a slash so written.
orders
GIT_SSH="${work}/far/ssh" WRITERS_GATE_FROM="someone:a%2Fkey@host.invalid:main" \
  ran "${work}/origin" "${plain}" "${tip}"
check 1 has "${log}" "WRITERS_GATE_FROM names an address not said: an @ stands past its host's end: main is" \
  "a short form with a colon before its @ and a percent sign between is not said"
check 1 lacks "${log}" "a%2F" "and git's word of its path holds no part of what stood before the @"
# What git says is sieved as bytes: a word with a byte that is no
# letter in the shell's tongue loses what stands before its host all
# the same, and the key handed with it. The run is in a tongue of
# many-byte letters where this shell has one, which it is asked
# itself, no other program being sure to be here; where it has
# none the case holds either way.
letters=C
for one in C.UTF-8 C.utf8 en_US.UTF-8 en_US.utf8; do
  if LC_ALL=${one} "${BASH}" -c "one=\$(printf '\\303\\251'); [[ \${#one} -eq 1 ]]" \
    2> /dev/null; then
    letters=${one}
    break
  fi
done
orders
LC_ALL=${letters} GIT_SSH="${work}/far/ssh" WRITERS_GATE_FROM="ssh://a=k@ey@host.invalid/main" \
  ran "${work}/origin" "${plain}" "${tip}"
check 1 has "${log}" $'\n'"ssh://far.invalid/ is told too" \
  "a word of a fetch that holds a byte of no letter is sieved all the same"
check 1 lacks "${log}" "a=k" "and the key handed with it is cut from those words too"
# A folder is no host: a colon past a slash opens no short form, so
# a folder's path that holds an @ and then a colon is said whole.
orders
WRITERS_GATE_FROM="${work}/who@far:off/nowhere" ran "${work}/origin" "${plain}" "${tip}"
check 1 has "${log}" "WRITERS_GATE_FROM names ${work}/who@far:off/nowhere: main is fetched from there" \
  "a folder whose path holds an @ and a colon is said whole"
check 1 has "${log}" "main can't be fetched from ${work}/who@far:off/nowhere, so nothing" \
  "in each line that says it"
check 1 has "${log}" "'${work}/who@far:off/nowhere' does not appear to be a git repository" \
  "git's own word of it among them"
# The line said where a tip can't be had names where it was asked
# for as every other line does: main is fetched here, by that ssh,
# from an address that holds a key, and the tip is in no repository.
orders
GIT_SSH="${work}/far/ssh" WRITERS_GATE_FROM="ssh://someone:a-key@host.invalid${work}/origin" \
  ran "${work}/origin" "${plain}" "0123456789abcdef0123456789abcdef01234567"
check 1 has "${log}" "can't be had from ssh://host.invalid${work}/origin, so nothing is run at it" \
  "a tip that can't be had from an address handed with a key is said without the key"
check 1 has "${log}" $'\n'"host.invalid: a word of ssh's own" \
  "and what ssh says of the run's fetches is kept as well"
check 1 lacks "${log}" "a-key" "and the key is in no line of the log"
check 1 lacks "${log}" "main can't be fetched" "with main fetched from there"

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
# The log says how old the head was as the run began, from its last
# commit's own date, and again as one figure beside the run's
# seconds: how long a head waits for its gate is counted nowhere
# else. The date is this shell's own reading of the second the
# commit was given, not git's, and the figure is held between this
# clock's reading before the run and after it.
orders
ahead_of=$(date +%s)
ran "${work}/origin" "${aged}"
behind=$(date +%s)
check 0 has "${log}" "the head's last commit is dated ${aged_said}, " \
  "the log says when the head's last commit was made"
waited=none
age_line=$'\n'"head-age=([0-9]+)"$'\n'
[[ ! ${log} =~ ${age_line} ]] || waited=${BASH_REMATCH[1]}
if [[ ${waited} == none ]] || ((waited < ahead_of - hour_ago || waited > behind - hour_ago)); then
  echo "FAIL the log says the head's age as the run began, by the clock around it: ${waited}" >&2
  failed=1
fi
check 0 has "${log}" ", ${waited} seconds before this run began" "the same figure in words"
# A head dated after the run began is said as that, and no figure
# is given beside the run's seconds for a count to take as an age.
orders
ran "${work}/origin" "${ahead}"
check 0 has "${log}" " seconds after this run began: its date or this machine's clock is wrong" \
  "a head dated after the run began is said as dated wrongly"
check 0 lacks "${log}" "head-age=" "and is given no age beside the run's seconds"
# A head another commit stands in for in the checkout is read as it
# is: git's replacing is set aside with the names it reads a
# repository by, so the gate judges the head asked of and none laid
# over it.
git -C "${work}/run" replace "${aged}" "${main}"
orders
attempt "${aged}"
check 0 has "${log}" "the head's last commit is dated ${aged_said}, " \
  "a head replaced in the checkout is read as it is, by its own date"
git -C "${work}/run" replace -d "${aged}" > /dev/null
# A git that doesn't list the names it reads a repository by leaves
# the gate none to set aside: it ends before it reads a thing.
real_git=$(command -v git)
printf '#!%s\n' "${BASH}" > "${work}/bin/git"
cat >> "${work}/bin/git" << GIT
[[ "\$*" != "rev-parse --local-env-vars" ]] || exit 1
exec "${real_git}" "\$@"
GIT
chmod +x "${work}/bin/git"
orders
rm -f "${work}/out/gate-${aged:0:8}.log"
attempt "${aged}"
rm -f "${work}/bin/git"
check 2 has "${log}" "git doesn't list the names it reads a repository by, so none" \
  "a git that lists no names of its own ends the gate, saying so"
check 2 lacks "${cargos}" "fmt" "with no lint run"
if [[ -e ${work}/out/gate-${aged:0:8}.log ]]; then
  echo "FAIL a git that lists no names of its own ends the gate before its log is begun" >&2
  failed=1
fi
# A fetch made while the checkout is held is handed the file it is
# held by closed, as each step's program is: git may leave a fetch's
# tidying running past the run, and one that had the file open would
# keep the next run there out until it ended. The tip here is one
# only the repository main is fetched from holds, so it is fetched
# once the checkout is held.
into "${work}/later-origin"
git checkout -q -b far-tip "${more_tip}"
far_tip=$(commit "a tip only where main is fetched from")
git checkout -q main
cd "${work}"
printf '#!%s\n' "${BASH}" > "${work}/bin/git"
cat >> "${work}/bin/git" << GIT
case " \$* " in
  *" fetch "*)
    if { true >&9; } 2> /dev/null; then echo "open \$*"; else echo "closed \$*"; fi >> "${work}/git-fd"
    ;;
  *) ;;
esac
exec "${real_git}" "\$@"
GIT
chmod +x "${work}/bin/git"
orders
mac_fetched
shell_says
rm -f "${work}/git-fd"
WRITERS_GATE_FROM="${work}/later-origin" ran "${work}/origin" "${plain}" "${far_tip}"
rm -f "${work}/bin/git"
tests_at "${far_tip}" "a tip fetched from where main is has its tests run"
fetches=$(grep -c . "${work}/git-fd") || fetches=0
handed=$(grep -c '^open ' "${work}/git-fd") || handed=0
if [[ ${fetches} -lt 2 || ${handed} != 0 ]]; then
  echo "FAIL a fetch made under the hold is handed its file closed: ${handed} of ${fetches} had it" >&2
  cut -c1-120 "${work}/git-fd" >&2
  failed=1
fi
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
# A src file that holds its own tests is read for such a line as a
# file of tests is, and whatever way of reading a pattern the
# checkout's settings name for git's grep: the mark is looked for
# letter for letter.
orders
ran "${work}/origin" "${within}"
check 0 has "${log}" "src/lib.rs: +mod tests { #[test] fn reads()" \
  "a src file's own test naming a file outside the sandbox is said"
check 0 has "${asked}" "checks.x86_64-linux.mycelium-tests-pass-in-dev" "and owes the tests in nix"
orders
rm -rf "${work}/run" "${work}/out"
git clone -q "${work}/origin" "${work}/run" 2> /dev/null
git -C "${work}/run" checkout -q --detach
git -C "${work}/run" config grep.patternType fixed
attempt "${within}"
check 0 has "${log}" "src/lib.rs: +mod tests { #[test] fn reads()" \
  "and is said where the checkout's settings read a pattern letter for letter"
check 0 has "${asked}" "checks.x86_64-linux.mycelium-tests-pass-in-dev" "and owes the tests in nix there"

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

# A case red-first says only changed file is looked for where the
# tests ran: a test of its name that passed, or one that should
# panic and did. Red-first asks it of no run, and what stands over
# it where it arrives is read by nothing else. A head with none
# says nothing of them.
orders
ran "${work}/origin" "${plain}"
check 0 lacks "${log}" "only changed file" "a head that moves no case says nothing of one"
orders
was="moved, the same words in another file:"
printf '%s\n' "${was} kept_whole" "${was} trips" "${was} twice" \
  "a hook says: ${was} said_by_a_hook" > "${STUB}/moved"
printf '%s\n' "test share::tests::kept_whole ... ok" \
  "test share::trips - should panic ... ok" "test link::twice ... ignored" \
  "test share::twice ... ok" \
  "test result: ok. 4 passed; 0 failed; 1 ignored" > "${STUB}/lib"
ran "${work}/origin" "${plain}"
check 0 has "${log}" "moved: 3 cases only changed file, by red-first's word, and a test of each name passed where the tests ran" \
  "cases that only changed file and ran where the tests ran are said and counted"
check 0 lacks "${log}" "MOVED IS RED" "and nothing is red"
# One that cargo ignored where the tests ran, and that passed
# nowhere, is a red, named apart: both of red-first's readings can
# miss an `#[ignore]` laid over a case as it moves, and a case they
# read as moved that ran nowhere is one that stopped running. Until
# the change after the one of 11 December 2026 that said a case
# moved, a moved case cargo ignored was taken as one that ran.
orders
printf '%s\n' "${was} kept_whole" "${was} left_out" "${was} slow_one" > "${STUB}/moved"
printf '%s\n' "test share::tests::kept_whole ... ok" "test left_out ... ignored" \
  "test share::slow_one ... ignored, it is slow" \
  "test result: ok. 1 passed; 0 failed; 2 ignored" > "${STUB}/lib"
ran "${work}/origin" "${plain}"
check 1 has "${log}" "MOVED IS RED: 2 of the 3 cases that only changed file, by red-first's word, were ignored where the tests ran and passed nowhere: left_out slow_one" \
  "a case that only changed file and is ignored where the tests ran is a red, named"
check 1 lacks "${log}" "passed in no test program" "and it isn't said as one no program ran"
# One that no line of cargo's says passed is a red, named: a longer
# name that ends or begins as it does and a line a test wrote
# don't stand in for it, and a line of a shell's hook that holds
# red-first's words further along names no case.
orders
printf '%s\n' "${was} kept_whole" "${was} lost" "${was} never_built" \
  "a hook says: ${was} said_by_a_hook" > "${STUB}/moved"
printf '%s\n' "test share::tests::kept_whole ... ok" "test share::not_lost ... ok" \
  "test share::lost_too ... ok" "it says: test lost ... ok" \
  "test result: ok. 5 passed; 0 failed; 0 ignored" > "${STUB}/lib"
ran "${work}/origin" "${plain}"
check 1 has "${log}" "MOVED IS RED: 2 of the 3 cases that only changed file, by red-first's word, passed in no test program where the tests ran: lost never_built" \
  "a case that only changed file and no test program ran is a red, named"
check 1 lacks "${log}" "said_by_a_hook" "and a hook's line names none"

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

# With a tip the tests are the tip's: a program main gained since the
# head was cut is run and counted, in the tip's tree with nothing
# changed there, and the lints stay the head's. Until the change of
# 10 December 2026 that moved them the tests were the head's own,
# whatever tip was named.
orders
mac_fetched
shell_says
ran "${work}/later-origin" "${plain}" "${more_tip}"
check 0 has "${log}" "tests: programs 5 of 5 listed, passed 12, failed 0" \
  "a test program main gained since the head was cut is run at the tip and counted"
check 0 has "${log}" "the tests run at the tip ${more_tip}, the head as it lands on main" \
  "and the log says where the tests ran"
check 0 has "${log}" "the tip holds main as far as ${more:0:12}, 1 behind main as fetched" \
  "and how far the tip holds main, with what main as fetched gained since"
tests_at "${more_tip}" "with a tip every test and the count of programs run in the tip's tree"
# Cargo takes a build as fresh where no source file is newer than it,
# whichever tree it was built of: the tip's tests keep their builds
# in folders of the tip's checkout's own, where the head's tree and
# another checkout's tip build nothing.
first_kept=$(kept_for "${work}/run" "${work}/target")
built_under "${first_kept}.built" \
  "with a tip the tests are built in folders of the tip's checkout's own"
# The run holds its own checkout for as long as its tests run, and
# hands the file it holds it by to no program a step starts: one a
# test left running would keep every later run out.
handed=$(grep -c '^open ' "${STUB}/cargo-fd") || handed=0
if [[ ${handed} != 0 ]]; then
  echo "FAIL the file the checkout is held by is handed to no step's program: ${handed} had it" >&2
  grep '^open ' "${STUB}/cargo-fd" | cut -c1-120 >&2
  failed=1
fi
lints=$(grep -c "^${plain} left=[0-9]* \(fmt --check\|clippy \)" "${STUB}/cargo-at") || lints=0
if [[ ${lints} != 2 ]]; then
  echo "FAIL with a tip the format check and clippy still read the head: ${lints} of 2 did" >&2
  failed=1
fi
if ((real_flock)); then
  orders
  mac_fetched
  shell_says
  HELD_ASKED="${work}/run/.git/writers-gate.held" attempt "${plain}" "${more_tip}"
  found_held=$(grep -c '^held test ' "${STUB}/cargo-held") || found_held=0
  found_free=$(grep -c '^free ' "${STUB}/cargo-held") || found_free=0
  if [[ "${found_held} ${found_free}" != "5 0" ]]; then
    echo "FAIL the run holds its own checkout as each test is built and run:" \
      "${found_held} of 5 found it held, ${found_free} askings found it free" >&2
    failed=1
  fi
fi
stood=$(git -C "${work}/run" rev-parse HEAD)
if [[ ${stood} != "${plain}" ]]; then
  echo "FAIL the run's own checkout stays at the head where a tip is laid: ${stood}" >&2
  failed=1
fi
# A second run in that folder moves the kept checkout to its own tip:
# what the first left there, changed or untracked, is gone, and a file
# the two tips share keeps its date, so cargo builds only what differs.
kept_tip=$(kept_for "${work}/run" "${work}/target")
kept_crate=${kept_tip}${crate_under:+/${crate_under}}
mkdir -p "${kept_crate}/src" "${kept_crate}/tests"
echo 'pub fn stray() {}' >> "${kept_crate}/src/lib.rs"
echo '#[test] fn stray() {}' > "${kept_crate}/tests/stray.rs"
echo "what git is told to pass over" > "${kept_tip}/stray.kept"
git init -q "${kept_tip}/nested"
dated=$(stat -c %y "${kept_crate}/Cargo.toml" 2> /dev/null) || dated="no file"
orders
mac_fetched
shell_says
attempt "${plain}" "${tip}"
check 0 has "${log}" "tests: programs 4 of 4 listed, passed 10, failed 0" \
  "a second run's tests are its own tip's, with no program an earlier run left"
tests_at "${tip}" "a second run in the folder moves the kept checkout to its tip and clears it"
if [[ -e ${kept_tip}/stray.kept ]]; then
  echo "FAIL a file git passes over, left by an earlier run, is gone from the kept checkout" >&2
  failed=1
fi
if [[ -e ${kept_tip}/nested ]]; then
  echo "FAIL a repository of its own, left inside by an earlier run, is gone as well" >&2
  failed=1
fi
dated_now=$(stat -c %y "${kept_crate}/Cargo.toml" 2> /dev/null) || dated_now="none"
if [[ ${dated} != "${dated_now}" ]]; then
  echo "FAIL a file two tips share keeps its date from run to run: ${dated} then ${dated_now}" >&2
  failed=1
fi
# A test main gained that breaks on what the head changes is red at
# the tip, named in the log; with no tip the same head passes, its
# tests its own, and the log says what was not run.
orders
mac_fetched
shell_says
ran "${work}/later-origin" "${plain}" "${gained_tip}"
check 1 has "${log}" "test breaks_on_plain ... FAILED" \
  "a test main gained that the head breaks is red at the tip, by name"
check 1 has "${log}" "tests: programs 6 of 6 listed, passed 12, failed 1" "and counted as failed"
orders
ran "${work}/later-origin" "${plain}"
check 0 has "${log}" "no tip is named, so the tests run at the head ${plain:0:12}: what main gained since ${main:0:12} is not run against it, and a run with no tip lands nothing" \
  "with no tip the log says the tests are the head's and what that leaves unrun"
tests_at "${plain}" "with no tip every test and the count run at the head"
built_under "${work}/target/gate" "with no tip the tests are built where the head's always were"
# A tip that doesn't hold the head ends the run before a step, and so
# does one that can't be had: nothing is built or tested at either.
orders
ran "${work}/origin" "${shares}" "${tip}"
check 1 has "${log}" "TIP IS RED: the tip ${tip:0:12} doesn't hold the head ${shares:0:12}" \
  "a tip that doesn't hold the head is refused"
check 1 lacks "${asked}" "mycelium" "and nothing is built at it"
check 1 lacks "${cargos}" "test" "nor any test run"
check 1 lacks "${cargos}" "fmt" "nor a lint before it"
orders
gone=0123456789abcdef0123456789abcdef01234567
ran "${work}/origin" "${plain}" "${gone}"
check 1 has "${log}" "the tip ${gone} can't be had from origin, so nothing is run at it" \
  "a tip that can't be had ends the run"
check 1 lacks "${asked}" "mycelium" "with nothing built at it"
check 1 lacks "${cargos}" "fmt" "and no lint run before it ends"
check 1 lacks "${log}" "Not a valid object name" "and the log holds no word of git's own asking after it"
said_rc=$(< "${work}/out/rc")
if [[ ${said_rc} != rc=no-tip ]]; then
  echo "FAIL a run whose tip can't be had says rc=no-tip in its rc file: ${said_rc}" >&2
  failed=1
fi
# Target folders inside the run's own checkout, and where the tip's
# checkout is kept a folder that is none, though it holds the place
# its links to what git holds would be written: git asked in that
# folder answers for the run's checkout, and moving or clearing that
# would take the head from under the lints. The tip is laid in a
# checkout made there anew and the run's own stays at the head. The
# folder is named as the run's checkout sees it, `target`: the tests,
# which run in the tip's checkout, keep their builds beside that
# checkout all the same, not in a `target` inside it that the next
# run's clearing would remove. A name that begins at no root is read
# from the crate's folder of the checkout, where cargo's own lies.
orders
mac_fetched
shell_says
rm -rf "${work}/run" "${work}/out"
git clone -q "${work}/later-origin" "${work}/run" 2> /dev/null
git -C "${work}/run" checkout -q --detach
target=${work}/run/${crate_under:+${crate_under}/}target
target_in=${target}
inside=$(kept_for "${work}/run" "${target}")
mkdir -p "${inside}/.git/objects/info"
echo "an earlier run's" > "${inside}/left"
target=target
attempt "${plain}" "${more_tip}"
target=${work}/target
check 0 has "${log}" "tests: programs 5 of 5 listed, passed 12, failed 0" \
  "a plain folder inside the run's checkout is made the tip's checkout anew"
tests_at "${more_tip}" "and every test and the count run at the tip there"
built_under "${inside}.built" "and a target folder named from the checkout keeps them beside the tip's"
stood=$(git -C "${work}/run" rev-parse HEAD)
if [[ ${stood} != "${plain}" || ! -d ${target_in}/gate ]]; then
  echo "FAIL the run's own checkout stays at the head with its folders: ${stood}" >&2
  failed=1
fi
# A run that finds its checkout held by another run with a tip moves
# nothing and ends with no test run, wherever it keeps its targets:
# the hold is the checkout's, in its git folder, not the targets'.
# Once the other lets go, it runs.
orders
mac_fetched
shell_says
ran "${work}/later-origin" "${plain}" "${more_tip}"
run_top=$(git -C "${work}/run" rev-parse --show-toplevel)
holds "${work}/run/.git/writers-gate.held"
git -C "${work}/run" checkout -q --detach "${main}"
for kept_in in "${work}/target" "${work}/apart"; do
  orders
  mac_fetched
  shell_says
  target=${kept_in}
  attempt "${plain}" "${tip}"
  target=${work}/target
  check 1 has "${log}" "this checkout ${run_top} is held by another run with a tip" \
    "a run that finds its checkout held ends, saying so (targets in ${kept_in##*/})"
  check 1 lacks "${cargos}" "--no-run" "with no test built"
  check 1 lacks "${cargos}" "fmt" "and no lint run"
  stood=$(git -C "${work}/run" rev-parse HEAD)
  if [[ ${stood} != "${main}" ]]; then
    echo "FAIL a run that finds the hold taken lays no head in the checkout" \
      "(targets in ${kept_in##*/}): ${stood}" >&2
    failed=1
  fi
done
stands=$(git -C "${kept_tip}" rev-parse HEAD 2> /dev/null) || stands="no checkout"
if [[ ${stands} != "${more_tip}" ]]; then
  echo "FAIL a held checkout is left at the tip its holder laid: ${stands}" >&2
  failed=1
fi
# A run with no tip takes no hold: under a run with a tip it lays its
# head and runs, as it always did. The header says this is what is
# still not held, and it is held here so that a change to it is one
# somebody meant.
orders
mac_fetched
shell_says
attempt "${plain}"
check 0 lacks "${log}" "is held by another run with a tip" \
  "a run with no tip in a checkout a run with a tip holds is not turned away"
check 0 has "${cargos}" "fmt" "and its lints run"
check 0 has "${cargos}" "--no-run" "and its tests are built"
stood=$(git -C "${work}/run" rev-parse HEAD)
if [[ ${stood} != "${plain}" ]]; then
  echo "FAIL a run with no tip lays its head in a checkout a run with a tip holds: ${stood}" >&2
  failed=1
fi
lets_go
orders
mac_fetched
shell_says
attempt "${plain}" "${tip}"
tests_at "${tip}" "and once the holder lets go the run moves the checkout and tests there"
# A run in another checkout, told to keep its targets in the same
# folder, has a tip's checkout of its own and leaves the first run's
# where it stood, held or not.
((real_flock == 0)) || holds "${work}/run/.git/writers-gate.held"
git clone -q "${work}/later-origin" "${work}/run2" 2> /dev/null
git -C "${work}/run2" checkout -q --detach
orders
mac_fetched
shell_says
code=0
cd "${work}/run2"
WRITERS_GATE_OUT="${work}/out2" CARGO_TARGET_DIR="${target}" \
  bash "${gate}" "${plain}" "${more_tip}" > "${work}/said2" 2>&1 || code=$?
cd "${work}"
lets_go
tests_at "${more_tip}" "a run in another checkout on the same target folder tests at its own tip"
second_kept=$(kept_for "${work}/run2" "${work}/target")
built_under "${second_kept}.built" \
  "and builds its tests in folders of its own, not the first one's"
stands=$(git -C "${kept_tip}" rev-parse HEAD 2> /dev/null) || stands="no checkout"
other=$(kept_for "${work}/run2" "${work}/target")
if [[ "${code} ${stands}" != "0 ${tip}" || ${other} == "${kept_tip}" ]]; then
  echo "FAIL a run in another checkout leaves the first one's tip's checkout where it stood:" \
    "it ended ${code}, the first's stands at ${stands}, kept as ${other##*/} and ${kept_tip##*/}" >&2
  failed=1
fi
# Another repository, to see that no run moves it: where it stands,
# on which branch, and that nothing is written where git would read
# borrowed objects from.
git clone -q "${work}/later-origin" "${work}/theirs" 2> /dev/null
theirs_on=$(git -C "${work}/theirs" symbolic-ref -q HEAD) || theirs_on=detached
theirs_stood=$(git -C "${work}/theirs" rev-parse HEAD)
theirs_as_made() {
  local on at
  on=$(git -C "${work}/theirs" symbolic-ref -q HEAD) || on=detached
  at=$(git -C "${work}/theirs" rev-parse HEAD)
  if [[ "${on} ${at}" != "${theirs_on} ${theirs_stood}" ||
    -e ${work}/theirs/.git/objects/info/alternates ]]; then
    echo "FAIL $1: it stands ${on} at ${at}" >&2
    failed=1
  fi
}
# A folder kept where the tip's checkout goes, whose `.git` is a link
# to another repository's, is not moved: git asked there would move
# that repository. It is removed, the link alone with it, and the
# tip's checkout made anew.
orders
mac_fetched
shell_says
ran "${work}/later-origin" "${plain}" "${more_tip}"
rm -rf "${kept_tip}"
mkdir -p "${kept_tip}"
ln -s "${work}/theirs/.git" "${kept_tip}/.git"
orders
mac_fetched
shell_says
attempt "${plain}" "${more_tip}"
check 0 has "${log}" "tests: programs 5 of 5 listed, passed 12, failed 0" \
  "a kept folder whose .git is a link to another repository is made the tip's checkout anew"
tests_at "${more_tip}" "and every test and the count run at the tip there"
theirs_as_made "a repository a kept folder's .git linked to is left as it was"
# What git reads from the asking shell in place of the folder it is
# asked in is unset: a run asked with GIT_DIR naming another
# repository lays its head and its tip in its own all the same, and
# says which it found set.
orders
mac_fetched
shell_says
GIT_NO_REPLACE_OBJECTS=1 GIT_DIR="${work}/theirs/.git" attempt "${plain}" "${more_tip}"
check 0 has "${log}" "set where this was asked, and unset here: GIT_DIR: git answers" \
  "a run asked with GIT_DIR set says so and runs in its own checkout"
check 0 lacks "${log}" "GIT_NO_REPLACE_OBJECTS" \
  "and the one of git's names the run sets itself is not said as unset"
tests_at "${more_tip}" "and its tests run at the tip in its own tip's checkout"
theirs_as_made "a repository GIT_DIR named where the run was asked is left as it was"
# So is a setting the shell hands git: with a folder of hooks handed
# by GIT_CONFIG_COUNT, a program of the shell's choosing would run at
# each laying of a checkout. Git reads no work tree from a handed
# setting, so none is handed here. The hook is run once by hand first,
# so the case can't pass by a hook that never runs.
orders
mac_fetched
shell_says
mkdir -p "${work}/hooks"
printf '#!/bin/sh\necho ran >> "%s/hooked"\n' "${work}" > "${work}/hooks/post-checkout"
chmod +x "${work}/hooks/post-checkout"
GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=core.hooksPath GIT_CONFIG_VALUE_0="${work}/hooks" \
  git clone -q "${work}/theirs" "${work}/shown" 2> /dev/null
rm -rf "${work}/shown"
if [[ ! -e ${work}/hooked ]]; then
  echo "FAIL a folder of hooks handed as a setting runs its hook where git is asked plainly" >&2
  failed=1
fi
rm -f "${work}/hooked"
GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=core.hooksPath GIT_CONFIG_VALUE_0="${work}/hooks" \
  attempt "${plain}" "${more_tip}"
check 0 has "${log}" "and unset here: GIT_CONFIG_COUNT: git answers" \
  "a run asked with a setting handed git says so and runs in its own checkout"
tests_at "${more_tip}" "and its tests run at the tip in its own tip's checkout"
if [[ -e ${work}/hooked ]]; then
  echo "FAIL a folder of hooks a handed setting named runs no hook as the run lays a checkout" >&2
  failed=1
fi
# And a namespace the shell names, by itself: with one named, main as
# fetched from a folder would not be found. The names are git's own
# list, not one kept here by hand.
orders
mac_fetched
shell_says
GIT_NAMESPACE=elsewhere attempt "${plain}" "${more_tip}"
check 0 has "${log}" "and unset here: GIT_NAMESPACE: git answers for the checkout this is run in" \
  "a run asked with a namespace named says so and runs in its own checkout"
tests_at "${more_tip}" "and its tests run at the tip in its own tip's checkout"
# The six names the gate set aside by hand before it asked git for
# its list are set aside still, whatever git lists: one that listed
# fewer would hand GIT_DIR through. The git here lists what
# `git-lists` holds.
printf '#!%s\n' "${BASH}" > "${work}/bin/git"
cat >> "${work}/bin/git" << GIT
if [[ "\$*" == "rev-parse --local-env-vars" ]]; then
  cat "${work}/git-lists"
  exit 0
fi
exec "${real_git}" "\$@"
GIT
chmod +x "${work}/bin/git"
echo GIT_CONFIG_COUNT > "${work}/git-lists"
orders
mac_fetched
shell_says
GIT_DIR="${work}/theirs/.git" attempt "${plain}" "${more_tip}"
check 0 has "${log}" "set where this was asked, and unset here: GIT_DIR: git answers" \
  "a run asked with GIT_DIR set, of a git that doesn't list it, says so and runs in its own checkout"
tests_at "${more_tip}" "and its tests run at the tip in its own tip's checkout"
theirs_as_made "and the repository GIT_DIR named is left as it was"
# A line of git's list that is no name of git's is unset on nobody's
# word: the run ends before it reads a thing, saying which.
printf '%s\n' GIT_DIR PATH > "${work}/git-lists"
orders
attempt "${plain}" "${more_tip}"
rm -f "${work}/bin/git" "${work}/git-lists"
check 2 has "${log}" "git lists PATH among the names it reads a repository by, which is no name" \
  "a git that lists a name that is none of git's ends the gate, saying so"
check 2 lacks "${cargos}" "fmt" "with no lint run"
# Where main is fetched from is said as git reads it: the address
# is the checkout's and the account's settings' to say, one that
# rewrites another among them, and a name or a key that stands
# before the host in it is left out of the log.
orders
mac_fetched
shell_says
rm -rf "${work}/run" "${work}/out"
git clone -q "${work}/origin" "${work}/run" 2> /dev/null
git -C "${work}/run" checkout -q --detach
git -C "${work}/run" config "url.${work}/later-origin.insteadOf" "${work}/origin"
attempt "${plain}" "${more_tip}"
check 0 has "${log}" "main is fetched from ${work}/later-origin, as git reads origin by" \
  "an address the checkout's settings rewrite is said as git reads it"
git -C "${work}/run" config --unset "url.${work}/later-origin.insteadOf"
git -C "${work}/run" config remote.origin.url "https://someone:a-key@127.0.0.1:1/main"
orders
attempt "${plain}" "${more_tip}"
check 1 has "${log}" "main is fetched from https://127.0.0.1:1/main, as git reads origin by" \
  "an address that names someone before its host is said without them"
check 1 lacks "${log}" "a-key" "and the key that stood there is in no line of the log"
git -C "${work}/run" config remote.origin.url "a-key@host.invalid:main"
orders
GIT_SSH="${work}/far/ssh" attempt "${plain}" "${more_tip}"
check 1 has "${log}" "main is fetched from host.invalid:main, as git reads origin by" \
  "an address in ssh's short form that the checkout names is said from its host"
check 1 has "${log}" $'\n'"host.invalid: a word of ssh's own" \
  "and what ssh says of its fetch is kept, without who the checkout's address names"
check 1 lacks "${log}" "a-key" "so the key the checkout's address holds is in no line of the log"
# Where git can't say the address, the line says so and names
# nothing. The git here can't say the address.
orders
mac_fetched
shell_says
rm -rf "${work}/run" "${work}/out"
git clone -q "${work}/origin" "${work}/run" 2> /dev/null
git -C "${work}/run" checkout -q --detach
printf '#!%s\n' "${BASH}" > "${work}/bin/git"
cat >> "${work}/bin/git" << GIT
if [[ "\$1 \$2" == "ls-remote --get-url" ]]; then
  exit 1
fi
exec "${real_git}" "\$@"
GIT
chmod +x "${work}/bin/git"
attempt "${plain}" "${more_tip}"
check 0 has "${log}" "main is fetched from an address git couldn't say, as git reads origin by" \
  "an address git can't say is said to be one, and the run goes on"
# And the key of an address handed is left out of git's own words
# where git can't say the address back: the trace is of the fetch.
orders
GIT_TRACE=1 WRITERS_GATE_FROM="a=k@ey@host.invalid:main" GIT_SSH="${work}/far/ssh" \
  attempt "${plain}" "${more_tip}"
rm -f "${work}/bin/git"
check 1 has "${log}" "fetch -q --no-tags host.invalid:main" \
  "git's trace of a fetch from an address it couldn't say back is kept, without the key handed"
check 1 lacks "${log}" "a=k" "and no part of that key is in any line of the log"
# The file a checkout is held by is never a link: one laid under that
# name is not opened, so what it names is neither emptied nor held,
# and the run ends before it lays anything.
orders
mac_fetched
shell_says
rm -rf "${work}/run" "${work}/out"
git clone -q "${work}/later-origin" "${work}/run" 2> /dev/null
git -C "${work}/run" checkout -q --detach "${main}"
echo "another's" > "${work}/named"
ln -s "${work}/named" "${work}/run/.git/writers-gate.held"
attempt "${plain}" "${more_tip}"
check 1 has "${log}" \
  "/run/.git/writers-gate.held, which a run with a tip holds this checkout by, is a link:" \
  "a run whose hold's file is a link ends, saying so"
check 1 has "${log}" "is a link: nothing is laid and no step run" "and that nothing is laid"
check 1 lacks "${cargos}" "fmt" "with no lint run"
stood=$(git -C "${work}/run" rev-parse HEAD)
named=$(< "${work}/named")
said_rc=$(< "${work}/out/rc")
if [[ "${stood} ${named} ${said_rc}" != "${main} another's rc=no-tip" ]]; then
  echo "FAIL a hold's file that is a link leaves the checkout and what it names as they were:" \
    "the checkout at ${stood}, the file reads «${named}», ${said_rc}" >&2
  failed=1
fi
rm -f "${work}/run/.git/writers-gate.held"
# Nor is one that can't be opened held by guess: with a folder under
# that name the open itself fails, and the run ends the same way,
# saying that. Until the change after 10 December 2026's fifth the
# open that fails was run by no case, the link's alone.
orders
mac_fetched
shell_says
mkdir "${work}/run/.git/writers-gate.held"
LC_ALL=C attempt "${plain}" "${more_tip}"
check 1 has "${log}" \
  "/run/.git/writers-gate.held, which a run with a tip holds this checkout by, can't be opened:" \
  "a run whose hold's file can't be opened ends, saying so"
check 1 has "${log}" "can't be opened: nothing is laid and no step run" "and that nothing is laid"
filed=
[[ ! -f ${work}/out/gate-${plain:0:8}.log ]] || filed=$(< "${work}/out/gate-${plain:0:8}.log")
check 1 has "${filed}" "writers-gate.held: Is a directory" \
  "with the shell's own word of the open, in the log's own file"
check 1 lacks "${cargos}" "fmt" "with no lint run"
stood=$(git -C "${work}/run" rev-parse HEAD)
said_rc=$(< "${work}/out/rc")
if [[ "${stood} ${said_rc}" != "${main} rc=no-tip" ]]; then
  echo "FAIL a hold's file that can't be opened leaves the checkout where it stood:" \
    "the checkout at ${stood}, ${said_rc}" >&2
  failed=1
fi
rmdir "${work}/run/.git/writers-gate.held"
# Nor is a pipe under that name opened: its open would wait for a
# reader that never comes, and the run with it, as it did until the
# change after 10 December 2026's fifth. Twenty seconds' bound here
# turns such a wait into a failure.
orders
mac_fetched
shell_says
mkfifo "${work}/run/.git/writers-gate.held"
code=0
cd "${work}/run"
WRITERS_GATE_OUT="${work}/out" CARGO_TARGET_DIR="${target}" \
  timeout 20 bash "${gate}" "${plain}" "${more_tip}" > "${work}/said" 2>&1 || code=$?
cd "${work}"
log=$(< "${work}/said")
[[ ! -f ${work}/out/gate-${plain:0:8}.log ]] || log+=$(< "${work}/out/gate-${plain:0:8}.log")
check 1 has "${log}" \
  "/run/.git/writers-gate.held, which a run with a tip holds this checkout by, is a pipe:" \
  "a run whose hold's file is a pipe ends, saying so, and waits for no reader of it"
cargos=
[[ ! -f ${STUB}/cargo ]] || cargos=$(< "${STUB}/cargo")
check 1 lacks "${cargos}" "fmt" "with no lint run"
stood=$(git -C "${work}/run" rev-parse HEAD)
said_rc=$(< "${work}/out/rc")
if [[ "${stood} ${said_rc}" != "${main} rc=no-tip" || ! -p ${work}/run/.git/writers-gate.held ]]; then
  echo "FAIL a hold's file that is a pipe leaves the checkout and the pipe as they were:" \
    "the checkout at ${stood}, ${said_rc}" >&2
  failed=1
fi
rm -f "${work}/run/.git/writers-gate.held"
# The file is opened without emptying it: what one left there before
# a run reads the same after it.
orders
mac_fetched
shell_says
echo "left here" > "${work}/run/.git/writers-gate.held"
attempt "${plain}" "${more_tip}"
kept_words=$(< "${work}/run/.git/writers-gate.held")
if [[ "${code} ${kept_words}" != "0 left here" ]]; then
  echo "FAIL a run opens the file it holds its checkout by without emptying it:" \
    "it ended ${code} and the file reads «${kept_words}»" >&2
  failed=1
fi
rm -f "${work}/run/.git/writers-gate.held"
# A tip that can't be laid ends the run with no test run, said so: the
# folder its checkout is kept under can't be written. The run holds
# its checkout, the quick lints run, and it ends as the tip's
# checkout can't be made. Root writes where it likes, so the case is
# another user's alone.
if ((EUID != 0)); then
  orders
  mac_fetched
  shell_says
  target=${work}/sealed
  mkdir -p "${target}/gate"
  chmod 555 "${target}/gate"
  ran "${work}/later-origin" "${plain}" "${more_tip}"
  chmod 755 "${target}/gate"
  target=${work}/target
  check 1 has "${log}" \
    "TIP NOT LAID: the tip ${more_tip:0:12} could not be laid in a checkout of its own" \
    "a tip that can't be laid ends the run"
  check 1 has "${log}" "so no test was run at what lands: the quick lints ran, nothing after" \
    "after the quick lints, said so"
  check 1 has "${cargos}" "fmt" "with the quick lints run"
  check 1 lacks "${cargos}" "clippy" "and nothing after them"
  check 1 lacks "${cargos}" "--no-run" "with no test built"
  check 1 lacks "${asked}" "mycelium" "and nothing built at the tip"
  said_rc=$(< "${work}/out/rc")
  if [[ ${said_rc} != rc=no-tip ]]; then
    echo "FAIL a run whose tip can't be laid says rc=no-tip in its rc file: ${said_rc}" >&2
    failed=1
  fi
fi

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

# Each step of cargo's and each lint is run in the dev shell of the
# flake the checkout stands in, named by no word where the flake has
# the one; a gate whose word names one of several asks for that one,
# at every step and of the tree a Mac's check is laid in, on a main
# whose gate leaves that check to the writer.
orders
mac_fetched
shell_says
ran "${work}/older-origin" "${older}" "${old_tip}"
shells=$(sort -u "${STUB}/shells" | tr '\n' ';')
if [[ ${shells} != "shell;shell path:${work}/"*"/mac-src;" ]]; then
  echo "FAIL a gate with no word for its dev shell asks for the flake's own at each step, and" \
    "for the laid tree's where a Mac's check is run: ${shells}" >&2
  failed=1
fi
unnamed=${gate}
gate=${work}/gate-shell-named
sed "s|^shell=\$|shell='named'|" "${unnamed}" > "${gate}"
changed=$(diff "${unnamed}" "${gate}" | grep -c '^>' || true)
if ((changed != 1)); then
  echo "FAIL the gate has ${changed} lines saying the word of its dev shell, where one is" \
    "looked for, so the case below judges nothing" >&2
  exit 1
fi
orders
mac_fetched
shell_says
ran "${work}/older-origin" "${older}" "${old_tip}"
gate=${unnamed}
check 0 has "${log}" "head ${older} base" "a gate that names its dev shell by a word runs as one that names none"
shells=$(sort -u "${STUB}/shells" | tr '\n' ';')
if [[ ${shells} != "shell .#named;shell path:${work}/"*"/mac-src#named;" ]]; then
  echo "FAIL a gate that names its dev shell by a word asks for that shell at each step, and" \
    "of the laid tree where a Mac's check is run: ${shells}" >&2
  failed=1
fi

# Where main's gate names checks of a larger repository's own that
# read the crate's folder, the tip is asked for each with the
# crate's own, and the log counts the two kinds apart.
around_said="5 are the crate's own and 2 the repository's around it that read the crate's folder:"
around_said+=" checks.x86_64-linux.reads-the-crate checks.x86_64-linux.reads-it-too"
orders
mac_fetched
shell_says
ran "${work}/roomy-origin" "${roomed}" "${roomed_tip}"
check 0 has "${asked}" \
  "mycelium/${roomed_tip} ${twelve} checks.x86_64-linux.reads-the-crate checks.x86_64-linux.reads-it-too" \
  "a tip is asked for the checks around the crate that main's gate names, after the crate's own"
check 0 has "${log}" "the 7 checks a merge waits for, as main's gate names them, at the tip ${roomed_tip}" \
  "and the log counts them among those a merge waits for"
check 0 has "${log}" $'\n'"of those 7, ${around_said}"$'\n' "and says how many are of each kind, naming those around"
# And with no tip, where the head's own gate names them.
orders
mac_fetched
shell_says
ran "${work}/roomy-origin" "${roomed}"
check 0 has "${log}" "the head's own gate is asked what a merge waits for: 7 checks (main's gate names 7)" \
  "with no tip the head's own gate is asked, the checks around the crate among its list"
check 0 has "${log}" $'\n'"of those 7, ${around_said}"$'\n' "and they are counted apart there too"
check 0 has "${asked}" \
  "mycelium/${roomed} ${at_head} checks.x86_64-linux.reads-the-crate checks.x86_64-linux.reads-it-too" \
  "and each is built at the head with the crate's own"
# The words are the head's own there, so an answer with a line that
# has no check's shape is kept from the log whole.
orders
mac_fetched
shell_says
ran "${work}/roomy-origin" "${shapeless}"
check 0 lacks "${log}" "of those 7" \
  "a head whose own gate says a line that is no check's among those around has none of them counted"
check 0 lacks "${log}" "a word of its own" "and no word of that line is in the log"

finish
