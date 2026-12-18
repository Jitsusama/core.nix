#!/usr/bin/env bash
# Inside the seal: bring the relay's door up on this network's loopback, then one dressed pi.
# After the drift rig's rig/inner.sh. HARNESS is the harness folder pi loads; SEALED_SET is
# a list of NAME=value words laid into the pi's environment (PI_MOVE_UP=off for the control).
set -o errexit -o nounset -o pipefail
run=$1
shift
rig=$(dirname "$(readlink -f "$0")")
switch=/world/node/cache/pi/agentic-harness.pi/quest-workspace/QEST-20261217-Z01P8D/rig
harness=${HARNESS:?the harness folder to load}
pack=${PACK:-/nix/store/HASH-work-pi}
pi=/nix/store/7pjjaryl43qiadxqjr7l0z5is51qq20n-pi-coding-agent-1.5.2/bin/pi
tools=/nix/store/0s9830k31mlfd1bmcsn5ay9szn6p3i5a-pi-as-worker-tools/bin
path=/var/lib/room-bar/bin:/run/wrappers/bin:/world/home/bin
path+=:/nix/store/9s8mph7sv1idpi6hf8f8yy6svsyzk753-room-place-kit/bin:${tools}
path+=:/nix/var/nix/profiles/per-user/worker/tools/bin
path+=:/nix/var/nix/profiles/per-user/worker/tools/share/dev/bin/user
path+=:/run/current-system/sw/bin
"${SEALED_PYTHON}" "${rig}/relay.py" in "${run}/relay.sock" &
for _ in $(seq 50); do
  (exec 3<>/dev/tcp/127.0.0.1/7427) 2>/dev/null && break
  sleep 0.1
done
read -r -a set <<<"${SEALED_SET:-}"
# Where the person's pack finds the harness by its name, as a room's start lays it: a folder
# holding the one this pi loads and nothing else.
mkdir -p "${run}/named"
ln -sfn "${harness}" "${run}/named/agentic-harness.pi"
exec env -i HOME="${HOME}" USER=worker LOGNAME=worker \
  CARGO_BUILD_JOBS=2 \
  GIT_CONFIG_GLOBAL=/etc/worker-session-gitconfig TERM=xterm-256color \
  PATH="${path}" PI_ROOM_BAR=NAME PI_ROOM_LEVEL=fence \
  MYCELIUM_REALM=work MYCELIUM_WORKER_SOCKET=/run/mycelium/no-such.sock \
  XDG_RUNTIME_DIR=/run/user/1001 MYCELIUM_CLAIMS=/var/lib/mycelium-gone-told \
  GH_CONFIG_DIR=/run/user/1001/github \
  TMPDIR="${run}/state/tmp" WORK_TOOLS_TOKEN_FILE=/run/work-tools/work-tools \
  PI_QUESTS_ROOT="${run}/state/quests" PI_QUEST_WORKSPACES="${run}/state/quest-workspace" \
  PINEAPPLE_STOPS_DIR=/var/lib/pineapple/stops PI_SKIP_VERSION_CHECK=1 PI_TELEMETRY=0 \
  PI_ROOM_CUT_TAKES_MOVED=1 PI_ROOM_KEEPS_SESSIONS=1 PI_ROOM_BEGINS_CARRIED=1 \
  PI_ROOM_BEGINS_WHERE_HELD=1 PI_MESH=off PI_CODING_AGENT_DIR="${run}/agent" \
  PI_CACHE_RETENTION=long PI_COMPACTION_KEEP_REQUEST=off \
  PAYLOAD_LOG="${run}/payloads.jsonl" PAYLOAD_DUMP="" NODE_PATH="${run}/named" "${set[@]}" \
  "${pi}" --no-extensions --no-approve \
  -e "${harness}" \
  -e "${pack}/extensions/work-delta-review-provider/index.ts" \
  -e "${pack}/extensions/work-tools-integration/index.ts" \
  -e "${pack}/extensions/work-vault-integration/index.ts" \
  -e "${pack}/extensions/work-talent-integration/index.ts" \
  -e "${pack}/extensions/work-world-tree-provider/index.ts" \
  -e builtin:tool-search -e "${switch}/payload-log.ts" -e "${switch}/no-reach.ts" --skill "${pack}/skills" \
  --tools +codemode,+tool_search \
  "$@"
