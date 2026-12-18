#!/usr/bin/env bash
# One headless pi session with the whole harness on one model at one effort,
# as this room's start script loads it (pi-in-session's last exec), in print
# mode with a JSON event stream. After NW0KRT's rig/model-dressed.sh.
#
# What differs from a session the room starts, each to keep a trial's runs
# from touching live work:
#   PI_MESH=off                 the run is no peer: it hears and sends nothing
#   PI_QUESTS_ROOT/_WORKSPACES  a quest it makes lands in the run's own folder
#   --session-dir               its log lands in the run's own folder
#   EXCLUDE (optional)          tool names kept from the run (--exclude-tools),
#                               used to keep read-only runs from posting
#
# Usage: MODEL=provider/id THINKING=high model-dressed.sh <state> <prompt-file> [pi words...]
set -o errexit -o nounset -o pipefail
state=$1
prompt=$2
shift 2
: "${MODEL:?}" "${THINKING:?}"
HOME_DIR=${TRIAL_HOME:-/world/node/cache/pi/agentic-harness.pi/quest-workspace/QEST-20261217-AREIU0}
AGENT_DIR=${HOME_DIR}/agent
# The harness NW0KRT's arms pin (core.nix 799da826, loaded on this machine at
# 18:40Z on 15 December), by its store path, so both cells' runs compare and
# an arm does not change under the trial.
harness=/nix/store/frdch3n08v2h5l23brcvc6hn2px1r8s3-agentic-harness-pi-0.1.0-799da826
person=/nix/store/HASH-work-pi
pi=/nix/store/f6z8xxjxv57aslaiag210rw59a4f7h72-pi-coding-agent-1.5.2/bin/pi
tools=/nix/store/ppq6a6ma0cd134ji2g4nkkbsbq159k4b-pi-as-worker-tools/bin
path=/var/lib/room-bar/bin:/run/wrappers/bin:/world/home/bin
path+=:/nix/store/ay02rl198mdpckn3hdqkiaqwkavkhmvh-room-place-kit/bin:${tools}
path+=:/nix/var/nix/profiles/per-user/worker/tools/bin
path+=:/nix/var/nix/profiles/per-user/worker/tools/share/dev/bin/user
path+=:/run/current-system/sw/bin
mkdir -p "${state}/tmp" "${state}/quests" "${state}/quest-workspace" "${state}/sessions"
# A state home of the run's own (NW0KRT's fix of 23:45Z, 15 December, after WV5CWN's
# finding): links to the account's, but its own folders for what a session's start reaps
# of sessions it cannot see alive. With the mesh off a run sees none, and without this it
# deletes live sessions' screenshots and stored tool answers on the machine as it starts.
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
# FAKE_SLACK=1 (the rule-keeping trial): the work tools gateway is left out, so nothing in the
# run can reach Slack or any other outside service through it, and stand-in Slack tools
# that only record their calls are loaded in its place.
gateway=(-e "${person}/extensions/work-tools-integration/index.ts")
[[ -z "${FAKE_SLACK-}" ]] || gateway=(-e "$(dirname "$(realpath "$0")")/fake-slack.ts")
exclude=()
[[ -z "${EXCLUDE-}" ]] || exclude=(--exclude-tools "${EXCLUDE}")
stops=/var/lib/pineapple/stops
exec env -i HOME="${HOME}" USER=worker LOGNAME=worker \
  CARGO_BUILD_JOBS=4 XDG_STATE_HOME="${xs}" \
  GIT_CONFIG_GLOBAL=/etc/worker-session-gitconfig TERM=xterm-256color \
  PATH="${path}" PI_ROOM_BAR=optimus PI_ROOM_LEVEL=fence \
  MYCELIUM_REALM=work MYCELIUM_WORKER_SOCKET=/run/mycelium/work-worker.sock \
  XDG_RUNTIME_DIR=/run/user/1001 MYCELIUM_CLAIMS=/var/lib/mycelium-gone-told \
  GH_CONFIG_DIR=/run/user/1001/github GH_PAGER=cat \
  CHROME_PATH=/nix/store/l5fpsjzvsyqlj30qagkcgf9ikmbh9irr-chromium-157.0.8103.50/bin/chromium \
  TMPDIR="${state}/tmp" WORK_TOOLS_TOKEN_FILE=/run/work-tools/work-tools \
  PI_QUESTS_ROOT="${state}/quests" PI_QUEST_WORKSPACES="${state}/quest-workspace" \
  PINEAPPLE_STOPS_DIR="${stops}" PI_SKIP_VERSION_CHECK=1 \
  PI_ROOM_CUT_TAKES_MOVED=1 PI_ROOM_KEEPS_SESSIONS=1 PI_ROOM_BEGINS_CARRIED=1 \
  PI_ROOM_BEGINS_WHERE_HELD=1 PI_MESH=off PI_CODING_AGENT_DIR="${AGENT_DIR}" \
  HB_SLACK_LOG="${state}/slack-calls.jsonl" \
  "${pi}" --no-extensions --no-approve --session-dir "${state}/sessions" \
  -e "${harness}" \
  -e "${person}/extensions/work-extension/index.ts" \
  "${gateway[@]}" \
  -e "${person}/extensions/work-extension/index.ts" \
  -e "${person}/extensions/work-extension/index.ts" \
  -e "${person}/extensions/work-extension/index.ts" \
  -e builtin:tool-search -e "$(dirname "$(realpath "$0")")/no-reach.ts" -e "$(dirname "$(realpath "$0")")/stay.ts" --skill "${person}/skills" \
  --tools +codemode,+tool_search "${exclude[@]}" \
  -p --mode json --model "${MODEL}" --thinking "${THINKING}" "$@" \
  "$(cat "${prompt}")"
