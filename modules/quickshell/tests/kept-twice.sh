# shellcheck shell=bash
# Runs the Quickshell test in ./shell.qml twice over one state folder, for
# a check that a record the shell keeps outlives it: asked to `put` (KEPT),
# the first shell changes the record and stops once it's written; asked to
# `read`, the next must start with it. The first fails where its file let
# go of a write unheard, which Quickshell says only in its log: a write
# asked for from inside the one before's `saved` ends that way, written
# with nothing to say when, so one asked for after it no longer waits for
# it and the older can land last (modules/quickshell/Kept.js).
#
# Usage: kept-twice.sh QS, QS being Quickshell's own program.
set -euo pipefail

qs=$1
export XDG_STATE_HOME=$PWD/state XDG_RUNTIME_DIR=$PWD/runtime
mkdir -m 700 "$XDG_RUNTIME_DIR"

KEPT="put" timeout 30 "$qs" -p shell.qml 2>&1 | tee put.log
if grep -q 'dropped operation' put.log; then
  echo "FAIL the first shell's file let go of a write unheard" >&2
  exit 1
fi
KEPT="read" timeout 30 "$qs" -p shell.qml
