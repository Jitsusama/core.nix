#!/usr/bin/env bash
# Run one arm from a copy of a trunk's session file.
#   arm.sh <name> <trunk-file> <kind> <A> [<B>] [<extra>]
set -o errexit -o nounset -o pipefail
S=/world/node/cache/pi/agentic-harness.pi/quest-workspace/QEST-20261217-Z01P8D
T=${HOME}/.local/state/pi/agentic-harness.pi/work/trees/worktree-github-Jitsusama-core.nix-qest-20261215-nw0krt-routing-switch
name=$1 trunk=$2 kind=$3
shift 3
run=${S}/runs/${name}
rm -rf "${run}"
mkdir -p "${run}/sessions"
cp "${trunk}" "${run}/sessions/$(basename "$(readlink -f "${trunk}")" | sed 's/^/x-/')"
session=$(ls "${run}"/sessions/*.jsonl | head -1)
ARM_NAME="${name}-$(date +%s)" python3 "${S}/rig/arms.py" "${kind}" "$@" > "${run}.json"
exec python3 "${S}/rig/drive.py" "${run}" "${T}" "${run}.json" --session "${session}" > "${run}.log" 2>&1
