#!/usr/bin/env bash
# Holds code-health's counts over the tree given at the figures given, each
# MEASURE=FIGURE, having first seen it count a planted tree as planted,
# refuse each count there above its figure, naming it, and pass one at or
# under its figure, saying to lower it. So the check is seen to fail before
# it's trusted to pass, and a lowering change is seen to pass.
set -euo pipefail

tree=$1
shift

# The planted tree: one file whose eight lines repeat in another, a run of
# eight code-health counts as repeated, a third turning one lint off, and a
# VM test of three lines; gone however this ends.
scratch=$(mktemp -d)
trap 'rm -rf "${scratch}"' EXIT
planted=${scratch}/tree
mkdir -p "${planted}/modules/a"
seq 1 8 | sed 's/^/let held_line_/; s/$/ = 1;/' >"${planted}/modules/a/one.rs"
cp "${planted}/modules/a/one.rs" "${planted}/modules/a/two.rs"
printf '%s\n' '#[allow(dead_code)]' 'fn unused() {}' >"${planted}/modules/a/three.rs"
mkdir -p "${planted}/tests/vm"
printf '%s\n' 'machine.wait_for_unit("boot")' 'machine.succeed("true")' 'machine.shutdown()' \
  >"${planted}/tests/vm/boot-vm-test.py"

# Runs held on the planted tree with `figure`, requiring it exit `wanted`
# and say `expected`, or nothing when that's empty; what it said is shown
# only when it didn't.
holds() {
  local figure=$1 wanted=$2 expected=$3 said status=0
  said=$(code-health held "${planted}" "${figure}" 2>&1) || status=$?
  if [[ ${status} -ne ${wanted} || (-z ${expected} && -n ${said}) ||
    ${said} != *"${expected}"* ]]; then
    printf '%s\n' "${said}" >&2
    echo "code-health held ${figure} on a planted tree exited ${status}, not ${wanted}" \
      "saying: ${expected}" >&2
    exit 1
  fi
}

holds duplicated-lines=7 77 "duplicated-lines: 8 now, held at 7."
holds duplicated-lines=8 0 ""
holds duplicated-lines=9 0 "duplicated-lines: 8 now, under its held 9. Lower the figure to 8"
holds suppressions=0 77 "suppressions: 1 now, held at 0."
holds suppressions=1 0 ""
holds vm-test-lines=2 77 "vm-test-lines: 3 now, held at 2."
holds vm-test-lines=3 0 ""
holds quarantined-tests=3 0 "quarantined-tests: 0 now, under its held 3. Lower the figure to 0"

code-health held "${tree}" "$@"
