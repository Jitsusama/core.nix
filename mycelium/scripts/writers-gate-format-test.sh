#!/usr/bin/env bash
# The writers' gate's cases of what it asks of Rust's layout ahead of
# a build: a head that moves Rust in the crate, and whose tree holds
# scripts/rust-is-formatted.sh, has that script run before anything
# is built, once red-first has said what it reads ahead; a no ends
# the run there, red, with each place rustfmt named in the log, the
# way to mend it, and nothing built; a yes lets every step run as it
# would; a head that moves no Rust in the crate is not asked, and the
# log says so; a head whose tree lacks the script is asked nothing;
# a git that can't say which Rust a head moves is no word that it
# moves none; and where the gate names a shell, the call its red
# line says enters that shell. The rest of the gate's cases are in
# writers-gate-test.sh, which is long.
#
#   writers-gate-format-test.sh RUN
set -euo pipefail

usage="writers-gate-format-test.sh RUN"
gate=$(realpath "${1:?Name the run: ${usage}}")
# Nothing a shell names to red-first or to the gate reaches a case.
unset RED_FIRST_MAIN RED_FIRST_CARGO WRITERS_GATE_FROM WRITERS_GATE_QUIET
here=$(dirname "${BASH_SOURCE[0]}")
# shellcheck source=scripts/gate-test-kit.sh
source "${here}/gate-test-kit.sh"
# shellcheck source=scripts/writers-gate-stand-ins.sh
source "${here}/writers-gate-stand-ins.sh"

# The repository: a main whose red-first judges nothing; a head cut
# on it that changes the library and holds no script; one on that
# whose tree holds the script, a stand-in that keeps each time it is
# run, says what a case ordered and ends as the case ordered; one on
# that whose red-first refuses ahead of a build; one cut on main that
# holds the script and changes no Rust; and, where the crate lies
# under a folder, one on that last which lays Rust beside the crate.
seasoned_at "${work}/origin"
mkdir -p scripts src tests
judges='echo "0 red first, 0 pins that passed before. Named by the plain reading alone: 0."'
echo "${judges}" > scripts/red-first.sh
printf '%s\n' '[package]' 'name = "fixture"' > Cargo.toml
echo 'pub fn lent() {}' > src/lib.rs
echo '#[test] fn holds() {}' > tests/held.rs
git add scripts src tests Cargo.toml
main=$(commit "a main")
git checkout -q -b scriptless "${main}"
echo 'pub fn more() {}' >> src/lib.rs
git add src
scriptless=$(commit "a head that moves Rust and holds no script")
git checkout -q -b scripted "${scriptless}"
cat > scripts/rust-is-formatted.sh << 'ASKED'
echo run >> "${STUB}/format-run"
[[ ! -f ${STUB}/format ]] || cat "${STUB}/format"
[[ ! -f ${STUB}/rc-format ]] || exit "$(< "${STUB}/rc-format")"
ASKED
git add scripts
scripted=$(commit "a head that moves Rust and holds the script")
git checkout -q -b pinned "${scripted}"
cat > scripts/red-first.sh << 'REFUSES'
# red-first.sh BASE HEAD | red-first.sh --pins BASE HEAD
[[ ${1-} != --pins ]] || exit 1
REFUSES
echo "${judges}" >> scripts/red-first.sh
git add scripts
pinned=$(commit "a head red-first refuses ahead of a build")
git checkout -q -b unmoved "${main}"
git checkout -q scripted -- scripts/rust-is-formatted.sh
unmoved=$(commit "a head that holds the script and moves no Rust")
beside=
if [[ -n ${crate_under} ]]; then
  git checkout -q -b beside "${unmoved}"
  top=$(git rev-parse --show-toplevel)
  echo 'pub fn  other() {}' > "${top}/other.rs"
  git add "${top}/other.rs"
  beside=$(commit "a head that lays Rust beside the crate alone")
fi
git checkout -q main

