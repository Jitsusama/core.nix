#!/usr/bin/env bash
# after.sh <data-dir> <logs-dir> <arm> [arm ...]
# What follows a replay, for the arms named: ask again any turn that failed, label the
# answers, carry on the turns that only noted, and have both judges read. Run from the
# folder that holds rig/. Each step takes up where it stopped.
set -u
data=$1; logs=$2; shift 2
arms=$(IFS=,; echo "$*")
for arm in "$@"; do
  while pgrep -f "rig/replay.py $arm " > /dev/null; do sleep 15; done
  python3 rig/replay.py "$arm" "$data" 6 > "$logs/$arm-again.log" 2>&1
done
ARMS=$arms python3 rig/label.py "$data" 16 > "$logs/label-$1.log" 2>&1
for arm in "$@"; do
  ARMS=$arms python3 rig/probe.py "$arm" "$data" 4 > "$logs/probe-$arm.log" 2>&1 &
done
wait
ARMS=$arms python3 rig/judge.py kimi "$data" 10 > "$logs/judge-kimi-$1.log" 2>&1 &
ARMS=$arms python3 rig/judge.py grok "$data" 10 > "$logs/judge-grok-$1.log" 2>&1 &
wait
# a second go reads what a judge left unread the first time
ARMS=$arms python3 rig/judge.py kimi "$data" 10 >> "$logs/judge-kimi-$1.log" 2>&1
ARMS=$arms python3 rig/judge.py grok "$data" 10 >> "$logs/judge-grok-$1.log" 2>&1
tail -qn 1 "$logs"/*-again.log "$logs/label-$1.log" "$logs"/probe-*.log "$logs/judge-kimi-$1.log" "$logs/judge-grok-$1.log"
