#!/usr/bin/env bash
# The writers' gate's cases of how a step's test programs stand: each
# runs with the home a build of the tests under nix hands one, which
# nothing can open, and on Linux barred from gaining privileges,
# while cargo keeps the home the run was handed; the log says how
# many ran so, none where the doc tests hold no test to run; and the
# step is red where a test program said a result and ran otherwise, where one ran unbarred, where no setpriv is on
# the path, and, nothing run, where that home stands on the machine.
# The rest of the gate's cases are in writers-gate-test.sh, which is
# long.
#
#   writers-gate-stands-test.sh RUN
set -euo pipefail

usage="writers-gate-stands-test.sh RUN"
gate=$(realpath "${1:?Name the run: ${usage}}")
# A shell that names a main or a cargo to red-first, a place to fetch
# main from, or a bound, names none to these cases.
unset RED_FIRST_MAIN RED_FIRST_CARGO WRITERS_GATE_FROM WRITERS_GATE_QUIET
# shellcheck source=scripts/gate-test-kit.sh
source "$(dirname "${BASH_SOURCE[0]}")/gate-test-kit.sh"
# shellcheck source=scripts/writers-gate-stand-ins.sh
source "$(dirname "${BASH_SOURCE[0]}")/writers-gate-stand-ins.sh"

# Cargo stood in for once more: with `elsewhere` among the orders it
# runs the library's tests as a cargo that builds for a machine the
# step names no runner for, so their program runs as it is, and with
# `no-doc-tests` it says of the doc tests what rustdoc says where
# there is none to run, a result and no program. Every other call is
# the stand-in's own.
mv "${work}/bin/cargo" "${work}/bin/cargo-as-ordered"
cat > "${work}/bin/cargo" << EOF
#!${BASH}
if [[ -f \${STUB}/elsewhere && \$* == *--lib && \$* != *--no-run* ]]; then
  unset CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUNNER \\
    CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER CARGO_TARGET_AARCH64_APPLE_DARWIN_RUNNER
fi
if [[ -f \${STUB}/no-doc-tests && \$* == *--doc ]]; then
  printf '%s\n' "   Doc-tests fixture" "running 0 tests" \\
    "test result: ok. 0 passed; 0 failed; 0 ignored"
  exit 0
fi
exec "${work}/bin/cargo-as-ordered" "\$@"
EOF
# Setpriv stood in for: it keeps what it was asked, then asks the
# machine's own, the next of that name on the path, the same; with
# `unbarred` among the orders, or where the machine has none, it
# runs what it was handed as it is.
cat > "${work}/bin/setpriv" << EOF
#!${BASH}
echo "\$*" >> "\${STUB}/setpriv"
if [[ ! -f \${STUB}/unbarred ]]; then
  while IFS= read -r own; do
    [[ \${own} -ef \$0 ]] || exec "\${own}" "\$@"
  done < <(type -a -P setpriv)
fi
shift
exec "\$@"
EOF
chmod +x "${work}/bin/cargo" "${work}/bin/setpriv"

# The repository: a main whose red-first judges nothing, and a head
# cut on it that changes the library.
seasoned_at "${work}/origin"
mkdir -p scripts src tests
echo 'echo "0 red first, 0 pins that passed before. Named by the plain reading alone: 0."' \
  > scripts/red-first.sh
printf '%s\n' '[package]' 'name = "fixture"' > Cargo.toml
echo 'pub fn lent() {}' > src/lib.rs
echo '#[test] fn holds() {}' > tests/held.rs
git add scripts src tests Cargo.toml
main=$(commit "a main")
git checkout -q -b topic "${main}"
echo 'pub fn more() {}' >> src/lib.rs
git add src
head=$(commit "a head that changes the library")
git checkout -q main

# The run of the head, with the orders a case laid before it, under a
# home that can be opened: `code` is how it ended, `log` its log,
# `steps` each step's end in it, `ended` what its rc file says,
# `stood` how each test program said it stood, and `asked` what
# setpriv was asked ahead of each, sorted.
mkdir "${work}/home"
ran() {
  rm -rf "${work}/run" "${work}/out"
  git clone -q "${work}/origin" "${work}/run" 2> /dev/null
  git -C "${work}/run" checkout -q --detach
  code=0
  cd "${work}/run"
  HOME="${work}/home" WRITERS_GATE_OUT="${work}/out" CARGO_TARGET_DIR="${work}/target" \
    bash "${gate}" "${head}" > "${work}/said" 2>&1 || code=$?
  cd "${work}"
  log=$(< "${work}/out/gate-${head:0:8}.log")
  steps=$(grep -o '^[a-z-]*-rc=[0-9]*' <<< "${log}" | LC_ALL=C sort | tr '\n' ' ') || steps=
  ended="no rc file"
  [[ ! -f ${work}/out/rc ]] || ended=$(< "${work}/out/rc")
  stood=
  [[ ! -f ${STUB}/stood ]] || stood=$(< "${STUB}/stood")
  asked=
  [[ ! -f ${STUB}/setpriv ]] ||
    asked=$(sed 's/ --barred .*//' "${STUB}/setpriv" | LC_ALL=C sort)
}
every="doc-rc=0 lib-build-rc=0 lib-rc=0 red-first-rc=0 rest-build-rc=0 rest-rc=0 "
# How a test program stands on this machine once the gate has run it:
# barred on Linux, where the kernel says so, and by nothing elsewhere.
home=/homeless-shelter
if [[ ${OSTYPE} == linux* ]]; then
  bar=1
  so="as a build of the tests under nix runs one, with the home ${home}, which nothing can open,"
  so+=" and barred from gaining privileges"
