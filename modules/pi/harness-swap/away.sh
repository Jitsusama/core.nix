#!/usr/bin/env bash
# Whether a swap of the harness that restarts the pi hosts waits for
# the person to step away, as a `waitsWhile` command of its guard
# (../../pi-packages/src/guard.rs): 0 while it waits, 1 once the mark
# the account's shell writes has said it is away for long enough, and 2
# where it can't tell, which its asker waits on.
#
# A host that restarts starts every session it holds again, the one the
# person types in among them. The shell says away ten minutes after the
# last key or pointer move, in a file of the account's runtime folder,
# and here again at the next one, so the file's time is when it last
# turned. On 18 December the mark turned away and back inside 24
# seconds, so it must have stood. A mark that isn't there, is a link or
# says anything else waits.
#
#   away.sh MARK SAYS SECONDS
#
# MARK is the file's name in XDG_RUNTIME_DIR, SAYS the word it holds
# once nothing is typed or moved, and SECONDS how long it must have
# said it.
set -euo pipefail
shopt -s inherit_errexit

# Only away() answers 1: any other ending but 0, such as a command
# failing under errexit, is made 2.
going=
ended=0
trap 'ended=$?
  if [[ ${ended} != 0 && -z ${going} ]]; then exit 2; fi' EXIT
away() {
  going=1
  exit 1
}
waits() {
  echo "$1" >&2
  exit 0
}

mark=${XDG_RUNTIME_DIR:?the account has no runtime folder}/$1
says=$2
seconds=$3

[[ ! -L ${mark} && -f ${mark} ]] || waits "${mark} is no file the account's shell wrote"
word=$(< "${mark}")
[[ ${word} == "${says}" ]] || waits "the shell's mark says ${word:-nothing}, not ${says}"
written=$(stat -c %Y "${mark}")
now=$(date +%s)
stood=$((now - written))
((stood >= seconds)) || waits "the shell's mark has said ${says} for ${stood} s of ${seconds}"
away
