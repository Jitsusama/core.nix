#!/bin/sh
# A stand-in for git that ends as it is told, whatever it is asked: it
# says STAND_IN_WORDS on standard error and ends STAND_IN_ENDS. Told
# STAND_IN_HOLDS, it first ends 0 where it is asked whether it holds a
# commit, so what it is asked next is what ends as told. It is kept
# here and not written by the case that runs it (weighed.rs): a file
# written and run at once is refused as busy when another thread of
# the test program forks while it is still open for writing.
if [ -n "${STAND_IN_HOLDS:-}" ] && [ "${1:-}" = rev-parse ]; then
	exit 0
fi
printf '%s\n' "${STAND_IN_WORDS:?}" >&2
exit "${STAND_IN_ENDS:?}"