# The run of the head named with the orders a case laid before it:
# `code` is how it ended, `log` its log, `steps` each step's end in
# it, `ended` what its rc file says and `runs` how many times the
# head's script was run.
runs=0
ran() {
  local head=$1
  rm -rf "${work}/run" "${work}/out"
  git clone -q "${work}/origin" "${work}/run" 2> /dev/null
  git -C "${work}/run" checkout -q --detach
  code=0
  cd "${work}/run"
  CARGO_TARGET_DIR="${work}/target" WRITERS_GATE_OUT="${work}/out" bash "${gate}" "${head}" \
    > "${work}/said" 2>&1 || code=$?
  cd "${work}"
  log=$(< "${work}/out/gate-${head:0:8}.log")
  steps=$(grep -o '^[a-z-]*-rc=[0-9]*' <<< "${log}" | LC_ALL=C sort | tr '\n' ' ') || steps=
  ended="no rc file"
  [[ ! -f ${work}/out/rc ]] || ended=$(< "${work}/out/rc")
  runs=0
  [[ ! -f ${STUB}/format-run ]] || runs=$(grep -c . "${STUB}/format-run")
}
# Whether the head's script was run as many times as meant.
run_times() {
  local meant=$1 why=$2
  if [[ ${runs} != "${meant}" ]]; then
    echo "FAIL ${why}: the head's script was run ${runs} times, and its log: ${log}" >&2
    failed=1
  fi
}
built="doc-rc=0 lib-build-rc=0 lib-rc=0 red-first-rc=0 rest-build-rc=0 rest-rc=0 "
asked=${built/doc-rc=0 /doc-rc=0 format-rc=0 }
unasked="format: not asked: the head moves no Rust in the crate"
# The copy of the gate a case runs names no shell, so neither does the
# call its red line says.
red="FORMAT IS RED: each place above is one rustfmt would lay out otherwise, or a file it"
red+=" couldn't read, so no code was built. Mend by hand a file it couldn't read, then in"
red+=" the crate's folder run \`nix develop -c bash scripts/rust-is-formatted.sh --lay\`,"
red+=" commit, and run this again."

# A head that moves Rust and whose tree lacks the script.
orders
ran "${scriptless}"
ends 0 "${built}" "a head whose tree lacks the script is built with no layout asked"
logged lacks "${unasked}" "and the log doesn't say it moves no Rust"

# One whose tree holds it, laid out as rustfmt lays it.
orders
ran "${scripted}"
ends 0 "${asked}" "a head that moves Rust in the crate has its layout asked, and is then built"
run_times 1 "the head's own script is what asks, once"
logged lacks "${red}" "and a yes lays no red in the log"
logged lacks "${unasked}" "nor says it wasn't asked"

# One rustfmt would lay out otherwise: each place it names reaches
# the log, the lines it would change don't, and no cargo is asked.
orders
echo 1 > "${STUB}/rc-format"
printf '%s\n' "Diff in /a/tree/src/lib.rs:2:" " pub fn lent() {}" "-pub fn  more() {}" \
  "+pub fn more() {}" "Diff in /a/tree/tests/held.rs:1:" > "${STUB}/format"
ran "${scripted}"
ends 1 "format-rc=1 " "a head rustfmt would lay out otherwise is red, and no other step runs"
logged holds "Diff in /a/tree/src/lib.rs:2:" "the first place rustfmt names is kept"
logged holds "Diff in /a/tree/tests/held.rs:1:" "and the last"
logged lacks "-pub fn  more() {}" "a line it would change is not"
logged holds "${red}" "and the line that ends the run says no code was built and what to do"
if [[ -e ${STUB}/cargo ]]; then
  echo "FAIL a run ended by a head's layout asks cargo nothing: $(< "${STUB}/cargo")" >&2
  failed=1
fi

# An end of the script's that is no 1, a file rustfmt couldn't read,
# and more places than the log keeps: the first forty lines.
orders
echo 2 > "${STUB}/rc-format"
{
  echo "error: expected one of \`!\` or \`::\`, found \`fn\`"
  echo " --> /a/tree/tests/held.rs:1:19"
  echo "1 | pub fn broken( {}"
  for nth in {1..45}; do
    echo "Diff in /a/tree/src/lib.rs:${nth}:"
  done
} > "${STUB}/format"
ran "${scripted}"
ends 1 "format-rc=2 " "any end of the script's that is no yes ends the run red"
logged holds "error: expected one of \`!\` or \`::\`, found \`fn\`" \
  "what rustfmt couldn't read is kept"
