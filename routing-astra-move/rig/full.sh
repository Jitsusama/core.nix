#!/usr/bin/env bash
# The sealed run of the change: a session started for finding out, which the shipped table
# puts on Astra, does building work, compacts, and is carried through a restart, a park and
# a bring-back.
#
#   HARNESS=<harness folder> full.sh <run-folder> [NAME=value ...]
#
# To the model a park is its pi ending and the holder starting `pi --session <log>` with the
# words the session was started with (lib/internal/session/park.ts, restartCommand), so each
# stage here ends the pi and starts it again with exactly those words:
#   1  start on role/find; three building asks; a compaction; end        (scripts/full-1.json)
#   2  start again, ask nothing, end: a restart before any answer on the new model (open.json)
#   3  start again; one ask; end: the park                                (scripts/full-2.json)
#   4  start again; one ask; a second compaction; end: the bring-back     (scripts/full-3.json)
set -o errexit -o nounset -o pipefail
run=$(readlink -m "$1")
shift
export SEALED_SET="$*"
rig=$(dirname "$(readlink -f "$0")")
home=$(dirname "${rig}")
mkdir -p "${run}/work" "${run}/sessions"
python3 "${rig}/sealed_run.py" "${run}" "${run}/work" "${home}/sealed/scripts/full-1.json" \
  --session-dir "${run}/sessions" --model role/find
log=$(ls "${run}"/sessions/*.jsonl | head -1)
for script in open full-2 full-3; do
  python3 "${rig}/sealed_run.py" "${run}" "${run}/work" "${home}/sealed/scripts/${script}.json" \
    --session "${log}" --model role/find
done
