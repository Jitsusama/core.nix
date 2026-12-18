#!/usr/bin/env bash
# Whether someone is at the machine, as a pi host asks before it
# restarts onto other code (`jitsusama.pi.hostRestartWaitsWhile`): the
# answer away.sh gives a swap's guard, under a name the account's
# profile links, so a host's unit names the link and a change to
# away.sh moves no unit. It is a command of the account's for that
# link alone, and so answers --help as every command does.
#
#   someone-is-at-the-machine.sh AWAY MARK SAYS SECONDS
#
# AWAY is away.sh as the account runs it, which its wrapper says ahead
# of the words a host gives; the rest are away.sh's own.
set -euo pipefail
shopt -s inherit_errexit

away=$1
shift

if (($# >= 1)) && [[ $1 == --help || $1 == -h ]]; then
  cat << 'HELP'
someone-is-at-the-machine says whether someone is.

Usage: someone-is-at-the-machine MARK SAYS SECONDS

A pi host asks it before it restarts onto other code,
and waits while it says someone is. MARK is the file the
shell writes in the account's runtime folder, SAYS the
word it holds once nothing is typed or moved, and
SECONDS how long it must have said it.

Exits:
  0  someone is there, or the mark can't be read as away
  1  the mark has said away for SECONDS
  2  it can't tell, as with no runtime folder
HELP
  exit 0
fi

exec "${away}" "$@"
