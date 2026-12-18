#!/usr/bin/env bash
# One dressed pi, sealed: a copy of a real session carried on where it can reach nothing.
#
#   sealed.sh <run-folder> <cwd> <pi words...>
#
# The pi inside is dressed as the switch helper's rig/pi-dressed.sh dresses one (the whole
# harness, the room's packs), with its no-reach.ts refusing every outward tool. Around it:
#   - no network but a loopback of its own, on which only the model relay answers (relay.py);
#   - processes, IPC and hostname of its own, so it can signal nothing outside;
#   - a file system built from a list, not the machine's: the store, /etc and the system's
#     programs read-only; /run and /tmp empty (no node socket, no work-tools token, no
#     GitHub login, no other session's temporary folder); the nix daemon's socket hidden;
#   - the folders a session works in (work trees, World trees, source checkouts, hypha
#     scratch, pi's state) laid over with a layer in memory: reads see the machine as it is
#     now, writes land in the layer and are gone when the run ends;
#   - only the run's own folder is written for real;
#   - two cores at the lowest priority, so a build a session starts cannot load the machine.
set -o errexit -o nounset -o pipefail
run=$(readlink -f "$1")
cwd=$2
shift 2
rig=$(dirname "$(readlink -f "$0")")
mkdir -p "${run}/state/tmp" "${run}/state/quests" "${run}/state/quest-workspace" "${run}/sessions" "${run}/agent"
for f in AGENTS.md auth.json extensions keybindings.json models-store.json models.json settings.json skills themes; do
  [[ -e ${run}/agent/${f} ]] || ln -s "/home/worker/.pi/agent/${f}" "${run}/agent/${f}"
done
python3 "${rig}/relay.py" out "${run}/relay.sock" &
relay=$!
trap 'kill ${relay} 2>/dev/null || true' EXIT
for _ in $(seq 50); do [[ -S ${run}/relay.sock ]] && break; sleep 0.1; done

over=()
for d in /home/worker/.local /home/worker/.pi /world/trees /world/node /world/src /world/carried-in; do
  [[ -d ${d} ]] && over+=(--overlay-src "${d}" --tmp-overlay "${d}")
done
ro=()
for d in /bin /usr /lib /lib64 /var/lib/room-bar /var/lib/pineapple /world/home /home/worker/.config /home/worker/.gitconfig /home/worker/.cargo /home/worker/.npmrc; do
  [[ -e ${d} ]] && ro+=(--ro-bind "${d}" "${d}")
done
# The core list: two cores picked by the run's name, so runs side by side do not share them.
n=$(( $(cksum <<<"${run}" | cut -d' ' -f1) % 23 ))
cores="$(( n * 2 )),$(( n * 2 + 1 ))"

export SEALED_PYTHON
SEALED_PYTHON=$(readlink -f "$(command -v python3)")
taskset -c "${cores}" nice -n 19 bwrap \
  --unshare-net --unshare-pid --unshare-ipc --unshare-uts --die-with-parent --new-session \
  --ro-bind /nix /nix --tmpfs /nix/var --ro-bind /etc /etc \
  --dev /dev --proc /proc --tmpfs /tmp --tmpfs /run \
  --ro-bind /run/current-system /run/current-system --ro-bind /run/wrappers /run/wrappers \
  --dir /run/user/1001 --dir /var/lib --tmpfs /home/worker --tmpfs /world \
  "${ro[@]}" "${over[@]}" \
  --symlink /world/src /home/worker/src \
  --symlink "$(readlink /home/worker/.nix-profile)" /home/worker/.nix-profile \
  --ro-bind "${rig}" "${rig}" \
  --ro-bind /world/node/cache/pi/agentic-harness.pi/quest-workspace/QEST-20261217-Z01P8D/rig /world/node/cache/pi/agentic-harness.pi/quest-workspace/QEST-20261217-Z01P8D/rig \
  ${SEALED_FOLDER:+--ro-bind "${SEALED_FOLDER}" "${SEALED_FOLDER}"} \
  ${SEALED_JOURNEY:+--ro-bind "${SEALED_JOURNEY}" "${SEALED_JOURNEY_AT}"} \
  --bind "${run}" "${run}" \
  --chdir "${cwd}" \
  ${SEALED_PROBE:+/run/current-system/sw/bin/bash "${SEALED_PROBE}"} ${SEALED_PROBE:-/run/current-system/sw/bin/bash "${rig}/inner.sh" "${run}" "$@"}
