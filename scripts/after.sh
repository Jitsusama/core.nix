#!/usr/bin/env bash
# Everything that follows a page's browser checks (p2/evaluate.js, run from the cell's own
# session), for each run named: measure and picture it, have both readers read it at every
# depth and both graders mark the answers, have the checkers list its errors of fact, and make
# the tables again. Pairs are asked apart (p2/panel3.py pairs), once a brief's pages are in.
# One of these at a time.   after.sh <run> [<run> ...]
set -u
S=$(cd "$(dirname "$0")" && pwd)
PY=<store>/python3-3.14.10-env/bin/python3
touch "$S/comm/new.list"
for run in "$@"; do
  [ -f "$S/p3/eval/$run.json" ] || { echo "$run has no browser checks yet"; exit 1; }
  grep -q "^$run " "$S/comm/new.list" || echo "$run $S/p3/runs/$run/work/site" >> "$S/comm/new.list"
  [ -f "$S/p3/runs/$run/events.jsonl" ] && gzip -f "$S/p3/runs/$run/events.jsonl"
  rm -rf "<home>/y3/$run"
done
cd "$S/comm" || exit 1
node measure.js new.list "$S/comm" | grep -v "already measured"
for run in "$@"; do "$PY" picture.py "$S/comm" "$run"; done
export READ_WORKERS=${READ_WORKERS:-24} PANEL_WORKERS=${PANEL_WORKERS:-24}
for step in glance glance5 quiz grade table; do python3 read.py "$step" "$S/comm" > "reads-$step.out" 2>&1; grep -i "to ask\|no json\|traceback" "reads-$step.out" | head -5; done
cd "$S/p3" || exit 1
python3 score.py "$S/p3" > score.out
python3 panel3.py facts "$S/p3" medium > panel-facts.out 2>&1
grep -h "to ask\|Traceback" panel-facts.out | head -3
python3 panel3.py table "$S/p3" > panel/table3.out 2>&1
date -u +%H:%M:%SZ
