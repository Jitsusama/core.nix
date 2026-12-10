#!/usr/bin/env bash
# A writer's own run of a head before it lands, on a room lent for
# builds: the lints, the tests and the checks a merge waits for, so a
# red among them is the writer's to find and not main's.
#
#   writers-gate.sh HEAD [TIP]
#
# HEAD is the head's whole sha; TIP the whole sha of the tip made of it
# on main, where one is made. Run main's own copy, as the merge gate is
# run, in a checkout kept for runs, so the steps and their order are
# main's and what main has learned since the head was cut is asked of
# it. What a step runs of the tree is the head's own: `nix/counts.sh`,
# `nix/tree.sh`, `scripts/red-first.sh` and, with no tip, the list its
# own gate names:
#
#   git fetch -q --no-tags origin +refs/heads/main:refs/remotes/origin/main &&
#     run=$(git show refs/remotes/origin/main:scripts/writers-gate.sh) &&
#     bash -c "${run}" writers-gate.sh HEAD TIP
#
# It lays HEAD in the checkout it stands in, detached, so it refuses a
# checkout standing on a branch at any other commit: that one is
# somebody's work. WRITERS_GATE_FROM names where it fetches from, a
# remote or an address, `origin` unless set. What it says is laid under
# the folder WRITERS_GATE_OUT names, or one under TMPDIR named for the
# head: the log, `gate-HEAD8.log`, with each step's rc, seconds and
# end in the order the steps ended; each step's words in a file of its
# own; the keeper's record of what passed at the tip and at the head,
# unchanged, with its sum; and `rc`, with `rc.txt` saying the same.
# It ends 0 where every step did, 1 where one didn't, where main
# couldn't be fetched or where the head, its base or main's gate
# couldn't be read, 2 where it was asked for nothing it could run.
#
# THE STEPS. The quick lints come first, one after another: rustfmt,
# `nix/counts.sh`, `nix/tree.sh` and rumdl. Where one is red nothing
# else is run. Then, beside one another and each on a target folder
# of its own under CARGO_TARGET_DIR: clippy; `scripts/red-first.sh`
# over what the head adds; a type-check for a Mac; the library's own
# tests; and the command's tests with every file under tests/ and the
# doc tests after them. Beside those, in nix's sandbox:
#
# - with a tip, the checks a merge waits for, as main's gate names
#   them, at the tip, so the keeper keeps them as passed there and the
#   gate can read them;
# - with no tip, the checks the head's OWN gate names, but clippy and
#   the Mac's type-check, which cargo runs here, at the head. A head
#   cut before a check joined main's list holds no such check in its
#   flake, and asked for it nix ends in seconds having built nothing.
#   Where the head's gate can't say its list, main's is asked;
# - at the head, the tests in a debug build, where the merge gate owes
#   them: where the head changes `src/share`, `src/node/hub.rs`,
#   `tests/hubs.rs` or `tests/realm`, and where a line the head adds to
#   a test names a file nix's sandbox doesn't hold or runs git. The run
#   reads both by itself and says what it read either way.
#
# Its last step counts the test programs that said a result against the
# ones cargo lists, so a program dropped is a red.
#
# THE MAC'S TYPE-CHECK is `cargo check` of the library, the command,
# every test program and the benches for aarch64-apple-darwin, on
# Linux. Nothing is linked, no test is run and no C is compiled, so
# what passed it is type-checked for a Mac and never built for one.
# With a tip, where main's gate names `mycelium-type-checks-for-a-mac`
# among the checks a merge waits for, that check does it at the tip and
# this step says so in one line and isn't run. Where main's gate
# doesn't, the step reads the tip's tree, laid beside the checkout,
# since that tree is what lands. With no tip it reads the head. The
# Mac's standard library is read out of the Mac's own rustc of the
# nixpkgs the tree locks, fetched from the cache and never run. Where
# the cache lacks it, where the tip's tree can't be laid, or where the
# dev shell's own rustc doesn't say where its library is, the step is
# NOT RUN, says so in a line opening `MAC NOT RUN`, and the run goes on
# without it: that is a fault of the room and no red of the head. One
# build script asks a C compiler for the Mac's NEON code, and two
# programs that only write an empty file stand where it asks for a
# compiler and an archiver: a type-check reads the work of neither.
#
# WHAT IT CAN'T SEE. Nix runs the tests with git, openssh and
# util-linux alone on its path, a home it can't write, no node's socket
# and no network, where this run has the dev shell's programs and the
# room's home; so a test leaning on either passes here and may fail at
# main. Of the checks left for main only the tests in a debug build
# are ever built here, and only where owed: the release build, the
# build as shipped and the build that needs no libraries are main's
# set's to find. The head's lists are counted by the head's own
# `nix/counts.sh`, where the merge gate counts them by main's. A head
# that changes Cargo.lock always names a tip, since only
# the build in nix reads the hash of what is fetched. And the tests
# under tests/ run while the library's test program still builds beside
# them, so a test holding a bar of time may fail here and nowhere else.
set -uo pipefail

