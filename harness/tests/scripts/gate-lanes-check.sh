#!/usr/bin/env bash
# scripts/lent-check-run.sh, as gate-lanes.test.ts commits it in the
# change a gate judges on a room: one that names LENT_CHECK_LANE, so
# the gate takes it for a check that knows its lanes. It says the lane
# it was told, `whole` where none, what it ran at and against, and the
# folders and counts it was given, and notes the lane in $FAKE_RUNS.
# Told a lane it waits until the other of the check's two is under way
# too, and test:host where the commit holds a file hosts run, so a
# gate that ran them in turn fails it. It fails where the commit holds
# lib/broken-LANE.ts, runs until it is stopped where it holds
# lib/slow-LANE.ts, and ends on the two lines a gate reads: that the
# base's own checkout was run where the commit holds lib/held-LANE.ts,
# and that it never was otherwise.
lane=${LENT_CHECK_LANE:-whole}
runs=${FAKE_RUNS:?gate-lanes.test.ts names where a run is noted}
at=$(git rev-parse HEAD)
echo "lane $lane at $at against $1 in $PWD, HOME $HOME, TMPDIR $TMPDIR, XDG_RUNTIME_DIR ${XDG_RUNTIME_DIR:-unset}, XDG_STATE_HOME ${XDG_STATE_HOME:-unset}, PI_HOST_WORKERS ${PI_HOST_WORKERS:-unset}, PI_UNIT_WORKERS ${PI_UNIT_WORKERS:-unset}, a lane's word ${HARNESS_GATE_LANE:-none}, a host's word ${HARNESS_GATE_HOSTED:-none}"
echo "$lane" >> "$runs"
: > "$runs.started.$lane"
if [[ $lane != whole ]]; then
  beside=(unit rest)
  [[ ! -e host/engine/engine.ts ]] || beside+=(host)
  for other in "${beside[@]}"; do
    looks=0
    # A look in a loop, ten times a second, for the lane's start.
    until [[ -e $runs.started.$other ]]; do
      looks=$((looks + 1))
      if ((looks > 150)); then
        echo "lane $lane ran without lane $other beside it"
        exit 9
      fi
      sleep 0.1
    done
  done
fi
if [[ -e lib/slow-$lane.ts ]]; then
  # Runs until the gate stops it, which the case waits for.
  sleep 60
fi
if [[ -e lib/broken-$lane.ts ]]; then
  echo "tsc: lib/broken-$lane.ts is wrong"
  exit 3
fi
if [[ -e lib/held-$lane.ts ]]; then
  echo "lent-check-run: what failed here was held against $1, whose own checkout was run" >&2
else
  echo "lent-check-run: nothing here was held against $1, whose own checkout was never run" >&2
fi
echo "lent-check-run: passed" >&2