logged holds " --> /a/tree/tests/held.rs:1:19" "and where in it"
logged lacks "1 | pub fn broken( {}" "the line it shows of the file is not"
logged holds "Diff in /a/tree/src/lib.rs:38:" "with the places it names, forty lines in all"
logged lacks "Diff in /a/tree/src/lib.rs:39:" "and no more"

# One red-first refuses ahead of a build: its layout is never asked.
orders
ran "${pinned}"
ends 1 "pins-rc=1 " "a head red-first refuses ahead of a build ends there"
run_times 0 "and its layout is not asked"

# A head that holds the script and moves no Rust.
orders
ran "${unmoved}"
ends 0 "${built}" "a head that moves no Rust in the crate is built with no layout asked"
run_times 0 "its script is not run"
logged holds "${unasked}" "and the log says it wasn't asked, and why"

# Rust laid beside the crate alone, where the crate lies under a
# folder, is no Rust of the crate's.
if [[ -n ${beside} ]]; then
  orders
  ran "${beside}"
  ends 0 "${built}" "a head that moves Rust beside the crate alone is built with no layout asked"
  run_times 0 "its script is not run"
  logged holds "${unasked}" "and the log says it wasn't asked"
fi

# A git that can't say which Rust the head moves: the layout is
# asked, of a head that moves none too, and what git said is kept.
real_git=$(command -v git)
printf '#!%s\n' "${BASH}" > "${work}/bin/git"
cat >> "${work}/bin/git" << EOF
if [[ " \$* " == *" diff --name-only "*" -- *.rs "* ]]; then
  echo "fatal: no stand-in says which Rust moved" >&2
  exit 128
fi
exec "${real_git}" "\$@"
EOF
chmod +x "${work}/bin/git"
orders
ran "${unmoved}"
rm "${work}/bin/git"
ends 0 "${asked}" "a head git can't name the moved Rust of has its layout asked, then is built"
run_times 1 "its script is run"
logged lacks "${unasked}" "the log doesn't say the head moves no Rust"
logged holds "git said: fatal: no stand-in says which Rust moved" \
  "and it keeps what git said, as git's"
[[ ${log%%$'\n'format-rc=*} == *$'\n'"git said: fatal: no stand-in says which Rust moved"* ]] || {
  echo "FAIL what git said stands above the end of the step that came after it: ${log}" >&2
  failed=1
}

# A git that says a word as it names the Rust moved and names none,
# and an uptime that says one that reads as a run's end: no step
# comes ahead of the three laid side by side, so git's word is said
# once, ahead of them, and uptime's is said as uptime's.
printf '#!%s\n' "${BASH}" > "${work}/bin/git"
cat >> "${work}/bin/git" << EOF
[[ " \$* " != *" diff --name-only "*" -- *.rs "* ]] || echo "warning: a word of git" >&2
exec "${real_git}" "\$@"
EOF
printf '#!%s\necho rc=7 >&2\n' "${BASH}" > "${work}/bin/uptime"
chmod +x "${work}/bin/git" "${work}/bin/uptime"
orders
ran "${unmoved}"
rm "${work}/bin/git" "${work}/bin/uptime"
ends 0 "${built}" "a head whose git and uptime say a word is built as another"
said=$'\n'"git said: warning: a word of git"$'\n'
[[ ${log%%$'\n'"the tests run at the head "*}$'\n' == *"${said}"* &&
  ${log#*"${said}"} != *"${said:1}"* ]] || {
  echo "FAIL a word git said ahead of the steps laid at once is said once, above them: ${log}" >&2
  failed=1
}
logged holds "uptime said: rc=7" "a word uptime said is said as uptime's"
logged lacks "rc=7" "and in no line of its own"

# A gate whose word names its dev shell, as a repository's own does:
# the call its red line says enters that shell.
unnamed=${gate}
gate=${work}/gate-shell-named
sed "s|^shell=\$|shell='named'|" "${unnamed}" > "${gate}"
orders
echo 1 > "${STUB}/rc-format"
ran "${scripted}"
gate=${unnamed}
ends 1 "format-rc=1 " "a gate that names its dev shell ends a head's layout red as another"
logged holds "${red/nix develop -c/nix develop .#named -c}" \
  "and the call its red line says enters the shell it names"
finish
