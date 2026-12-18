# shellcheck shell=bash
# The programs that stand in for nix, nix-offload and cargo in the
# cases of the writers' gate, sourced by a suite of them once
# gate-test-kit.sh has named ${work}: each keeps what it was asked
# and answers as a case orders, cargo saying each test program's
# result by a program that keeps how it stood. With them, what each suite does to a
# case's orders, a repository whose main the run can tell an address
# by, one with a head cut on that main, and how a suite that keeps a
# run's end judges it and its log.

: "${work:?Source gate-test-kit.sh before writers-gate-stand-ins.sh}"
: "${failed:?Source gate-test-kit.sh before writers-gate-stand-ins.sh}"
# A shell that names a main or a cargo to red-first, a place to fetch
# main from, or a bound, names none to a suite's cases.
unset RED_FIRST_MAIN RED_FIRST_CARGO WRITERS_GATE_FROM WRITERS_GATE_QUIET

# The stand-ins, first on the path. STUB names the folder a case's
# orders lie in and what each was asked is kept in. The run asks nix
# for a dev shell and nothing else, and nix-offload for nothing: each
# keeps any other asking, so a case can say there was none.
export STUB="${work}/orders"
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
  *)
    echo "$*" >> "${STUB}/nix-else"
    exit 1
    ;;
esac
NIX
printf '#!%s\n' "${BASH}" > "${work}/bin/nix-offload"
cat >> "${work}/bin/nix-offload" << 'OFFLOAD'
echo "$*" >> "${STUB}/offload"
exit 1
OFFLOAD
printf '#!%s\n' "${BASH}" > "${work}/bin/cargo"
cat >> "${work}/bin/cargo" << 'CARGO'
echo "$*" >> "${STUB}/cargo"
stands=$(git rev-parse HEAD 2> /dev/null) || stands=nowhere
left=$(git status --short 2> /dev/null | grep -c .) || left=0
echo "${stands} left=${left} $*" >> "${STUB}/cargo-at"
echo "${CARGO_TARGET_DIR:-none} $*" >> "${STUB}/cargo-kept"
# The folder for temporary files as each asking was handed it: one
# the run was handed itself, or a link that leads to a folder, said
# with where it leads.
if [[ -L ${TMPDIR-} && -d ${TMPDIR}/ ]]; then
  echo "linked ${TMPDIR} $(readlink "${TMPDIR}") $*" >> "${STUB}/cargo-tmp"
else
  echo "handed ${TMPDIR-} $*" >> "${STUB}/cargo-tmp"
