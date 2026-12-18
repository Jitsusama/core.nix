#!/usr/bin/env bash
# One dressed pi (the whole harness, as this room's start script loads it) for the
# switch experiments, after NW0KRT's rig/model-dressed.sh. What differs from a session
# the room starts, each to keep a run from touching live work, none changing the prompt:
#   PI_MESH=off                  the run is no peer
#   PI_QUESTS_ROOT/_WORKSPACES   a quest it makes lands in the run's own folder
#   --session-dir / --session    its log lands in the run's own folder
#   PI_CODING_AGENT_DIR          a private agent folder (links to the machine's)
#   PI_COMPACTION_KEEP_REQUEST=off, and a compaction-workflow state folder of the run's
#     own: a run that ends leaves no request for the machine's pi host to keep warming
#   payload-log.ts               writes a digest of each request; it observes only
#   no-reach.ts                  refuses tool calls that reach outside the run (mesh, hyphae)
# PI_CACHE_RETENTION=long is what a room's session runs with (one-hour Anthropic cache).
#
# Usage: pi-dressed.sh <state-folder> <pi words...>     (run from the tree to work in)
set -o errexit -o nounset -o pipefail
state=$1
shift
home=${SWITCH_HOME:-/world/node/cache/pi/agentic-harness.pi/quest-workspace/QEST-20261217-Z01P8D}
AGENT_DIR=${home}/agent
# The harness, pack and pi this helper's own session ran on 17 December 2026.
harness=/nix/store/9iry2kvrhk7klrycd73s8lhljz9x1agn-agentic-harness-pi-0.1.0-45472c02
person=/nix/store/HASH-work-pi
pi=/nix/store/7pjjaryl43qiadxqjr7l0z5is51qq20n-pi-coding-agent-1.5.2/bin/pi
tools=/nix/store/9x76kx16d78523144240zz700imsfycp-pi-as-worker-tools/bin
path=/var/lib/room-bar/bin:/run/wrappers/bin:/world/home/bin
path+=:/nix/store/ay02rl198mdpckn3hdqkiaqwkavkhmvh-room-place-kit/bin:${tools}
path+=:/nix/var/nix/profiles/per-user/worker/tools/bin
path+=:/nix/var/nix/profiles/per-user/worker/tools/share/dev/bin/user
path+=:/run/current-system/sw/bin
mkdir -p "${state}/tmp" "${state}/quests" "${state}/quest-workspace" "${state}/sessions"
# A state home of the run's own: links to the account's, but its own folders for what a
# session's start reaps of sessions it cannot see alive (NW0KRT's rig, finding 02efc3ae).
real=${HOME}/.local/state
xs=${state}/xs
if [[ ! -d ${xs} ]]; then
  mkdir -p "${xs}/pi/agentic-harness.pi"
  for entry in "${real}"/*; do [[ ${entry##*/} == pi ]] || ln -s "${entry}" "${xs}/"; done
  for entry in "${real}"/pi/*; do [[ ${entry##*/} == agentic-harness.pi ]] || ln -s "${entry}" "${xs}/pi/"; done
  for entry in "${real}"/pi/agentic-harness.pi/*; do
    case ${entry##*/} in
      web-bundles | tool-results | review | compaction-workflow) mkdir -p "${xs}/pi/agentic-harness.pi/${entry##*/}" ;;
      *) ln -s "${entry}" "${xs}/pi/agentic-harness.pi/" ;;
    esac
  done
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
  PINEAPPLE_STOPS_DIR=/var/lib/pineapple/stops PI_SKIP_VERSION_CHECK=1 PI_TELEMETRY=0 \
  PI_ROOM_CUT_TAKES_MOVED=1 PI_ROOM_KEEPS_SESSIONS=1 PI_ROOM_BEGINS_CARRIED=1 \
  PI_ROOM_BEGINS_WHERE_HELD=1 PI_MESH=off PI_CODING_AGENT_DIR="${AGENT_DIR}" \
  PI_CACHE_RETENTION="${PI_CACHE_RETENTION:-long}" \
  PI_COMPACTION_KEEP_REQUEST=off PAYLOAD_LOG="${state}/payloads.jsonl" PAYLOAD_DUMP="${PAYLOAD_DUMP:-}" \
  "${pi}" --no-extensions --no-approve \
  -e "${harness}" \
  -e "${person}/extensions/work-extension/index.ts" \
  -e "${person}/extensions/work-tools-integration/index.ts" \
  -e "${person}/extensions/work-extension/index.ts" \
  -e "${person}/extensions/work-extension/index.ts" \
  -e "${person}/extensions/work-extension/index.ts" \
  -e builtin:tool-search -e "${home}/rig/payload-log.ts" -e "${home}/rig/no-reach.ts" --skill "${person}/skills" \
  --tools +codemode,+tool_search \
  "$@"
