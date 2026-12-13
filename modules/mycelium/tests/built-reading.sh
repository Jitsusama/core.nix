#!/usr/bin/env bash
# Says each derivation, among everything building the ones given reads,
# whose name matches a pattern, one on a line, or nothing where none
# does. A derivation is read as the file it is: each names the
# derivations its build reads, and those theirs, down to the ones that
# read none, so nothing is built to tell. The files must be there to
# read, as they are for a build handed the first ones as its sources.
#
# Usage: tests/built-reading.sh PATTERN DERIVATION...
#
# The pattern is grep's extended kind. A word given that isn't a
# derivation's file is passed over, as it names nothing built.
set -euo pipefail

pattern=$1
shift
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

: >"$work/seen"
: >"$work/fresh"
for given in "$@"; do
	case $given in
	*.drv) echo "$given" >>"$work/fresh" ;;
	*) ;;
	esac
done
sort -u -o "$work/fresh" "$work/fresh"
while [[ -s $work/fresh ]]; do
	sort -u -o "$work/seen" "$work/seen" "$work/fresh"
	: >"$work/named"
	while IFS= read -r derivation; do
		if [[ ! -r $derivation ]]; then
			echo "built-reading: $derivation isn't here to read, so what it reads can't be told" >&2
			exit 2
		fi
		# A derivation that reads none names none, which grep ends 1 for.
		grep -oh '/nix/store/[0-9a-z]\{32\}-[^"]*\.drv' "$derivation" >>"$work/named" ||
			[[ $? -eq 1 ]]
	done <"$work/fresh"
	sort -u "$work/named" | comm -23 - "$work/seen" >"$work/next"
	mv "$work/next" "$work/fresh"
done
grep -E -- "$pattern" "$work/seen" || [[ $? -eq 1 ]]