fi
# The home each asking of cargo was handed, which is cargo's own: a
# test program's is kept by the program.
echo "${HOME-} $*" >> "${STUB}/cargo-home"
# Whether the last run's `rc` still stood as a step of this one ran.
[[ ! -e ${STUB%/*}/out/rc ]] || echo "rc stood" > "${STUB}/stale"
# An order laid in the target folder a step is asked on is that
# folder's own, as what an earlier run left there is: it is taken
# ahead of the case's, and is gone once the folder is emptied.
kept=${CARGO_TARGET_DIR:-${STUB}}/orders
ordered() {
  local code=0
  [[ ! -f ${STUB}/rc-$1 ]] || code=$(< "${STUB}/rc-$1")
  [[ ! -f ${kept}/rc-$1 ]] || code=$(< "${kept}/rc-$1")
  exit "${code}"
}
said() {
  if [[ -f ${kept}/$1 ]]; then
    cat "${kept}/$1"
  elif [[ -f ${STUB}/$1 ]]; then
    cat "${STUB}/$1"
  else
    printf '%s\n' "${@:2}"
  fi
}
# The runner cargo takes for the machine it runs on, by the name it
# reads one from its environment under: none where the step names
# none for this machine, as cargo then runs a test program itself.
case "$(uname -s) $(uname -m)" in
  'Linux x86_64') host=X86_64_UNKNOWN_LINUX_GNU ;;
  'Linux aarch64') host=AARCH64_UNKNOWN_LINUX_GNU ;;
  'Darwin arm64') host=AARCH64_APPLE_DARWIN ;;
  *) host=NONE ;;
esac
named=CARGO_TARGET_${host}_RUNNER
read -r -a runner <<< "${!named-}"
# What a step of tests says, as test programs say it: each line that
# ends a program's run, `test result:`, is said by a program of its
# own, run as cargo runs one, through the runner where there is one;
# every other line is said as it is. A program that can't be run
# says nothing, and cargo ends 101 for it.
by_programs() {
  local line code=0
  while IFS= read -r line; do
    if [[ ${line} == "test result:"* ]]; then
      "${runner[@]}" "${0%/*}/a-test-program" "${line}" || code=101
    else
      printf '%s\n' "${line}"
    fi
  done
  return "${code}"
}
# A build says the crate compiled, as cargo does of a tree it builds,
# or what a case orders in its place, and ends as ordered. How cargo
# was told to say its words is kept, and what each name it takes a
# compiler by, or what runs one, held as the build was asked.
built() {
  echo "$1 quiet=${CARGO_TERM_QUIET:-unset} colour=${CARGO_TERM_COLOR:-unset}" \
    >> "${STUB}/cargo-told"
  echo "$1 ${RUSTC:-none} ${RUSTC_WRAPPER:-none} ${RUSTC_WORKSPACE_WRAPPER:-none}" \
    "${CARGO_BUILD_RUSTC:-none} ${CARGO_BUILD_RUSTC_WRAPPER:-none}" \
    "${CARGO_BUILD_RUSTC_WORKSPACE_WRAPPER:-none}" >> "${STUB}/cargo-by"
  said "$1-build" "   Compiling mycelium v0.1.0 (${PWD})"
  ordered "$1-build"
}
case "$*" in
  metadata*)
    [[ ! -f ${STUB}/metadata-says ]] || cat "${STUB}/metadata-says" >&2
    printf '{"targets":[{"kind":["lib"]},{"kind":["bin"]}'
    for each in tests/*.rs; do
      [[ ! -e ${each} ]] || printf ',{"kind":["test"]}'
    done
    echo ',{"kind":["bench"]}]}'
    ;;
  *--no-run*--lib) built lib ;;
  *--no-run*) built rest ;;
  *--lib)
    said lib "test result: ok. 5 passed; 0 failed; 0 ignored" | by_programs || exit
    ordered lib
    ;;
  *--doc)
    # Cargo names the doc tests, then rustdoc runs their one program.
    echo "   Doc-tests fixture"
    by_programs <<< "test result: ok. 1 passed; 0 failed; 0 ignored"
    ;;
  test*)
    if [[ -f ${STUB}/rest ]]; then
      by_programs < "${STUB}/rest"
      exit
    fi
    # The command's own tests, then each file under tests/ in the tree
    # this is run in.
    {
      echo "test result: ok. 2 passed; 0 failed; 0 ignored"
      for each in tests/*.rs; do
        [[ ! -e ${each} ]] || echo "test result: ok. 2 passed; 0 failed; 0 ignored"
      done
    } | by_programs
    ;;
  *) exit 1 ;;
esac
CARGO
# A test program: it keeps how it stood as it ran, its home, whether
# that home can be opened and what the kernel says bars it from
# gaining privileges, `none` on a machine whose /proc says no such
# thing, and says the one line it was handed.
printf '#!%s\n' "${BASH}" > "${work}/bin/a-test-program"
cat >> "${work}/bin/a-test-program" << 'PROGRAM'
opens=no bar=none
[[ ! -d ${HOME-} ]] || opens=yes
if [[ -r /proc/self/status ]]; then
  while read -r key value _; do
    [[ ${key} != NoNewPrivs: ]] || bar=${value}
  done < /proc/self/status
fi
echo "home ${HOME-} opens ${opens} bar ${bar}" >> "${STUB}/stood"
printf '%s\n' "$1"
PROGRAM
chmod +x "${work}"/bin/*
export PATH="${work}/bin:${PATH}"

# A case's orders, emptied.
orders() {
  rm -rf "${STUB}"
  mkdir -p "${STUB}"
}
# What a suite's run of the gate keeps for its cases: `code` is how
# it ended, `log` its log, `steps` each step's end in it, and `ended`
# what its rc file says.
code=0
log=
steps=
ended=
# Whether the last run ended as meant, by its end and its rc file
# alike, with the steps named.
ends() {
  local meant=$1 stepped=$2 why=$3
  if [[ "${code} ${ended}" != "${meant} rc=${meant}" || ${steps} != "${stepped}" ]]; then
    echo "FAIL ${why}: it ended ${code} and ${ended}, its steps ${steps}, and its log: ${log}" >&2
    failed=1
  fi
}
# Whether the last run's log holds the line named, whole, or doesn't.
logged() {
  local holds=$1 line=$2 why=$3 has=lacks
  [[ $'\n'"${log}"$'\n' != *$'\n'"${line}"$'\n'* ]] || has=holds
  if [[ ${has} != "${holds}" ]]; then
    echo "FAIL ${why}: the log ${has} «${line}»: ${log}" >&2
    failed=1
  fi
}
# Main's rule of a head's address, its watch of a step of tests, its
# held count and its leave of a head that moves nothing compiled,
# which the run reads from origin's main: the copies beside this
# file, staged for the commit after.
rule_beside=$(realpath "$(dirname "${BASH_SOURCE[0]}")")/writers-gate-address.sh
watch_beside=${rule_beside%/*}/writers-gate-watched.sh
rule_laid() {
  mkdir -p scripts
  cp "${rule_beside}" scripts/writers-gate-address.sh
  cp "${watch_beside}" scripts/writers-gate-watched.sh
  cp "${watch_beside%-watched.sh}-held.sh" scripts/writers-gate-held.sh
  cp "${watch_beside%-watched.sh}-left.sh" scripts/writers-gate-left.sh
  git add scripts/writers-gate-address.sh scripts/writers-gate-watched.sh \
    scripts/writers-gate-held.sh scripts/writers-gate-left.sh
}
# A repository made at the folder named and entered, its main holding
# twenty commits, each under the kit's address, the first laying
# those four and the rest changing nothing: as many as the run asks
# for before it tells which address main bears, so a case's own
# commits are judged by it.
seasoned_at() {
  local nth
  git init -q -b main "$1"
  into "$1"
  rule_laid
  for nth in {1..20}; do
    git commit -q --allow-empty -m "main before these cases, ${nth}"
  done
}
# Such a repository at ${work}/origin, entered: a main whose
# red-first judges nothing, and a branch `topic` cut on it whose one
# commit changes the library. Main is left checked out.
topic_on_main() {
  local main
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
  commit "a head that changes the library" > /dev/null
  git checkout -q main
}
