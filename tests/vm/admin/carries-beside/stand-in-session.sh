# shellcheck shell=bash
# Stands in for the program a machine's repository gives a launcher to
# start a session as worker (default.nix, beside this; core's
# modules/gcp-node/worker says what a launcher asks of one). A launcher
# runs it as root with the level it starts sessions at and then the
# start's own words:
#
#   PROGRAM LEVEL [WORD...]
#   PROGRAM LEVEL --arrive QUEST FROM SESSION [--by=CELL --why=WHY] -- TOLD
#
# The first is a session begun here, the second one carried here from
# the machine FROM. Either way it becomes pi's stand-in as worker, in
# worker's home, told what a session is told on a made machine: the
# level it runs at, its node's worker socket and realm, and the quest
# it loads, which an arrival names and a start brings in the one
# variable sudo keeps. An arrival's words go on to pi as it was given
# them, so pi takes the handover up itself, as worker.
#
# A session's terminal is its holder's, which nothing here reads, so what
# this and pi's stand-in say of a failure goes to a file of the records
# instead, where a failed test shows it.
#
# Given by default.nix: said, the folder root keeps the realm in;
# records, the folder the stand-ins keep what they did in; setpriv, env
# and python, the programs; pi, pi's stand-in; and told, the file of
# what the stand-ins and the tests share.
set -euo pipefail
exec 2>>"${records:?}/session.said"
echo "stand-in-session: $*" >&2
level=${1:?the level the session runs at}
shift
realm=$(<"${said:?}/realm")
quest=${QUEST_WORKFLOW_AUTOLOAD_ID-}
[[ ${1-} != --arrive ]] || quest=${2:?the quest an arrival names}
runtime=$(id -u worker)
cd /home/worker
exec "${setpriv:?}" --reuid worker --regid worker --init-groups -- "${env:?}" -i \
  HOME=/home/worker XDG_RUNTIME_DIR=/run/user/"${runtime}" \
  PATH=/run/current-system/sw/bin PI_SANDBOX="${level}" MYCELIUM_REALM="${realm}" \
  MYCELIUM_WORKER_SOCKET="/run/mycelium/${realm}-worker.sock" \
  QUEST_WORKFLOW_AUTOLOAD_ID="${quest}" "${python:?}" "${pi:?}" "${told:?}" "$@"
