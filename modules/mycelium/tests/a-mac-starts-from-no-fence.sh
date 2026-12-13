#!/usr/bin/env bash
# Passes only where nothing a Mac's node is started from is built reading
# pi-fence or the harness's programs, and what a Linux node is started
# from is built reading both, which shows the reading sees them where
# they are. A Mac starts its node again whenever anything it is started
# from moves, so one read of either anywhere in building it would end a
# Mac's sessions at each change to the harness.
#
# Usage: tests/a-mac-starts-from-no-fence.sh BUILT-READING LINUX MAC
#
# BUILT-READING is tests/built-reading.sh. LINUX and MAC are each one
# word: the derivations and sources that node is started from, a space
# between each.
set -euo pipefail

reading=$1
read -ra linux <<<"$2"
read -ra mac <<<"$3"

fences() {
	bash "$reading" '-pi-(fence|harness-programs)\.drv$' "$@"
}

seen=$(fences "${linux[@]}")
if [[ $seen != *-pi-fence.drv* || $seen != *-pi-harness-programs.drv* ]]; then
	echo "what a Linux node is started from is built reading, of pi-fence and the" \
		"harness's programs: ${seen:-neither}; so this reading can't be seen to see them" >&2
	exit 1
fi
named=$(fences "${mac[@]}")
if [[ -n $named ]]; then
	echo "what a Mac's node is started from is built reading:" >&2
	echo "$named" >&2
	echo "so a change to the harness would start a Mac's node again" >&2
	exit 1
fi
