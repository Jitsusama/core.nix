#!/bin/sh
# A stand-in for `mycelium`, for a test of the hypha tool asking its
# node for an act: it keeps the words it was asked with and the one
# line it was fed, beside itself, and answers what the files beside it
# say: `out` on stdout, `err` on stderr, and `code` as how it ends.
# It uses nothing but the shell's own words, since the test's search
# path holds this program alone.
here="${0%/*}"
IFS= read -r fed
printf '%s\n' "$*" >>"$here/words"
printf '%s\n' "$fed" >>"$here/fed"
if [ -s "$here/out" ]; then
	IFS= read -r out <"$here/out"
	printf '%s\n' "$out"
fi
if [ -s "$here/err" ]; then
	IFS= read -r err <"$here/err"
	printf '%s\n' "$err" >&2
fi
IFS= read -r code <"$here/code"
exit "$code"
