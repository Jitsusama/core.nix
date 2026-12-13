#!/usr/bin/env bash
# The writers' gate's cases of what a head's red-first reads ahead of
# a build: a head whose red-first has the word `--pins` is asked it
# first, of its base and itself; a no ends the run there, red, with
# red-first's words in the log and nothing built; a yes lets every
# step run as it would; and a head whose red-first lacks the word is
# asked nothing. The rest of the gate's cases are in
# writers-gate-test.sh, which is long.
#
#   writers-gate-pins-test.sh RUN
set -euo pipefail

usage="writers-gate-pins-test.sh RUN"
gate=$(realpath "${1:?Name the run: ${usage}}")
# Nothing a shell names to red-first or to the gate reaches a case.
unset RED_FIRST_MAIN RED_FIRST_CARGO WRITERS_GATE_FROM WRITERS_GATE_QUIET
here=$(dirname "${BASH_SOURCE[0]}")
# shellcheck source=scripts/gate-test-kit.sh
source "${here}/gate-test-kit.sh"
# shellcheck source=scripts/writers-gate-stand-ins.sh
source "${here}/writers-gate-stand-ins.sh"

# The repository: a main whose red-first has the whole run's word
# alone and judges nothing, a head cut on it that changes the
# library, and a head on that one whose red-first has the word too.
# Asked it, that one keeps what it was asked, says what a case
# ordered and ends as the case ordered.
seasoned_at "${work}/origin"
mkdir -p scripts src tests
judges='echo "0 red first, 0 pins that passed before. Named by the plain reading alone: 0."'
echo "${judges}" > scripts/red-first.sh
printf '%s\n' '[package]' 'name = "fixture"' > Cargo.toml
echo 'pub fn lent() {}' > src/lib.rs
echo '#[test] fn holds() {}' > tests/held.rs
git add scripts src tests Cargo.toml
main=$(commit "a main")
git checkout -q -b unworded "${main}"
echo 'pub fn more() {}' >> src/lib.rs
git add src
unworded=$(commit "a head whose red-first lacks the word")
git checkout -q -b worded "${unworded}"
cat > scripts/red-first.sh << 'ASKED'
# red-first.sh BASE HEAD | red-first.sh --pins BASE HEAD
if [[ ${1-} == --pins ]]; then
  echo "$*" > "${STUB}/pins-asked"
  [[ ! -f ${STUB}/pins ]] || cat "${STUB}/pins"
  [[ ! -f ${STUB}/rc-pins ]] || exit "$(< "${STUB}/rc-pins")"
  exit 0
fi
ASKED
echo "${judges}" >> scripts/red-first.sh
git add scripts
worded=$(commit "a head whose red-first has the word")
git checkout -q main

# Whether the gate, run of the head named under the orders a case
# laid, ended `meant` by its end and its rc file alike, its steps
# being `stepped`, which opens `pins first:` where that step ended
# before every other, and asked red-first's word as `asked` says,
# nothing where it says nothing. `log` is its log.
log=
gated() {
  local head=$1 meant=$2 stepped=$3 asked=$4 why=$5 code=0 steps first="" was=nothing
  rm -rf "${work}/run" "${work}/out"
  git clone -q "${work}/origin" "${work}/run" 2> /dev/null
  git -C "${work}/run" checkout -q --detach
  cd "${work}/run"
  CARGO_TARGET_DIR="${work}/target" WRITERS_GATE_OUT="${work}/out" bash "${gate}" "${head}" \
    > "${work}/said" 2>&1 || code=$?
  cd "${work}"
  log=$(< "${work}/out/gate-${head:0:8}.log")
  steps=$(grep -o '^[a-z-]*-rc=[0-9]*' <<< "${log}") || steps=
  [[ ${steps} != pins-* ]] || first="pins first: "
  steps=${first}$(LC_ALL=C sort <<< "${steps}" | tr '\n' ' ')
  [[ ! -f ${STUB}/pins-asked ]] || was=$(< "${STUB}/pins-asked")
  if [[ "${code} $(< "${work}/out/rc")" != "${meant} rc=${meant}" || ${steps} != "${stepped}" ||
    ${was} != "${asked:-nothing}" ]]; then
    echo "FAIL ${why}: it ended ${code}, its steps ${steps}, red-first was asked ${was}," \
      "and its log: ${log}" >&2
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
built="doc-rc=0 lib-build-rc=0 lib-rc=0 red-first-rc=0 rest-build-rc=0 rest-rc=0 "
red="AHEAD IS RED: red-first, asked what it reads ahead of a build, ended in the words above,"
red+=" as its whole run would: no code was built. Mend what they say, then run this again."

# A head whose red-first lacks the word.
orders
gated "${unworded}" 0 "${built}" "" "a head whose red-first lacks the word is asked nothing ahead"

# One whose red-first has it, and says nothing would be refused.
orders
echo "Nothing this reads ahead of a build sets a pin of BASE..HEAD aside." > "${STUB}/pins"
gated "${worded}" 0 "pins first: ${built/lib-rc=0 /lib-rc=0 pins-rc=0 }" \
  "--pins ${main} ${worded}" \
  "a head whose red-first has the word is asked it first, of its base and itself, and then built"
logged lacks "${red}" "and a yes lays no red in the log"

# One that says what its whole run would refuse: its words reach the
# log, less a shell's warnings and empty lines, and no cargo is asked.
orders
echo 1 > "${STUB}/rc-pins"
printf '%s\n' "warning: a shell's hook said this" "" \
  "red-first: 0123abcd says it pins, but touches src/other.rs" "No code was built." > "${STUB}/pins"
gated "${worded}" 1 "pins first: pins-rc=1 " "--pins ${main} ${worded}" \
  "a head red-first would refuse ahead of a build is red, and no other step runs"
logged holds "red-first: 0123abcd says it pins, but touches src/other.rs" \
  "the words that refuse it are kept"
logged holds "No code was built." "to their last line"
logged lacks "warning: a shell's hook said this" "a shell's warning is not"
logged holds "${red}" "and the line that ends the run says no code was built and what to do"
if [[ -e ${STUB}/cargo ]]; then
  echo "FAIL a run ended ahead of a build asks cargo nothing: $(< "${STUB}/cargo")" >&2
  failed=1
fi

# An end of red-first's that is no 1, and words longer than the log
# keeps: the first forty lines.
orders
echo 2 > "${STUB}/rc-pins"
for nth in {1..45}; do
  echo "line ${nth} of what red-first said"
done > "${STUB}/pins"
gated "${worded}" 1 "pins first: pins-rc=2 " "--pins ${main} ${worded}" \
  "any end of red-first's ahead of a build that is no yes ends the run red"
logged holds "line 40 of what red-first said" "forty lines of its words are kept"
logged lacks "line 41 of what red-first said" "and no more"
finish
