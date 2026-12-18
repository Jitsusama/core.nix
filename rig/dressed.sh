#!/usr/bin/env bash
# A full cell, as a room starts one: pi with the whole harness, in print mode with a
# JSON event stream. After NW0KRT's rig/model-dressed.sh, on the harness this helper's
# own session runs (core.nix 45472c02), with the hour-long cache rooms now have.
#
# Three things differ from a session the room starts, to keep runs off live work, and
# none changes the prompt: the mesh is off, quests land in the run's own folder, and
# the session log lands in the run's own folder.
#
# Usage: MODEL=provider/id THINKING=level dressed.sh <state-folder> <prompt-file> [pi words...]
# FORK=<session.jsonl> continues a copy of that session (the in-place road at a
# larger context) rather than starting a fresh one.
set -o errexit -o nounset -o pipefail
state=$1
prompt=$2
shift 2
: "${MODEL:?}" "${THINKING:?}"
AGENT_DIR=${AGENT_DIR:-/world/node/cache/pi/agentic-harness.pi/quest-workspace/QEST-20261217-KXAU3U/agent}
harness=/nix/store/9iry2kvrhk7klrycd73s8lhljz9x1agn-agentic-harness-pi-0.1.0-45472c02
person=/nix/store/HASH-work-pi
pi=/nix/store/7pjjaryl43qiadxqjr7l0z5is51qq20n-pi-coding-agent-1.5.2/bin/pi
tools=/nix/store/9x76kx16d78523144240zz700imsfycp-pi-as-worker-tools/bin
path=/nix/store/whbrk657qmih065xal60m4khwf6cb9pj-ripgrep-15.2.0/bin
path+=:/nix/store/7ak9ay2cwyq9byhyigf72nf87mn283zp-fd-10.5.2/bin
path+=:/var/lib/room-bar/bin:/run/wrappers/bin:/world/home/bin
path+=:/nix/store/ay02rl198mdpckn3hdqkiaqwkavkhmvh-room-place-kit/bin:${tools}
path+=:/nix/var/nix/profiles/per-user/worker/tools/bin
path+=:/nix/var/nix/profiles/per-user/worker/tools/share/dev/bin/user
path+=:/run/current-system/sw/bin
mkdir -p -m 700 "${state}/rt"
mkdir -p "${state}/tmp" "${state}/quests" "${state}/quest-workspace" "${state}/sessions"
# A state home of the run's own: links to the account's, but its own folders for what
# a session's start reaps of sessions it cannot see alive (WV5CWN's finding 02efc3ae).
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
session=()
if [[ -n ${FORK:-} ]]; then session=(--session "${FORK}"); fi
# Nothing leaves the run. no-reach.ts (the switch helper's) refuses every tool that
# reaches the mesh, hyphae, reviews or the person; the node's socket is a dead path; and
# the whole machine is read-only to the run but for this scratch folder, in a process
# space of its own, so nothing it starts outlives it. On 17 December a continued copy of
# a real session went back to that session's review, fetched in its tree and started a
# build there; this is what stops that.
here=$(cd "$(dirname "$0")" && pwd)
scratch=$(dirname "${here}")
extra=(-e "${here}/no-reach.ts")
if [[ -n ${EXTRA_EXT:-} ]]; then extra+=(-e "${EXTRA_EXT}"); fi
# The account's own state, cache and agent folders take the run's writes and drop them
# when it ends (an overlay kept in memory): the harness keeps long shell output and
# gateway results there, and a bash call whose output it could not keep failed with
# EROFS, which cost the run turns a session in a room does not pay.
box=(bwrap --ro-bind / / --dev /dev --proc /proc --bind "${scratch}" "${scratch}")
for soft in "${HOME}/.local/state" "${HOME}/.pi/agent" "${HOME}/.cache" "${HOME}/.local/share"; do
  if [[ -d ${soft} ]]; then box+=(--overlay-src "${soft}" --tmp-overlay "${soft}"); fi
done
box+=(--unshare-pid --die-with-parent --)
exec "${box[@]}" env -i HOME="${HOME}" USER=worker LOGNAME=worker \
  CARGO_BUILD_JOBS=4 XDG_STATE_HOME="${xs}" \
  GIT_CONFIG_GLOBAL=/etc/worker-session-gitconfig TERM=xterm-256color \
  PATH="${path}" PI_ROOM_BAR=optimus PI_ROOM_LEVEL=fence \
  MYCELIUM_REALM=work MYCELIUM_WORKER_SOCKET="${state}/no-node.sock" \
  XDG_RUNTIME_DIR="${state}/rt" MYCELIUM_CLAIMS=/var/lib/mycelium-gone-told \
  GH_CONFIG_DIR=/run/user/1001/github \
  CHROME_PATH=/nix/store/l5fpsjzvsyqlj30qagkcgf9ikmbh9irr-chromium-157.0.8103.50/bin/chromium \
  TMPDIR="${state}/tmp" WORK_TOOLS_TOKEN_FILE=/run/work-tools/work-tools \
  PI_QUESTS_ROOT="${state}/quests" PI_QUEST_WORKSPACES="${state}/quest-workspace" \
  PINEAPPLE_STOPS_DIR=/var/lib/pineapple/stops PI_SKIP_VERSION_CHECK=1 PI_TELEMETRY=0 \
  PI_ROOM_CUT_TAKES_MOVED=1 PI_ROOM_KEEPS_SESSIONS=1 PI_ROOM_BEGINS_CARRIED=1 \
  PI_ROOM_BEGINS_WHERE_HELD=1 PI_MESH=off PI_CODING_AGENT_DIR="${AGENT_DIR}" \
  PI_CACHE_RETENTION=long PI_STARTS_UNATTENDED=1 \
  HANDOVER_ROAD="${HANDOVER_ROAD:-}" HANDOVER_MODEL="${HANDOVER_MODEL:-}" \
  HANDOVER_THINKING="${HANDOVER_THINKING:-}" HANDOVER_MODE="${HANDOVER_MODE:-}" \
  HANDOVER_DIR="${HANDOVER_DIR:-}" HANDOVER_CWD="${HANDOVER_CWD:-}" \
  HANDOVER_RIG="${HANDOVER_RIG:-}" \
  "${pi}" --no-extensions --no-approve --session-dir "${state}/sessions" \
  "${session[@]}" \
  -e "${harness}" \
  -e "${person}/extensions/work-extension/index.ts" \
  -e "${person}/extensions/work-tools-integration/index.ts" \
  -e "${person}/extensions/work-extension/index.ts" \
  -e "${person}/extensions/work-extension/index.ts" \
  -e "${person}/extensions/work-extension/index.ts" \
  "${extra[@]}" \
  -e builtin:tool-search --skill "${person}/skills" \
  --tools +codemode,+tool_search \
  -p --mode json --model "${MODEL}" --thinking "${THINKING}" "$@" \
  "$(cat "${prompt}")"
