#!/usr/bin/env bash
# after.sh <set> : what follows a set's replay, for both arms: label the answers, carry on
# the turns that only noted, and have both judges read; then a second go at what a judge
# left unread. Run from the folder that holds rig/. Each step takes up where it stopped;
# rig/slots.py keeps the whole rig to eight requests at once.
set -u
s=$1; data=data/$s; export ARMS=fable-high,opus-high
python3 rig/label.py $data 8 >> logs/label-$s.log 2>&1
python3 rig/label.py $data 4 >> logs/label-$s.log 2>&1
for arm in fable-high opus-high; do python3 rig/probe.py $arm $data 2 >> logs/probe-$s-$arm.log 2>&1 & done
wait
for r in kimi grok; do python3 rig/judge.py $r $data 6 >> logs/judge-$s-$r.log 2>&1 & done
wait
for r in kimi grok; do python3 rig/judge.py $r $data 4 >> logs/judge-$s-$r.log 2>&1; done
PRIVATE=1 python3 rig/compare.py $data tables > logs/compare-$s.txt 2>&1
tail -qn 1 logs/label-$s.log logs/probe-$s-*.log logs/judge-$s-*.log; tail -n 12 logs/compare-$s.txt