else
  bar=none
  so="with the home ${home}, which nothing can open, as a build of the tests under nix hands"
  so+=" one, and barred from nothing, as a machine that is no Linux bars none"
fi
as_built="home ${home} opens no bar ${bar}"

# Each test program of a green run stands as a build under nix has
# one stand, the library's, the command's, the one file under tests/
# and the doc tests', and cargo itself keeps the home the run was
# handed, at a build and at a step of tests alike.
orders
ran
ends 0 "${every}" "a head whose test programs stand as a build under nix has them stand passes"
if [[ ${stood} != "${as_built}"$'\n'"${as_built}"$'\n'"${as_built}"$'\n'"${as_built}" ]]; then
  echo "FAIL each of the four test programs ran with the home ${home}, which it couldn't" \
    "open, and barred as this machine bars one: ${stood}" >&2
  failed=1
fi
if grep -qv "^${work}/home " "${STUB}/cargo-home"; then
  echo "FAIL cargo keeps the home the run was handed, whatever it is asked:" \
    "$(< "${STUB}/cargo-home")" >&2
  failed=1
fi
by="${work}/out"
if [[ ${bar} == 1 ]]; then
  meant="--no-new-privs ${by}/doc.by/writers-gate-as-built"
  meant+=$'\n'"--no-new-privs ${by}/lib.by/writers-gate-as-built"
  meant+=$'\n'"--no-new-privs ${by}/rest.by/writers-gate-as-built"
  meant+=$'\n'"--no-new-privs ${by}/rest.by/writers-gate-as-built"
else
  meant=
fi
if [[ ${asked} != "${meant}" ]]; then
  echo "FAIL setpriv is asked to bar each test program on Linux, and for nothing elsewhere:" \
    "${asked}" >&2
  failed=1
fi
for step in lib:1 rest:2 doc:1; do
  logged holds "test programs the step ${step%:*} ran ${so}: ${step#*:}" \
    "the log says how many test programs of the step ${step%:*} ran so"
  if [[ -e ${work}/out/${step%:*}.by ]]; then
    echo "FAIL the step ${step%:*} leaves no runner behind: ${work}/out/${step%:*}.by" >&2
    failed=1
  fi
done
if [[ ${log} == *"BUILT IS RED"* ]]; then
  echo "FAIL a run whose test programs stood as built names no red of how they stood: ${log}" >&2
  failed=1
fi
one="ran barred ${bar} a-test-program"
beside=
[[ ! -f ${work}/out/rest.stood ]] || beside=$(< "${work}/out/rest.stood")
if [[ ${beside} != "${one}"$'\n'"${one}" ]]; then
  echo "FAIL what each test program of a step stood as is kept beside the step's words:" \
    "${beside}" >&2
  failed=1
fi

# Doc tests with no test to run: rustdoc says a result and runs no
# program, so the step ran none as built and is no red for it.
orders
: > "${STUB}/no-doc-tests"
ran
ends 0 "${every}" "a head whose doc tests hold no test to run passes"
logged holds "test programs the step doc ran ${so}: 0" \
  "the log says no test program of the doc tests ran, where rustdoc had none to run"

# A cargo that builds for a machine the step names no runner for runs
# the library's test program as it is: it says a result and ran with
# the run's own home, so the step is red and the rest end as they
# would.
orders
: > "${STUB}/elsewhere"
ran
ends 1 "doc-rc=0 lib-build-rc=0 lib-rc=1 red-first-rc=0 rest-build-rc=0 rest-rc=0 " \
  "a test program that said a result and ran through no runner is red"
