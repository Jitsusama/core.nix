#!/usr/bin/env bash
# Inside the seal: bring the relay's door up on this network's loopback, then one dressed pi.
# After the switch helper's rig/pi-dressed.sh; what differs is the node's socket (a path
# that does not exist), the state home (the machine's own, under a layer that is thrown
# away) and the harness (the one this helper's session ran on, 18 December 2026).
set -o errexit -o nounset -o pipefail
run=$1
shift
rig=$(dirname "$(readlink -f "$0")")
switch=/world/node/cache/pi/agentic-harness.pi/quest-workspace/QEST-20261217-Z01P8D/rig
harness=/nix/store/znbi45srz682c8cbkhi1xz69zx8zafls-agentic-harness-pi-0.1.0-d92c999f
person=/nix/store/HASH-work-pi
pi=/nix/store/7pjjaryl43qiadxqjr7l0z5is51qq20n-pi-coding-agent-1.5.2/bin/pi
tools=/nix/store/9x76kx16d78523144240zz700imsfycp-pi-as-worker-tools/bin
path=/var/lib/room-bar/bin:/run/wrappers/bin:/world/home/bin
path+=:/nix/store/ay02rl198mdpckn3hdqkiaqwkavkhmvh-room-place-kit/bin:${tools}
path+=:/nix/var/nix/profiles/per-user/worker/tools/bin
path+=:/nix/var/nix/profiles/per-user/worker/tools/share/dev/bin/user
path+=:/run/current-system/sw/bin
"${SEALED_PYTHON}" "${rig}/relay.py" in "${run}/relay.sock" &
for _ in $(seq 50); do
  (exec 3<>/dev/tcp/127.0.0.1/7427) 2>/dev/null && break
  sleep 0.1
done
# The clock the session and everything it runs read: the moment the copy is carried on from,
# running on from there (libfaketime), so `date` agrees with the summary. Timers are left alone.
fake=()
if [[ -n ${SEALED_CLOCK:-} ]]; then
  fake=(LD_PRELOAD=/nix/store/3kzrv97h4z54x23ymzl8215vjdqkdvh6-libfaketime-0.9.11/lib/libfaketimeMT.so.1
    FAKETIME="@${SEALED_CLOCK}" DONT_FAKE_MONOTONIC=1 FAKETIME_DONT_RESET=1)
fi
if [[ -n ${SEALED_CLOCK:-} && -n ${SEALED_FOLDER:-} ]]; then
  PATH="${path}" "${SEALED_PYTHON}" "${rig}/rewind.py" "${SEALED_CLOCK}" "${SEALED_FOLDER}" >"${run}/pre.log" 2>&1 || true
fi
exec env -i HOME="${HOME}" USER=worker LOGNAME=worker "${fake[@]}" \
  CARGO_BUILD_JOBS=2 \
  GIT_CONFIG_GLOBAL=/etc/worker-session-gitconfig TERM=xterm-256color \
  PATH="${path}" PI_ROOM_BAR=optimus PI_ROOM_LEVEL=fence \
  MYCELIUM_REALM=work MYCELIUM_WORKER_SOCKET=/run/mycelium/no-such.sock \
  XDG_RUNTIME_DIR=/run/user/1001 MYCELIUM_CLAIMS=/var/lib/mycelium-gone-told \
  GH_CONFIG_DIR=/run/user/1001/github \
  TMPDIR="${run}/state/tmp" WORK_TOOLS_TOKEN_FILE=/run/work-tools/work-tools \
  PI_QUESTS_ROOT="${run}/state/quests" PI_QUEST_WORKSPACES="${run}/state/quest-workspace" \
  PINEAPPLE_STOPS_DIR=/var/lib/pineapple/stops PI_SKIP_VERSION_CHECK=1 PI_TELEMETRY=0 \
  PI_ROOM_CUT_TAKES_MOVED=1 PI_ROOM_KEEPS_SESSIONS=1 PI_ROOM_BEGINS_CARRIED=1 \
  PI_ROOM_BEGINS_WHERE_HELD=1 PI_MESH=off PI_CODING_AGENT_DIR="${run}/agent" \
  PI_CACHE_RETENTION=long PI_COMPACTION_KEEP_REQUEST=off PI_COMPACTION_FLOOR_TOKENS=900000 \
  PAYLOAD_LOG="${run}/payloads.jsonl" PAYLOAD_DUMP="" \
  "${pi}" --no-extensions --no-approve \
  -e "${harness}" \
  -e "${person}/extensions/work-extension/index.ts" \
  -e "${person}/extensions/work-tools-integration/index.ts" \
  -e "${person}/extensions/work-extension/index.ts" \
  -e "${person}/extensions/work-extension/index.ts" \
  -e "${person}/extensions/work-extension/index.ts" \
  -e builtin:tool-search -e "${switch}/payload-log.ts" -e "${switch}/no-reach.ts" --skill "${person}/skills" \
  --tools +codemode,+tool_search \
  "$@"
