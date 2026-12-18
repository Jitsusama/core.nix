#!/usr/bin/env bash
# A bare delegate: one isolated pi process with a small tool palette and no harness
# dressing, started the way the harness's subagent tool starts a job
# (lib/subagent/launch.ts composeArgs with isolated: --no-skills --no-context-files
# --no-extensions --no-approve, a --tools allowlist, pi's own default system prompt),
# on whatever model is named. The subagent tool keeps no session; this keeps one in
# the run's own folder so a question back can be answered into it.
#
# Usage: MODEL=provider/id THINKING=level bare.sh <state-folder> <prompt-file> [pi words...]
# TOOLS overrides the palette; FORK=<session.jsonl> answers into an earlier run.
set -o errexit -o nounset -o pipefail
state=$1
prompt=$2
shift 2
: "${MODEL:?}" "${THINKING:?}"
AGENT_DIR=${AGENT_DIR:-/world/node/cache/pi/agentic-harness.pi/quest-workspace/QEST-20261217-KXAU3U/agent}
pi=/nix/store/7pjjaryl43qiadxqjr7l0z5is51qq20n-pi-coding-agent-1.5.2/bin/pi
tools=/nix/store/9x76kx16d78523144240zz700imsfycp-pi-as-worker-tools/bin
path=/nix/store/whbrk657qmih065xal60m4khwf6cb9pj-ripgrep-15.2.0/bin
path+=:/nix/store/7ak9ay2cwyq9byhyigf72nf87mn283zp-fd-10.5.2/bin
path+=:/run/wrappers/bin:/world/home/bin
path+=:/nix/store/ay02rl198mdpckn3hdqkiaqwkavkhmvh-room-place-kit/bin:${tools}
path+=:/nix/var/nix/profiles/per-user/worker/tools/bin
path+=:/nix/var/nix/profiles/per-user/worker/tools/share/dev/bin/user
path+=:/run/current-system/sw/bin
mkdir -p "${state}/tmp" "${state}/sessions"
session=()
if [[ -n ${FORK:-} ]]; then session=(--session "${FORK}"); fi
exec env -i HOME="${HOME}" USER=worker LOGNAME=worker \
  CARGO_BUILD_JOBS=4 \
  GIT_CONFIG_GLOBAL=/etc/worker-session-gitconfig TERM=xterm-256color \
  PATH="${path}" XDG_RUNTIME_DIR=/run/user/1001 TMPDIR="${state}/tmp" \
  PI_SKIP_VERSION_CHECK=1 PI_TELEMETRY=0 PI_CODING_AGENT_DIR="${AGENT_DIR}" \
  PI_CACHE_RETENTION=long \
  "${pi}" --no-extensions --no-skills --no-context-files --no-mcp \
  --no-prompt-templates --no-themes --no-approve --offline \
  --session-dir "${state}/sessions" "${session[@]}" \
  --tools "${TOOLS:-read,bash,grep,find,ls,edit,write}" \
  -p --mode json --model "${MODEL}" --thinking "${THINKING}" "$@" \
  "$(cat "${prompt}")"
