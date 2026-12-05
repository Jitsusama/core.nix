#!/usr/bin/env bash
# The check that update-to-main reads what a switch stops before waiting
# for someone at the machine: while-here.sh's own test passes, and the
# script and settings a NixOS machine gives it hold what it reads, its
# path filled in with jq's, its shell parsing, and the settings holding
# the spared unit, no spared slice and no waits. It ends 1 on the first
# that doesn't hold, saying which.
#
# Usage: while-here-given.sh TEST READER SCRIPT GIVEN
set -euo pipefail

test=$1 reader=$2 script=$3 given=$4

"${BASH}" "${test}" "${reader}"
if grep -q '@path@' "${script}" || ! grep -q '^PATH=/nix/store/.*-jq-[^:]*/bin:' "${script}"; then
	echo "the script a machine runs hasn't its path filled in" >&2
	exit 1
fi
"${BASH}" -n "${script}"
jq -e '.spares == ["niri.service"] and .sparesSlices == [] and .waitsWhile == []' "${given}" >/dev/null || {
	said=$(<"${given}")
	echo "the settings a machine gives it don't hold what it reads: ${said}" >&2
	exit 1
}
