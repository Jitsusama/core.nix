#!/usr/bin/env bash
# pnpm, as gate-lanes.test.ts stands it in for a gate whose lanes run
# beside each other on a room: `store path` says the store $FAKE_STORE
# names, where it names one; an install does nothing; and test:host
# says what it ran at, on and with, and the folders, count and store
# it was given, notes `host` in $FAKE_RUNS and that it is under way,
# which the check's lanes wait for, runs until it is stopped where the
# commit holds host/slow.ts, and fails where it holds host/broken.ts.
if [[ "$1 $2" == "store path" ]]; then
  [[ -z ${FAKE_STORE:-} ]] || echo "$FAKE_STORE/v11"
  exit 0
fi
[[ $1 != install ]] || exit 0
[[ $1 == test:host ]] || exit 64
runs=${FAKE_RUNS:?gate-lanes.test.ts names where a run is noted}
at=$(git rev-parse HEAD)
echo "test:host at $at on ${PI_HOST_RUNTIME:-no runtime} with ${MYCELIUM_BIN:-no client}, ${PI_HOST_WORKERS:-no count} at once, in $PWD, HOME $HOME, TMPDIR $TMPDIR, XDG_RUNTIME_DIR ${XDG_RUNTIME_DIR:-unset}, XDG_STATE_HOME ${XDG_STATE_HOME:-unset}, store ${pnpm_config_store_dir:-unset}, a lane's word ${HARNESS_GATE_LANE:-none}, a host's word ${HARNESS_GATE_HOSTED:-none}"
echo host >> "$runs"
: > "$runs.started.host"
if [[ -e host/slow.ts ]]; then
  # Runs until the gate stops it, which the case waits for.
  sleep 60
fi
if [[ -e host/broken.ts ]]; then
  echo "E7: a case failed"
  exit 1
fi
