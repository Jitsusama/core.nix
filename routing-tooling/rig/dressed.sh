#!/usr/bin/env bash
# One headless pi session dressed as this room's start script dresses a cell
# (World's pi-in-session.sh, its last exec), on MODEL at THINKING, through the
# tap (tap.py) so what the start sends is kept. As NW0KRT's rig/model-dressed.sh,
# with the harness this helper's own session runs (core.nix 45472c02).
#
# Differs from a session the room starts, to keep runs off live work:
#   PI_MESH=off, PI_QUESTS_ROOT/_WORKSPACES and --session-dir of the run's own.
#
# MODEL=none or THINKING=none leaves the flag out, so pi's settings choose.
#
# Usage: MODEL=provider/id THINKING=level dressed.sh <state-folder> <prompt-file> [pi words...]
set -o errexit -o nounset -o pipefail
state=$1
prompt=$2
shift 2
: "${MODEL:?}" "${THINKING:?}"
home=/world/node/cache/pi/agentic-harness.pi/quest-workspace/QEST-20261217-D3E8YC
AGENT_DIR=${AGENT_DIR:-${home}/agent}
harness=${HARNESS:-/nix/store/9iry2kvrhk7klrycd73s8lhljz9x1agn-agentic-harness-pi-0.1.0-45472c02}
person=/nix/store/HASH-work-pi
pi=/nix/store/7pjjaryl43qiadxqjr7l0z5is51qq20n-pi-coding-agent-1.5.2/bin/pi
tools=/nix/store/9x76kx16d78523144240zz700imsfycp-pi-as-worker-tools/bin
path=/var/lib/room-bar/bin:/run/wrappers/bin:/world/home/bin
path+=:/nix/store/ay02rl198mdpckn3hdqkiaqwkavkhmvh-room-place-kit/bin:${tools}
path+=:/nix/var/nix/profiles/per-user/worker/tools/bin
path+=:/nix/var/nix/profiles/per-user/worker/tools/share/dev/bin/user
path+=:/run/current-system/sw/bin
mkdir -p "${state}/tmp" "${state}/quests" "${state}/quest-workspace" "${state}/sessions"
real=${HOME}/.local/state
xs=${state}/xs
if [[ ! -d ${xs} ]]; then
  mkdir -p "${xs}/pi/agentic-harness.pi"
  for entry in "${real}"/*; do [[ ${entry##*/} == pi ]] || ln -s "${entry}" "${xs}/"; done
  for entry in "${real}"/pi/*; do [[ ${entry##*/} == agentic-harness.pi ]] || ln -s "${entry}" "${xs}/pi/"; done
  for entry in "${real}"/pi/agentic-harness.pi/*; do
    case ${entry##*/} in
      web-bundles | tool-results | review) mkdir -p "${xs}/pi/agentic-harness.pi/${entry##*/}" ;;
      *) ln -s "${entry}" "${xs}/pi/agentic-harness.pi/" ;;
    esac
  done
fi
model=()
[[ ${MODEL} == none ]] || model=(--model "${MODEL}")
thinking=()
[[ ${THINKING} == none ]] || thinking=(--thinking "${THINKING}")
stops=/var/lib/pineapple/stops
# RPC=1 runs it in rpc mode, driven on stdin (rpc.py), with no first prompt.
last=(-p --mode json)
words=("$(cat "${prompt}")")
if [[ ${RPC:-} == 1 ]]; then
  last=(--mode rpc)
  words=()
fi
exec env -i HOME="${HOME}" USER=worker LOGNAME=worker \
  CARGO_BUILD_JOBS=4 XDG_STATE_HOME="${xs}" \
  GIT_CONFIG_GLOBAL=/etc/worker-session-gitconfig TERM=xterm-256color \
  PATH="${path}" PI_ROOM_BAR=optimus PI_ROOM_LEVEL=fence \
  MYCELIUM_REALM=work MYCELIUM_WORKER_SOCKET=/run/mycelium/work-worker.sock \
  XDG_RUNTIME_DIR=/run/user/1001 MYCELIUM_CLAIMS=/var/lib/mycelium-gone-told \
  GH_CONFIG_DIR=/run/user/1001/github \
  CHROME_PATH=/nix/store/l5fpsjzvsyqlj30qagkcgf9ikmbh9irr-chromium-157.0.8103.50/bin/chromium \
  TMPDIR="${state}/tmp" WORK_TOOLS_TOKEN_FILE=/run/work-tools/work-tools \
  PI_QUESTS_ROOT="${state}/quests" PI_QUEST_WORKSPACES="${state}/quest-workspace" \
  PINEAPPLE_STOPS_DIR="${stops}" PI_SKIP_VERSION_CHECK=1 PI_TELEMETRY=0 \
  PI_CACHE_RETENTION=long PI_STARTS_UNATTENDED=1 \
  PI_ROOM_CUT_TAKES_MOVED=1 PI_ROOM_KEEPS_SESSIONS=1 PI_ROOM_BEGINS_CARRIED=1 \
  PI_ROOM_BEGINS_WHERE_HELD=1 PI_MESH=off PI_CODING_AGENT_DIR="${AGENT_DIR}" \
  ${EXTRA_ENV:-} \
  "${pi}" --no-extensions --no-approve --session-dir "${state}/sessions" \
  -e "${harness}" \
  -e "${person}/extensions/work-extension/index.ts" \
  -e "${person}/extensions/work-tools-integration/index.ts" \
  -e "${person}/extensions/work-extension/index.ts" \
  -e "${person}/extensions/work-extension/index.ts" \
  -e "${person}/extensions/work-extension/index.ts" \
  -e builtin:tool-search --skill "${person}/skills" \
  --tools +codemode,+tool_search \
  "${last[@]}" "${model[@]}" "${thinking[@]}" "$@" \
  "${words[@]}"
