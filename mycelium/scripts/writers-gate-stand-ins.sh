# shellcheck shell=bash
# The programs that stand in for nix, nix-offload, cargo, rumdl, rustc
# and, where the host has none, flock in the cases of the writers'
# gate, sourced by a suite of them once gate-test-kit.sh has named
# ${work}: each keeps what it was asked and answers as a case orders.
# With them, what each suite does to a case's orders and a repository
# whose main the run can tell an address by.

: "${work:?Source gate-test-kit.sh before writers-gate-stand-ins.sh}"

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
# Where a case orders it the repository's address hands the commit
# over to no one, as where a tip was pushed nowhere the flake names.
if [[ -f ${STUB}/offload-unread && $4 != git+file* ]]; then
  echo "error: unable to download the tree at ${sha}: HTTP error 404"
  exit 1
fi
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
# A repository made at the folder named and entered, its main holding
# twenty commits that change nothing, each under the kit's address:
# as many as the run asks for before it tells which address main
# bears, so a case's own commits are judged by it.
seasoned_at() {
  local nth
  git init -q -b main "$1"
  into "$1"
  for nth in {1..20}; do
    git commit -q --allow-empty -m "main before these cases, ${nth}"
  done
}
