#!/usr/bin/env bash
# What stands in for pi in the cases of an older holder under this
# tree's node (older-holder-test.sh), on the path of the account a
# worker machine's sessions run as. It does the one thing of a
# session's that crosses from a node to a holder of another build: as
# a session following a harness laid since it began, once the case
# says one was laid, it asks its node, through the worker socket, to
# name this hold's next start as itself reopened, at once, and quits
# as parked where the node named it. A session the node refuses stays
# on the code it runs, so this stays up.
#
# It keeps, under its account's home, what the cases read: each start
# as the account it ran as and the words it was given, each quoted,
# so that words split or joined on their way read as they came, and
# what its node answered the naming.
set -euo pipefail

kept="${HOME}/held/${MYCELIUM_HELD:?a held program is told its hold}"
mkdir -p "${kept}"
account=$(id -u)
words=
if (($# > 0)); then
  printf -v words ' %q' "$@"
fi
# One write, so no reader finds half a line.
printf '%s pi%s\n' "${account}" "${words}" >>"${kept}/starts"

# Only a hold's first start names the next: the one it names is this
# program again, which then runs on.
if [[ ! -e "${kept}/named" ]]; then
  until [[ -e "${kept}/laid" ]]; do
    sleep 0.2
  done
  # The session a reopening names: the one this hold began with, or
  # the one a pi begun with no session makes.
  session=01a2-made
  if [[ "${1-}" == --session ]]; then
    session=$2
  fi
  ended=0
  said=$(mycelium --realm work holds self again --at-once -- \
    pi --session "${session}" 2>&1) || ended=$?
  printf '%s %s\n' "${ended}" "${said}" >"${kept}/.named"
  mv "${kept}/.named" "${kept}/named"
  if ((ended == 0)); then
    # sysexits' EX_TEMPFAIL, which a held program parks with.
    exit 75
  fi
fi
exec sleep infinity
