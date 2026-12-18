#!/usr/bin/env bash
# run.sh: the replays. Each arm asks the nine-minute watch's 600 passes four chains at a
# time and the three other sessions' passes two chains at a time; rig/slots.py keeps the
# whole rig to eight requests at once. Run from the folder that holds rig/. Each replay
# takes up where it stopped.
set -u
for arm in fable-high opus-high; do
  python3 rig/replay.py $arm data/ucg 4 >> logs/replay-ucg-$arm.log 2>&1 &
  ( for s in 4o4 0oq hbz; do python3 rig/replay.py $arm data/$s 2 >> logs/replay-$s-$arm.log 2>&1; done ) &
done
wait
# ask again any turn that failed
for arm in fable-high opus-high; do
  ( for s in ucg 4o4 0oq hbz; do python3 rig/replay.py $arm data/$s 2 >> logs/replay-$s-$arm-again.log 2>&1; done ) &
done
wait
echo replays done
