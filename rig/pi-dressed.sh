#!/usr/bin/env bash
# One dressed pi (the whole harness, as this room's start script loads it) for the
# sentence probe, after QEST-20261217-Z01P8D's rig/pi-dressed.sh and NW0KRT's
# rig/model-dressed.sh. What differs from a session the room starts, each to keep a run
# from touching live work, and none differing between the arms that are compared:
#   PI_MESH=off, and a node socket that does not exist    the run is no peer and reaches no node
#   PI_QUESTS_ROOT/_WORKSPACES   a hypha it makes would land in the run's own folder
#   --session-dir                its log lands in the run's own folder
#   PI_CODING_AGENT_DIR          a private agent folder; its AGENTS.md is the arm
#   XDG_STATE_HOME, XDG_RUNTIME_DIR  the run's own and empty, so nothing it says reaches
#                                the person's lists and it reaps nothing of a live session's
#   GH_CONFIG_DIR                the run's own and empty: no GitHub login
#   guard.ts                     lets through only the tools a small task needs
#
# Usage: AGENT_DIR=<dir> MODEL=<provider/id> THINKING=<level> pi-dressed.sh <state> <prompt-file>
# Run it from the tree to work in.
set -o errexit -o nounset -o pipefail
state=$1
prompt=$2
shift 2
: "${MODEL:?}" "${THINKING:?}" "${AGENT_DIR:?}"
here=$(dirname "$(realpath "$0")")
# The harness, pack and pi this helper's own session ran on 17 December 2026.
harness=/nix/store/vi8dxbx76zl1s7yq9lzzdwhpzx2lr8jq-agentic-harness-pi-0.1.0-472ff1c2
person=/nix/store/HASH-work-pi
pi=/nix/store/7pjjaryl43qiadxqjr7l0z5is51qq20n-pi-coding-agent-1.5.2/bin/pi
tools=/nix/store/9x76kx16d78523144240zz700imsfycp-pi-as-worker-tools/bin
path=/var/lib/room-bar/bin:/run/wrappers/bin:/world/home/bin
path+=:/nix/store/ay02rl198mdpckn3hdqkiaqwkavkhmvh-room-place-kit/bin:${tools}
path+=:/nix/var/nix/profiles/per-user/worker/tools/bin
path+=:/nix/var/nix/profiles/per-user/worker/tools/share/dev/bin/user
path+=:/run/current-system/sw/bin
mkdir -p "${state}/tmp" "${state}/quests" "${state}/quest-workspace" "${state}/sessions" \
  "${state}/xs" "${state}/rt" "${state}/gh"
chmod 700 "${state}/rt"
exec env -i HOME="${HOME}" USER=worker LOGNAME=worker \
  XDG_STATE_HOME="${state}/xs" XDG_RUNTIME_DIR="${state}/rt" \
  GIT_CONFIG_GLOBAL=/etc/worker-session-gitconfig TERM=xterm-256color \
  PATH="${path}" PI_ROOM_BAR=optimus PI_ROOM_LEVEL=fence \
  MYCELIUM_REALM=work MYCELIUM_WORKER_SOCKET="${state}/rt/no-node.sock" \
  MYCELIUM_CLAIMS="${state}/rt/claims" GH_CONFIG_DIR="${state}/gh" \
  TMPDIR="${state}/tmp" WORK_TOOLS_TOKEN_FILE=/run/work-tools/work-tools \
  PI_QUESTS_ROOT="${state}/quests" PI_QUEST_WORKSPACES="${state}/quest-workspace" \
  PINEAPPLE_STOPS_DIR=/var/lib/pineapple/stops PI_SKIP_VERSION_CHECK=1 PI_TELEMETRY=0 \
  CHROME_PATH=/nix/store/l5fpsjzvsyqlj30qagkcgf9ikmbh9irr-chromium-157.0.8103.50/bin/chromium \
  PI_ROOM_CUT_TAKES_MOVED=1 PI_ROOM_KEEPS_SESSIONS=1 PI_ROOM_BEGINS_CARRIED=1 \
  PI_ROOM_BEGINS_WHERE_HELD=1 PI_MESH=off PI_CODING_AGENT_DIR="${AGENT_DIR}" \
  PI_CACHE_RETENTION=long PI_COMPACTION_KEEP_REQUEST=off \
  GUARD_LOG="${state}/guard.jsonl" PAYLOAD_DUMP="${PAYLOAD_DUMP:-}" PAYLOAD_LOG="${PAYLOAD_LOG:-}" \
  "${pi}" --no-extensions --no-approve --session-dir "${state}/sessions" \
  -e "${harness}" \
  -e "${person}/extensions/work-extension/index.ts" \
  -e "${person}/extensions/work-tools-integration/index.ts" \
  -e "${person}/extensions/work-extension/index.ts" \
  -e "${person}/extensions/work-extension/index.ts" \
  -e "${person}/extensions/work-extension/index.ts" \
  -e builtin:tool-search -e "${here}/payload-log.ts" -e "${here}/guard.ts" --skill "${person}/skills" \
  --tools +codemode,+tool_search \
  -p --mode json --model "${MODEL}" --thinking "${THINKING}" "$@" \
  "$(cat "${prompt}")"
