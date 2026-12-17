#!/usr/bin/env bash
# What a check that lints and then runs tests does as it builds, in the
# crate's folder (checks.nix's `lintsThenRuns` says why each step is as
# it is):
#
#   lints-then-runs.sh NAME COUNT WHOSE TESTS...
#
# NAME is the check's, whose program `lints-as-NAME` asks clippy what
# the check asks it; TESTS the test programs as cargo is asked for
# them, COUNT how many they are and WHOSE their name in words. The
# tests are built beside clippy, in a folder of their own, and run once
# clippy has ended. It ends 1 where clippy did not end clean, a test
# failed, the tests did not build or cargo counted other than COUNT
# runs that passed a test, and says which in its last lines, since Nix
# shows of a failed build its last lines alone.
set -euo pipefail

name=$1
count=$2
whose=$3
shift 3

export CARGO_INCREMENTAL=0
say() { echo "${name}: $*"; }

built=${TMPDIR}/tests-built
CARGO_TARGET_DIR=${TMPDIR}/tests CARGO_PROFILE_DEV_DEBUG=0 \
  cargo test "$@" --offline --no-run >"${built}" 2>&1 &
building=$!

found=${TMPDIR}/clippy-found
lints=0
"lints-as-${name}" 2>&1 | tee "${found}" || lints=1

ran=${TMPDIR}/tests-ran
: >"${ran}"
tests=0
if wait "${building}"; then
  cat "${built}"
  CARGO_TARGET_DIR=${TMPDIR}/tests CARGO_PROFILE_DEV_DEBUG=0 \
    cargo test "$@" --offline --no-fail-fast 2>&1 | tee "${ran}" || tests=1
else
  cat "${built}"
  tests=2
fi

if [[ "${lints}" == 1 ]]; then
  grep -E '^(error|warning)' "${found}" | sed -n '1,8p' || true
  say "clippy did not end clean; its first error lines are said again above," \
    "the rest in this build's log"
fi
if [[ "${tests}" == 2 ]]; then
  say "${whose} did not all build, as cargo's lines above say"
elif [[ "${tests}" == 1 ]]; then
  grep -E '^test .* \.\.\. FAILED$' "${ran}" | sed -n '1,8p' || true
  grep -E '^test result: ' "${ran}" || true
  say "the run of ${whose} did not end clean; those that failed, eight at" \
    "most, and each result line cargo said are said again above"
else
  counted=$(grep -Ec '^test result: ok\. [1-9][0-9]* passed; 0 failed' "${ran}" || true)
  if [[ "${counted}" != "${count}" ]]; then
    grep -E '^test result: ' "${ran}" || true
    say "${counted} of cargo's result lines count a test passed, each it said" \
      "being said again above, where ${whose} make ${count}, which" \
      "proves nothing of them"
    tests=1
  fi
fi
if [[ "${lints}" != 0 || "${tests}" != 0 ]]; then
  exit 1
fi
