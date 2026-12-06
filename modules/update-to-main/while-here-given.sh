#!/usr/bin/env bash
# The check that update-to-main reads what a switch stops before waiting
# for someone at the machine: while-here.sh's own test passes, and the
# script and settings a NixOS machine gives it hold what it reads, its
# path filled in with jq's and its test for someone there with the store's,
# its shell parsing, and the settings holding the spared unit, no spared
# slice, the shell handing itself over, no waits and away null, and a
# machine's that sets away holding its mark, word and seconds as a plain
# whole number, the shape the script reads. It ends 1 on the first that
# doesn't hold, saying which.
#
# Usage: while-here-given.sh TEST READER HERE SCRIPT GIVEN GIVEN-AWAY
set -euo pipefail

test=$1 reader=$2 here=$3 script=$4 given=$5 given_away=$6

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
  and .waitsWhile == [] and has("away") and .away == null' "${given}" >/dev/null || {
	said=$(<"${given}")
	echo "the settings a machine gives it don't hold what it reads: ${said}" >&2
	exit 1
}
# Seconds as Nix writes them: a plain whole number, as the script reads.
jq -e '.away == {"mark": "quickshell-away", "says": "away", "seconds": 600}
  and (.away.seconds | tostring | test("^[1-9][0-9]{0,8}$"))' "${given_away}" >/dev/null || {
	said=$(<"${given_away}")
	echo "the settings a machine setting away gives it don't hold its mark, word and seconds: ${said}" >&2
	exit 1
}