meant="BUILT IS RED: 1 test programs of the step lib said a result and 0 of them ran through"
meant+=" the runner the step named to cargo, so the rest ran with this machine's home and"
meant+=" unbarred, where a build of the tests under nix hands each a home nothing can open:"
meant+=" cargo here builds for a machine the watch names no runner for, or takes its runner"
meant+=" from elsewhere. \`cargo -vV\` in the crate's dev shell says the machine as \`host\`:"
meant+=" say it, with ${work}/out/lib.stood, to whoever keeps main's merge rules."
logged holds "${meant}" "the log says whole how many said a result and how many ran as built"
if [[ $'\n'"${stood}" != *$'\n'"home ${work}/home opens yes bar "* ]]; then
  echo "FAIL the case's own program ran with the run's home, as the cargo it orders runs" \
    "one: ${stood}" >&2
  failed=1
fi

# A setpriv that bars nothing, on a machine whose programs are not
# barred as they start: each test program says what the kernel says
# of it, so the steps are red. A machine that bars every program, as
# a build under nix does these cases, can't show it, and says so.
own=unread
if [[ -r /proc/self/status ]]; then
  while read -r key value _; do
    [[ ${key} != NoNewPrivs: ]] || own=${value}
  done < /proc/self/status
fi
if [[ ${bar} == 1 && ${own} == 0 ]]; then
  orders
  : > "${STUB}/unbarred"
  ran
  ends 1 "doc-rc=1 lib-build-rc=0 lib-rc=1 red-first-rc=0 rest-build-rc=0 rest-rc=1 " \
    "a test program the kernel says is not barred is red"
  meant="BUILT IS RED: a test program of the step lib ran under setpriv --no-new-privs and the"
  meant+=" kernel said it was not barred from gaining privileges, as a build of the tests under"
  meant+=" nix bars each, so a case green here judges nothing of such a build. What each"
  meant+=" program stood as is kept in ${work}/out/lib.stood: say it, with that file, to"
  meant+=" whoever keeps main's merge rules."
  logged holds "${meant}" "the log says whole that a test program ran unbarred"
else
  echo "not run here: the case of a setpriv that bars nothing, since this machine bars every" \
    "program as it starts or is no Linux (NoNewPrivs ${own})"
fi

# No setpriv on the path, on Linux: no test program is run, and each
# step of tests is red. The path is every program on it linked into
# one folder by its name, the first of a name standing, but setpriv.
if [[ ${bar} == 1 ]]; then
  mkdir "${work}/less"
  IFS=: read -r -a folders <<< "${PATH}"
  for folder in "${folders[@]}"; do
    ln -s "${folder}"/* "${work}/less/" 2> /dev/null || true
  done
  rm -f "${work}/less/setpriv"
  orders
  PATH="${work}/less" ran
  ends 1 "doc-rc=1 lib-build-rc=0 lib-rc=1 red-first-rc=0 rest-build-rc=0 rest-rc=1 " \
    "a step of tests with no setpriv on its path is red"
  meant="BUILT IS RED: the step lib found no setpriv on the path its test programs are run with,"
  meant+=" so none could be barred from gaining privileges, as a build of the tests under nix"
  meant+=" bars each, and those were not run. The crate's dev shell on main holds util-linux,"
  meant+=" which has it: make the head again on main, or lay util-linux on $(uname -n), and ask"
  meant+=" this run again."
  logged holds "${meant}" "the log says whole that no setpriv was found"
  if [[ -n ${stood} ]]; then
    echo "FAIL no test program is run where none can be barred: ${stood}" >&2
    failed=1
  fi
fi

# The home a build under nix hands a test program stands on no
# machine these cases run on, so the watch on main is laid with a
# folder that does stand named in its place: no step of tests is
# run, each is red, and no test program ran.
into "${work}/origin"
mkdir "${work}/stands"
sed "s|=/homeless-shelter |=${work}/stands |" "${watch_beside}" > scripts/writers-gate-watched.sh
if cmp -s "${watch_beside}" scripts/writers-gate-watched.sh; then
  echo "FAIL the watch names the home a test program is handed as these cases read it," \
    "\`=${home} \`, so a folder that stands can be named in its place" >&2
  failed=1
fi
git add scripts
commit "a main whose watch names a home that stands" > /dev/null
orders
ran
ends 1 "doc-rc=1 lib-build-rc=0 lib-rc=1 red-first-rc=0 rest-build-rc=0 rest-rc=1 " \
  "a machine that holds the home a test program is handed runs no step of tests"
meant="BUILT IS RED: $(uname -n) holds ${work}/stands, the home a build of the tests under nix"
meant+=" hands each test program because nothing can open it, so no test program here would"
meant+=" stand as one does in such a build, and the step lib was not run. Take ${work}/stands"
meant+=" off $(uname -n), or lend the run another machine, and ask this run again."
logged holds "${meant}" "the log says whole that the home stands on the machine"
if [[ -n ${stood} ]] || grep -q -- '--no-fail-fast' "${STUB}/cargo"; then
  echo "FAIL no step of tests is asked of cargo where that home stands: $(< "${STUB}/cargo")" >&2
  failed=1
fi
finish
