#!/usr/bin/env bash
# The check that update-to-main reads what a switch stops before waiting
# for someone at the machine: while-here.sh's own test passes, and the
# script and settings a NixOS machine gives it hold what it reads, its
# path filled in with jq's and its test for someone there with the store's,
# its shell parsing, and the settings holding the spared unit, no spared
# slice, the shell handing itself over, no waits and no away mark. It
# ends 1 on the first that doesn't hold, saying which.
#
# Usage: while-here-given.sh TEST READER HERE SCRIPT GIVEN
set -euo pipefail

test=$1 reader=$2 here=$3 script=$4 given=$5

"${BASH}" "${test}" "${reader}" "${here}"
if grep -q '@path@' "${script}" || ! grep -q '^PATH=/nix/store/.*-jq-[^:]*/bin:' "${script}"; then
	echo "the script a machine runs hasn't its path filled in" >&2
	exit 1
fi
if grep -q '@here@' "${script}" || ! grep -q "^UPDATE_TO_MAIN_RUNTIME=\${runtime} asking timeout -k 2 10 /nix/store/.*-update-to-main-someone-is-here$" "${script}"; then
	echo "the script a machine runs hasn't its test for someone there filled in" >&2
	exit 1
fi
"${BASH}" -n "${script}"
jq -e '.spares == ["niri.service"] and .sparesSlices == [] and .handsOver == ["quickshell.service"]
  and .waitsWhile == [] and .away == null' "${given}" >/dev/null || {
	said=$(<"${given}")
	echo "the settings a machine gives it don't hold what it reads: ${said}" >&2
	exit 1
}
