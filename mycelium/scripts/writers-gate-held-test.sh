#!/usr/bin/env bash
# The writers' gate's cases of the held count, asked ahead of all
# that is built: a head under its figures, alone and merged with
# main, goes on; one over on the merged tree, or over only alone,
# ends the run there, red, with the program's words in the log and
# nothing built; and whatever keeps the count from being taken is
# said in one line and the run goes on. A main that holds no such
# part judges nothing. The rest of the gate's cases are in
# writers-gate-test.sh, which is long.
#
#   writers-gate-held-test.sh RUN
set -euo pipefail

usage="writers-gate-held-test.sh RUN"
gate=$(realpath "${1:?Name the run: ${usage}}")
# Nothing a shell names to red-first or to the gate reaches a case.
unset RED_FIRST_MAIN RED_FIRST_CARGO WRITERS_GATE_FROM WRITERS_GATE_QUIET
# shellcheck source=scripts/gate-test-kit.sh
source "$(dirname "${BASH_SOURCE[0]}")/gate-test-kit.sh"
# shellcheck source=scripts/writers-gate-stand-ins.sh
source "$(dirname "${BASH_SOURCE[0]}")/writers-gate-stand-ins.sh"

# A nix that also answers what the count asks of a tree's own file
# of figures: the file's words as they lie, or an end a case orders.
# What it was asked is kept. Anything else is the stand-ins' nix.
mv "${work}/bin/nix" "${work}/bin/nix-else"
printf '#!%s\n' "${BASH}" > "${work}/bin/nix"
cat >> "${work}/bin/nix" << 'NIX'
if [[ ${1-} == eval ]]; then
  echo "$*" >> "${STUB}/figures-asked"
  [[ ! -f ${STUB}/rc-figures ]] || exit "$(< "${STUB}/rc-figures")"
  while (($#)) && [[ $1 != --file ]]; do
    shift
  done
  cat "$2"
  exit 0
fi
exec "${0}-else" "$@"
NIX
chmod +x "${work}/bin/nix"

# The repository: a main that holds the count's own code, a lock and
# the figure its tree is held at, a line that says how many lines
# `counted` may hold; and the program, which keeps what it was asked,
# says each count and ends 77 where the tree's holds more.
seasoned_at "${work}/origin"
top=$(git rev-parse --show-toplevel)
mkdir -p scripts src tests "${top}/modules/code-health" "${top}/tests/rules"
judges='echo "0 red first, 0 pins that passed before. Named by the plain reading alone: 0."'
echo "${judges}" > scripts/red-first.sh
printf '%s\n' '[package]' 'name = "fixture"' > Cargo.toml
echo 'pub fn lent() {}' > src/lib.rs
echo '#[test] fn holds() {}' > tests/held.rs
echo 'fn main() {}' > "${top}/modules/code-health/main.rs"
echo 'a lock' > "${top}/flake.lock"
echo 'lines=2' > "${top}/tests/rules/held-counts.nix"
printf '%s\n' one two > "${top}/counted"
git add scripts src tests Cargo.toml "${top}/modules" "${top}/flake.lock" \
  "${top}/tests/rules" "${top}/counted"
main=$(commit "a main that holds the count")
code=$(git rev-parse "${main}:modules/code-health")
lock=$(git rev-parse "${main}:flake.lock")
kept=${work}/state/writers-gate/code-health-${code:0:12}-${lock:0:12}
program() {
  mkdir -p "${kept}/bin"
  printf '#!%s\n' "${BASH}" > "${kept}/bin/code-health"
  cat >> "${kept}/bin/code-health" << 'PROGRAM'
echo "$1 ${*:3}" >> "${STUB}/counted"
lines=$(grep -c '' "$2/counted")
echo "lines is ${lines}, held at ${3#lines=}"
((lines <= ${3#lines=})) || exit 77
PROGRAM
  chmod +x "${kept}/bin/code-health"
}
# The heads, each cut on that main: one that adds nothing counted,
# one that adds a line, one that moves the count's own code, and one
# that changes the line main will change.
git checkout -q -b under "${main}"
echo 'pub fn more() {}' >> src/lib.rs
git add src
under=$(commit "a head under its figure")
git checkout -q -b over "${main}"
echo three >> "${top}/counted"
git add "${top}/counted"
over=$(commit "a head over its figure")
git checkout -q -b own "${main}"
echo 'fn more() {}' >> "${top}/modules/code-health/main.rs"
git add "${top}/modules"
own=$(commit "a head that moves the count's own code")
git checkout -q -b apart "${main}"
echo 'a lock of the head' > "${top}/flake.lock"
git add "${top}/flake.lock"
apart=$(commit "a head that changes what main will")
git checkout -q main

# Whether the gate, run of the head named under the orders a case
# laid, ended `meant` by its end and its rc file alike, its steps
# being `stepped`. `log` is its log.
gated() {
  local head=$1 meant=$2 stepped=$3 why=$4 code=0 steps
  rm -rf "${work}/run" "${work}/out"
  git clone -q "${work}/origin" "${work}/run" 2> /dev/null
  git -C "${work}/run" checkout -q --detach
  cd "${work}/run"
  XDG_STATE_HOME="${work}/state" CARGO_TARGET_DIR="${work}/target" \
    WRITERS_GATE_OUT="${work}/out" bash "${gate}" "${head}" > "${work}/said" 2>&1 || code=$?
  cd "${work}"
  log=$(< "${work}/out/gate-${head:0:8}.log")
  steps=$(grep -o '^[a-z-]*-rc=[0-9]*' <<< "${log}") || steps=
  [[ -z ${steps} ]] || steps=$(LC_ALL=C sort <<< "${steps}" | tr '\n' ' ')
  if [[ "${code} $(< "${work}/out/rc")" != "${meant} rc=${meant}" ||
    ${steps} != "${stepped}" ]]; then
    echo "FAIL ${why}: it ended ${code}, its steps ${steps}, and its log: ${log}" >&2
    failed=1
  fi
}
# Whether a line of the log opens as named, or none does.
opens() {
  local holds=$1 with=$2 why=$3 has=lacks
  [[ $'\n'"${log}" != *$'\n'"${with}"* ]] || has=holds
  if [[ ${has} != "${holds}" ]]; then
    echo "FAIL ${why}: the log ${has} a line that opens «${with}»: ${log}" >&2
    failed=1
  fi
}
# Whether the program was asked as named, a line an asking, or not
# at all where nothing is named.
asked() {
  local meant=$1 why=$2 was=
  [[ ! -f ${STUB}/counted ]] || was=$(< "${STUB}/counted")
  if [[ ${was} != "${meant}" ]]; then
    echo "FAIL ${why}: the program was asked «${was}»" >&2
    failed=1
  fi
}
built="doc-rc=0 lib-build-rc=0 lib-rc=0 red-first-rc=0 rest-build-rc=0 rest-rc=0 "
went="held: the head alone ended"

# No program stands: said in one line with the command that makes
# it, and the run goes on.
orders
gated "${under}" 0 "${built}" "a head is built where no program stands to count it"
opens holds "held: not asked: no program stands at ${kept}. In a checkout of main ${main:0:12}:" \
  "the line says where none stands and at which main"
opens lacks "${went}" "and nothing was counted"

# A head under its figure, alone and merged: both trees are counted,
# each by its own figure, and every step runs.
program
orders
gated "${under}" 0 "${built}" "a head under its figures is built"
asked $'held lines=2\nheld lines=2' "each tree is counted against its own figure"
opens holds "${went} 0, and merged with origin's main ${main:0:12}, as tree " \
  "the log says how each tree ended"
opens lacks "HELD IS RED" "and a head under lays no red"

# A head over on the merged tree: red, the program's words kept, and
# no cargo asked.
orders
gated "${over}" 1 "" "a head over its figure merged with main is red ahead of a build"
opens holds "lines is 3, held at 2" "the program's words reach the log"
opens holds "HELD IS RED: a count of ${over:0:12} merged with origin's main is above" \
  "the line that ends the run says which tree is over"
if [[ -e ${STUB}/cargo ]]; then
  echo "FAIL a run ended on a held count asks cargo nothing: $(< "${STUB}/cargo")" >&2
  failed=1
fi

# A head that moves the count's own code is left to the check.
orders
gated "${own}" 0 "${built}" "a head that moves the count's own code is built"
opens holds "held: not asked: the head moves the count's own code" "and the log says why"
asked "" "and the program is asked nothing"

# A tree whose figures can't be read is not judged, and the run goes on.
orders
echo 1 > "${STUB}/rc-figures"
gated "${over}" 0 "${built}" "a head whose figures can't be read is built"
opens holds "held: not judged: a tree couldn't be counted, as " "and the log says so"

# Main raises the figure and changes its lock: the program kept for
# the main before is one built of another main, and is not asked.
# The commit is made by hand, since one `commit` makes adds a line
# where each head's own did, and no head would merge clean with it.
into "${work}/origin"
echo 'lines=3' > "${top}/tests/rules/held-counts.nix"
echo 'a lock of main' > "${top}/flake.lock"
git add "${top}/tests/rules" "${top}/flake.lock"
git commit -q -m "a main that raises the figure"
raised=$(git rev-parse HEAD)
orders
gated "${over}" 0 "${built}" "a head is built where the program kept is another main's"
opens holds "held: not asked: no program stands at " "and the log says none stands"
asked "" "and the program of the main before is asked nothing"

# With that main's program: the head over alone is under merged with
# main, and is red until it takes main in.
lock=$(git -C "${work}/origin" rev-parse "${raised}:flake.lock")
kept=${work}/state/writers-gate/code-health-${code:0:12}-${lock:0:12}
program
orders
gated "${over}" 1 "" "a head over its figure alone is red though merged it is under"
asked $'held lines=2\nheld lines=3' "the merged tree is counted against main's figure"
opens holds "HELD IS RED: a count of ${over:0:12} alone is above" \
  "the line that ends the run says the head alone is over"

# A head that doesn't merge clean with main is left to the check.
orders
gated "${apart}" 0 "${built}" "a head that doesn't merge clean with main is built"
opens holds "held: not asked: the head doesn't merge clean with origin's main" \
  "and the log says why"

# A main that holds nothing of the count asks nothing of a head.
into "${work}/origin"
git rm -q -r "${top}/modules" "${top}/flake.lock"
commit "a main that holds no code of the count" > /dev/null
orders
gated "${under}" 0 "${built}" "a head is built where main holds no code of the count"
opens holds "held: not asked: origin's main holds no modules/code-health or no flake.lock" \
  "and the log says so"

# A main that holds no such part judges nothing: nothing is run.
into "${work}/origin"
git rm -q scripts/writers-gate-held.sh
commit "a main that holds no held count" > /dev/null
orders
gated "${under}" 1 "" "a main that holds no held count judges nothing"
opens holds "HELD IS RED: git could not read the held count under origin's main" \
  "and the run ends in a line that says which part"
finish