usage() {
  echo "writers-gate: $1" >&2
  echo "usage: writers-gate.sh HEAD [TIP], each a whole sha" >&2
  exit 2
}
(($# == 1 || $# == 2)) || usage "it takes a head and, where one is made, its tip"
H=$1
TIP=${2:-none}
[[ ${H} =~ ^[0-9a-f]{40}$ ]] || usage "${H} isn't a whole sha"
[[ ${TIP} == none || ${TIP} =~ ^[0-9a-f]{40}$ ]] || usage "${TIP} isn't a whole sha"
work=$(git rev-parse --show-toplevel 2> /dev/null) || usage "it's run inside a checkout"
from=${WRITERS_GATE_FROM:-origin}
out=${WRITERS_GATE_OUT:-${TMPDIR:-/tmp}/writers-gate-${H:0:8}}
mkdir -p "${out}" || usage "${out} can't be made"
out=$(cd "${out}" && pwd) || usage "${out} can't be read"
L=${out}/gate-${H:0:8}.log
{
  date -u +%FT%TZ
  uname -n
  nproc
  uptime
} > "${L}" 2>&1
# What the shell that asked this names for the run's steps is said
# where it names anything: where main is fetched from, where that
# isn't origin, and the program red-first runs as cargo, where the
# name isn't empty, which red-first reads as none. Until the change
# after 10 December 2026's fourth neither stood in the log, so a
# head read against another place's main, or tested by another
# program, showed nowhere.
if [[ ${from} != origin ]]; then
  echo "WRITERS_GATE_FROM names ${from:0:200}: main is fetched from there" >> "${L}"
fi
if [[ -n ${RED_FIRST_CARGO:-} ]]; then
  echo "RED_FIRST_CARGO names ${RED_FIRST_CARGO:0:200}: red-first runs that as cargo" >> "${L}"
fi
# RED_FIRST_MAIN is the word of whoever runs red-first, and a gate's
# run hands it none: red-first reads main as this run fetches it. A
# shell that held one where this was asked, a room's or a writer's,
# would have had the head read against a line of its own naming,
# with nothing in the log to show it.
if [[ -n ${RED_FIRST_MAIN+set} ]]; then
  echo "RED_FIRST_MAIN was set where this was asked, to «${RED_FIRST_MAIN:0:200}», and is" \
    "unset here: red-first reads main as fetched" >> "${L}"
  unset RED_FIRST_MAIN
fi
# A folder used before says nothing of that run while this one runs.
rm -f "${out}/rc" "${out}/rc.txt" "${out}"/at-tip-*.log "${out}"/at-head-*.log
end() {
  {
    date -u +%FT%TZ
    uptime
    echo "seconds=${SECONDS}"
    echo "rc=$1"
  } >> "${L}" 2>&1
  echo "rc=$1" > "${out}/rc"
  echo "rc=$1" > "${out}/rc.txt"
  echo "writers-gate: rc=$1, said in ${L}"
}
cd "${work}" || {
  end no-tree
  exit 1
}
stands=$(git rev-parse HEAD 2> /dev/null) || stands=
if on=$(git symbolic-ref -q --short HEAD) && [[ ${stands} != "${H}" ]]; then
  echo "writers-gate: ${work} stands on ${on}, which isn't ${H:0:12}; the run" \
    "lays the head there, detached, so run it in a checkout kept for runs" >&2
  end on-a-branch
  exit 2
fi
# Four target folders under the one named, since two cargos on one
# folder wait on each other's lock. Each is kept from run to run;
# red-first keeps main's build in a place of its own under the one it
# is handed, held by a lock, so a run beside this one takes the next.
K=${CARGO_TARGET_DIR:-${out}/target}/gate
mkdir -p "${K}"
# The dev shell's cargo is cargo itself here: the run is on a lent room
# already.
export WORK_RUNS_ELSEWHERE=1
fetched() {
  git fetch -q --no-tags "${from}" "$@" >> "${L}" 2>&1
}
# A main that can't be fetched is read by nothing: until the change
# after 10 December 2026's fourth the run went on with whatever main
# the checkout last held, and red-first read the head against that.
fetched +refs/heads/main:refs/remotes/origin/main || {
  echo "main can't be fetched from ${from:0:200}, so nothing here says what main holds" >> "${L}"
  end no-main
  exit 1
}
lay() {
  local sha=$1 at
  git cat-file -e "${sha}^{commit}" 2>> "${L}" || fetched "${sha}"
  at=$(git rev-parse HEAD)
  [[ ${at} == "${sha}" ]] || git checkout -q --detach "${sha}" >> "${L}" 2>&1
  at=$(git rev-parse HEAD)
  [[ ${at} == "${sha}" ]]
}
gate=$(git show refs/remotes/origin/main:scripts/merge-gate.sh 2>> "${L}") || {
  end no-gate
  exit 1
}
# One step on the target folder named: its words in a file of its own;
# its rc, seconds and end in the log.
step() {
  local name=$1 target=$2 code=0 began=${SECONDS} ended
  shift 2
  CARGO_TARGET_DIR=${target} "$@" > "${out}/${name}.out" 2>&1 || code=$?
  ended=$(date -u +%T)
  echo "${name}-rc=${code} seconds=$((SECONDS - began)) ended ${ended}" >> "${L}"
  return "${code}"
}
# Checks by name at one commit, built in nix's sandbox on this room, so
# the keeper keeps them as passed there. Where the commit can't be had
# by the repository's address it is read from the checkout. What failed
# is asked of nix by its derivation and its last words kept in the log.
built() {
  local sha=$1 log=$2 code=0 drv said failed
  shift 2
  nix-offload there --here --keep-going "github:Jitsusama/mycelium/${sha}" "$@" >> "${log}" 2>&1 || code=$?
  if ((code != 0)) && ! grep -q 'Cannot build\|test result' "${log}"; then
    code=0
    nix-offload there --here --keep-going "git+file://${work}?rev=${sha}" "$@" >> "${log}" 2>&1 || code=$?
  fi
  if ((code != 0)); then
    failed=$(sed -n "s/^error: Cannot build '\(.*\.drv\)'.*/\1/p" "${log}" | sort -u)
    while read -r drv; do
      [[ -n ${drv} ]] || continue
      echo "failed-log ${drv}" >> "${log}"
      said=$(nix log "${drv}" 2>&1) || echo "failed-log: nix log ended $?" >> "${log}"
      grep -E ' \.\.\. FAILED$|panicked at|error: test failed|targets? failed|^test result: FAILED|^FAIL ' <<< "${said}" |
        cut -c1-300 >> "${log}"
    done <<< "${failed}"
  fi
  return "${code}"
}
beside() {
  local name=$1 code=0 began=${SECONDS} ended
  shift
  "$@" || code=$?
  ended=$(date -u +%FT%TZ)
  echo "${name}-rc=${code} seconds=$((SECONDS - began)) ended ${ended}" >> "${L}"
  return "${code}"
}
# The keeper's record at one commit, brought out unchanged, its time kept.
record() {
  local sha=$1 sum=$2 kept changed
  for kept in /var/lib/nix-offload-passed "${XDG_STATE_HOME:-${HOME}/.local/state}/nix-offload/passed"; do
    if [[ -e ${kept}/${sha} ]]; then
      cp -p "${kept}/${sha}" "${out}/passed-${sha}"
      sha256sum "${out}/passed-${sha}" | cut -d' ' -f1 > "${out}/${sum}"
      changed=$(date -u -r "${kept}/${sha}" +%FT%TZ)
      echo "passed-from ${kept}/${sha}, last changed ${changed}" >> "${L}"
    fi
  done
}
# The Rust files of the head's diff that hold tests: each under tests/,
# each in a tests folder or named tests.rs under src/, and any other
# under src/ that holds a test module of its own.
test_files() {
  local base=$1 sha=$2 f changed
  changed=$(git diff --name-only --diff-filter=d "${base}" "${sha}" -- tests src)
  while read -r f; do
    case ${f} in
      *.rs) ;;
      *) continue ;;
    esac
    case ${f} in
      tests/* | src/tests/* | src/*/tests/* | src/tests.rs | src/*/tests.rs) echo "${f}" ;;
      src/*) ! git grep -q '#\[cfg(test)\]' "${sha}" -- "${f}" || echo "${f}" ;;
      *) ;;
    esac
  done <<< "${changed}"
}
# The lines the head adds to those files that name a file nix's sandbox
# doesn't hold, or run git: the first three. A comment's line reads no
# file and isn't counted, nor is a name that only ends in .git, as an
# address of a repository does.
outside() {
  local base=$1 sha=$2 f files
  files=$(test_files "${base}" "${sha}")
  while read -r f; do
    [[ -n ${f} ]] || continue
    git diff -U0 "${base}" "${sha}" -- "${f}" | grep '^+[^+]' | grep -v '^+[[:space:]]*//' |
      grep -E 'README\.md|AGENTS\.md|RETRIES\.md|scripts/|(^|[^a-z])nix/|flake\.nix|flake\.lock|(^|[^A-Za-z0-9_])\.git|Command::new\("git"\)|CARGO_MANIFEST_DIR' |
      sed "s|^|${f}: |"
  done <<< "${files}" | cut -c1-200 | sed -n '1,3p'
}
# Whether main's gate names the Mac's type-check among the checks a
# merge waits for.
mac_waits() {
  local asks
  asks=$(bash -c "${gate}" merge-gate.sh --asks 2>> "${L}") || return 1
  grep -q 'mycelium-type-checks-for-a-mac$' <<< "${asks}"
}
tp=
hp=
# Started once the lints have passed, beside red-first and the tests:
# the checks a merge waits for at the tip; and at the head, as one
# build so the keeper's record of the head is written by one hand,
# those the head's own gate names where no tip is made and the tests
# in nix's sandbox where the merge gate owes them.
after_lints() {
  local sha=$1 base=$2 asks left owed named its own mains kept
  local -a waits heads=()
  asks=$(bash -c "${gate}" merge-gate.sh --asks) || return 1
  mapfile -t waits <<< "${asks}"
  if [[ ${TIP} != none ]]; then
    git cat-file -e "${TIP}^{commit}" 2>> "${L}" || fetched "${TIP}"
    echo "the ${#waits[@]} checks a merge waits for, as main's gate names them, at the tip ${TIP}: ${waits[*]}" >> "${L}"
    beside at-tip built "${TIP}" "${out}/at-tip-${TIP:0:8}.log" "${waits[@]}" &
    tp=$!
  else
    # At a head the head's own gate names what its flake holds: main's
    # list may name a check that joined it after the head was cut.
    its=$(git show "${sha}:scripts/merge-gate.sh" 2>> "${L}") || its=
    own=
    [[ -z ${its} ]] || own=$(bash -s -- --asks <<< "${its}" 2>> "${L}") || own=
    if [[ -n ${own} ]] && ! grep -qv '^checks\.x86_64-linux\.[a-z0-9-][a-z0-9-]*$' <<< "${own}"; then
      mapfile -t waits <<< "${own}"
      mains=$(grep -c . <<< "${asks}")
      echo "no tip is named, so the head's own gate is asked what a merge waits for: ${#waits[@]} checks (main's gate names ${mains})" >> "${L}"
    else
      echo "no tip is named and the head's own gate did not say its list, so main's is asked of the head" >> "${L}"
    fi
    kept=$(printf '%s\n' "${waits[@]}" | grep -v 'mycelium-passes-clippy$\|mycelium-type-checks-for-a-mac$')
    [[ -z ${kept} ]] || mapfile -t heads <<< "${kept}"
    echo "those but clippy and the Mac's type-check, which cargo runs here, are built at the head: ${heads[*]}" >> "${L}"
  fi
  owed=$(git diff --name-only "${base}" "${sha}" -- src/share src/node/hub.rs tests/hubs.rs tests/realm | sed -n '1,3p')
  named=$(outside "${base}" "${sha}")
  if [[ -n ${owed} ]]; then
    echo "the head changes ${owed//$'\n'/ }, which main's gate holds to the tests in a debug build" >> "${L}"
  else
    echo "the head changes nothing under src/share, src/node/hub.rs, tests/hubs.rs or tests/realm" >> "${L}"
  fi
  if [[ -n ${named} ]]; then
    echo "the head adds test lines that name a file nix's sandbox does not hold, or run git:" >> "${L}"
    echo "${named}" >> "${L}"
  else
    echo "the head adds no test line that names a file nix's sandbox does not hold or runs git (a comment's line not counted)" >> "${L}"
  fi
  if [[ -n ${owed} || -n ${named} ]]; then
    left=$(bash -c "${gate}" merge-gate.sh --asks --after | grep 'mycelium-tests-pass-in-dev$') || return 1
    echo "so ${left} is built at the head" >> "${L}"
    heads+=("${left}")
  else
    echo "so the tests in nix's sandbox are not owed at the head and are not run" >> "${L}"
  fi
  if ((${#heads[@]})); then
    beside at-head built "${sha}" "${out}/at-head-${sha:0:8}.log" "${heads[@]}" &
    hp=$!
  fi
}
# Why the Mac's type-check wasn't run, said as no red.
mac_not_run() {
  echo "MAC NOT RUN: $1, so $2 is NOT type-checked for a Mac on Linux and the run goes on without it; no red by it." >> "${L}"
}
# What lands type-checked for a Mac, on a kept folder of its own: the
# made tip's tree where a tip is named, laid whole beside the checkout,
# and the head where none is. Run beside the others alone, so what it
# exports and where it stands stay its own.
mac() {
  local code=0 path host each name sys=${out}/mac src=${work} flake=. what="the head"
  if [[ ${TIP} != none ]] && mac_waits; then
    echo "mac: a tip is named and main's gate names checks.x86_64-linux.mycelium-type-checks-for-a-mac among those built at it, so the tip ${TIP:0:12} is type-checked for a Mac on Linux by that check and this step is not run; its rc is the tip's checks' rc" >> "${L}"
    return 0
  fi
  if [[ ${TIP} != none ]]; then
    src=${K}/mac-src
    flake=path:${src}
    what="the tip ${TIP:0:12} (the head as it lands on main)"
    git cat-file -e "${TIP}^{commit}" 2>> "${L}" || fetched "${TIP}"
    rm -rf "${src}"
    mkdir -p "${src}"
    # Each file is dated as it is laid, so cargo reads every one of the
    # tip's own as changed and none as built by an earlier run.
    git archive "${TIP}" 2>> "${L}" | tar -xm -C "${src}" 2>> "${L}" || rm -f "${src}/Cargo.toml"
    if [[ ! -f ${src}/Cargo.toml ]]; then
      mac_not_run "the tip's tree could not be laid beside the checkout" "${what}"
      return 0
    fi
  fi
  cd "${src}" || return 1
  path=$(nix eval --raw --inputs-from "${flake}" nixpkgs#legacyPackages.aarch64-darwin.rustc.unwrapped.outPath 2>> "${L}") || path=
  if [[ -n ${path} && ! -d ${path}/lib/rustlib/aarch64-apple-darwin/lib ]]; then
    nix-store --realise "${path}" > "${out}/mac-fetch.out" 2>&1 ||
      nix copy --from https://cache.nixos.org "${path}" >> "${out}/mac-fetch.out" 2>&1
  fi
  if [[ -z ${path} || ! -d ${path}/lib/rustlib/aarch64-apple-darwin/lib ]]; then
    mac_not_run "the cache lacks the Mac's rustc path (${path:-none named by the nixpkgs it locks})" "${what}"
    return 0
  fi
  host=$(nix develop "${flake}" -c rustc --print sysroot 2>> "${L}") || host=
  if [[ -z ${host} || ! -d ${host}/lib/rustlib ]]; then
    mac_not_run "the dev shell's own rustc did not say where its library is (${host:-nothing said})" "${what}"
    return 0
  fi
  rm -rf "${sys}"
  mkdir -p "${sys}/root/lib/rustlib" "${sys}/no-sdk"
  ln -s "${path}/lib/rustlib/aarch64-apple-darwin" "${sys}/root/lib/rustlib/aarch64-apple-darwin"
  for each in "${host}"/lib/rustlib/*; do
    name=${each##*/}
    [[ -e ${sys}/root/lib/rustlib/${name} ]] || ln -s "${each}" "${sys}/root/lib/rustlib/${name}"
  done
  cat > "${sys}/check.sh" << 'EOS'
#!/usr/bin/env bash
export RUSTFLAGS="${RUSTFLAGS:-} --sysroot ${MAC_SYSROOT}"
exec cargo check --locked --keep-going --target aarch64-apple-darwin --all-targets
EOS
  cat > "${sys}/no-cc" << 'EOS'
#!/usr/bin/env bash
out=
while (($#)); do
  case $1 in
    -o)
      out=$2
      shift
      ;;
    -o*) out=${1#-o} ;;
    *) ;;
  esac
  shift
done
[[ -z ${out} ]] || : > "${out}"
exit 0
EOS
  cat > "${sys}/no-ar" << 'EOS'
#!/usr/bin/env bash
[[ $# -lt 2 ]] || : > "$2"
exit 0
EOS
  chmod +x "${sys}/no-cc" "${sys}/no-ar"
  export MAC_SYSROOT=${sys}/root SDKROOT=${sys}/no-sdk
  export CC_aarch64_apple_darwin=${sys}/no-cc AR_aarch64_apple_darwin=${sys}/no-ar
  step mac "${K}/mac" nix develop "${flake}" -c bash "${sys}/check.sh" || code=$?
  if ((code == 0)); then
    echo "mac: ${what} is type-checked for a Mac on Linux: the library, the command, the tests and the benches for aarch64-apple-darwin; nothing linked, no test run" >> "${L}"
  else
    echo "MAC IS RED: ${what} does not type-check for a Mac (aarch64-apple-darwin); what it says first:" >> "${L}"
    grep -E '^error|^ +--> ' "${out}/mac.out" | cut -c1-200 | sed -n '1,12p' >> "${L}"
  fi
  return "${code}"
}
# One half of the tests, built and then run.
half() {
  local name=$1 target=$2 code=0
  shift 2
  step "${name}-build" "${target}" nix develop -c cargo test --locked --no-run "$@" || code=1
  step "${name}" "${target}" nix develop -c cargo test --locked --no-fail-fast "$@" || code=1
  return "${code}"
}
rest() {
  local code=0
  half rest "${K}/rest" --bins --test '*' || code=1
  step doc "${K}/rest" nix develop -c cargo test --locked --no-fail-fast --doc || code=1
  return "${code}"
}
lay "${H}" || {
  end no-commit
  exit 1
}
base=$(git merge-base refs/remotes/origin/main HEAD) || {
  end no-base
  exit 1
}
echo "head ${H} base ${base} tip ${TIP} targets under ${K}" >> "${L}"
# What an earlier run left in the checkout is there for this one.
left_there=$(git status --short)
left_count=$(grep -c . <<< "${left_there}")
{
  echo "the checkout holds ${left_count} files changed or untracked as the run begins"
  cut -c1-120 <<< "${left_there}" | sed -n '1,5p'
  git log -1 --format='signed %G? %ae' HEAD
} >> "${L}" 2>&1
# The quick lints come first and one after another: where one is red
# nothing else is run, so a lint's fault is never said after the tests.
lint=0
step fmt "${K}/lint" nix develop -c cargo fmt --check || lint=1
step counts "${K}/lint" bash nix/counts.sh || lint=1
step tree "${K}/lint" bash nix/tree.sh || lint=1
step rumdl "${K}/lint" nix develop -c rumdl check . || lint=1
if ((lint)); then
  echo "a quick lint is red, so clippy, red-first, the Mac's type-check, the tests and the checks in nix were not run" >> "${L}"
  end 1
  exit 1
fi
bad=0
after_lints "${H}" "${base}" || bad=1
step clippy "${K}/lint" nix develop -c cargo clippy --all-targets -- -D warnings &
cp=$!
step red-first "${K}/rf" nix develop -c bash scripts/red-first.sh "${base}" "${H}" &
rp=$!
mac &
mp=$!
half lib "${K}/lib" --lib &
lp=$!
rest &
op=$!
# Clippy ends first of these and its line stands in the log before the
# tests' lines; the rest run on, so one run says the lint and the tests.
wait "${cp}" || {
  bad=1
  echo "CLIPPY IS RED: mend the lint first; the tests' lines follow" >> "${L}"
}
wait "${rp}" || bad=1
wait "${mp}" || bad=1
wait "${lp}" || bad=1
wait "${op}" || bad=1
# Red-first's word of why a head that says it reverts wasn't read as
# one that only takes main back comes before its last line, and is
# kept here with it: the log is what a writer and a reader are sent.
# It is the line that opens with red-first's own words, whatever a
# shell's hook said of them before it. So are the lines that say a
# name the plain reading alone has, which red-first doesn't judge,
# and a file its reader lost its place in, the first forty of each:
# until the change after 10 December 2026's fifth nothing said a
# test hidden from red-first, and here they are what a writer and a
# reader weigh before a land.
{
  grep -m 1 "^red-first: HEAD isn't read as one that only takes main back" "${out}/red-first.out" |
    cut -c1-400
  grep ' is named by the plain reading alone$' "${out}/red-first.out" |
    cut -c1-300 | sed -n '1,40p'
  grep '^red-first: .* is read here with no place kept in it' "${out}/red-first.out" |
    cut -c1-300 | sed -n '1,40p'
  grep -v '^warning\|Compiling\|Finished\|Running\|^$' "${out}/red-first.out" |
    tail -n 1 | cut -c1-300
  grep -hE ' \.\.\. FAILED$|panicked at' "${out}/lib.out" "${out}/rest.out" "${out}/doc.out" |
    cut -c1-300 | sed -n '1,40p'
} >> "${L}"
# The last step: every test program cargo lists said a result. Cargo
# lists the library, the command and each file under tests/; the doc
# tests are one more.
kinds=$(nix develop -c cargo metadata --no-deps --format-version 1 2>> "${L}")
listed=$(grep -o '"kind":\["\(lib\|bin\|test\)"\]' <<< "${kinds}" | grep -c .)
listed=$((listed + 1))
said=$(cat "${out}/lib.out" "${out}/rest.out" "${out}/doc.out" | grep -c '^test result:')
awk -v said="${said}" -v listed="${listed}" '/^test result:/ { p += $4; f += $6 }
  END { printf "tests: programs %d of %d listed, passed %d, failed %d\n", said, listed, p, f }' \
  "${out}/lib.out" "${out}/rest.out" "${out}/doc.out" >> "${L}"
if [[ ${said} != "${listed}" ]]; then
  echo "COUNT IS RED: ${said} test programs said a result and cargo lists ${listed}" >> "${L}"
  bad=1
fi
[[ -z ${tp} ]] || wait "${tp}" || bad=1
[[ -z ${hp} ]] || wait "${hp}" || bad=1
if [[ -n ${tp} ]]; then
  cannot=$(grep -c 'Cannot build' "${out}/at-tip-${TIP:0:8}.log")
  echo "at the tip: Cannot build said ${cannot} times" >> "${L}"
  record "${TIP}" passed-sum
fi
if [[ -n ${hp} ]]; then
  cannot=$(grep -c 'Cannot build' "${out}/at-head-${H:0:8}.log")
  echo "at the head: Cannot build said ${cannot} times" >> "${L}"
  record "${H}" passed-head-sum
fi
end "${bad}"
[[ ${bad} == 0 ]]
