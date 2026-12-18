# shellcheck shell=bash
# Asks something of a host's failure ahead of the saying that the host is
# down, as one process: systemd hands what the failure was
# (MONITOR_SERVICE_RESULT, MONITOR_EXIT_STATUS) to each command of the
# unit a failure starts as that command starts, read from the host's unit
# as it stands then. A host that is starting again by the time a second
# command starts reads as a success there, so a command of its own ahead
# of the saying would leave the saying nothing to say of the failure.
# Here the saying inherits what the asking was handed.
#
# Usage: asks-first.sh ASKS... SAYS NAME
#   ASKS...  the command asked first, given NAME as its last word
#   SAYS     the program that says the host is down, given NAME alone
#   NAME     the host's unit, without its suffix, as %i gives it
#
# It ends as SAYS does, whatever ASKS answered: an asking that fails or
# can't tell is never in the saying's way.
set -euo pipefail

if (($# < 3)); then
  echo "asks-first.sh takes what to ask first, what says a host is down, and the host's unit" >&2
  exit 64
fi
name=${*: -1}
says=${*: -2:1}
"${@:1:$#-2}" "${name}" || :
exec "${says}" "${name}"
