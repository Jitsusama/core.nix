#!/usr/bin/env bash
# The last pass, once every page is built and browser-checked: read and grade the runs named,
# ask what pairs and cross-judgings are still to ask, and make every table again.
#   final.sh [<run> ...]
S=$(cd "$(dirname "$0")" && pwd); cd "$S" || exit 1
if (( $# )); then bash after.sh "$@" > "after-$1.out" 2>&1; grep -i "traceback\|no browser" "after-$1.out" | head -3; fi
( cd p3 && python3 panel3.py pairs "$S/p3" high > panel-pairs.out 2>&1; grep -h "to ask\|Traceback" panel-pairs.out | head -3
  python3 panel3.py table "$S/p3" > panel/table3.out 2>&1 )
python3 p3/xjudge.py ask p3 12 > p3/xjudge.out 2>&1; tail -2 p3/xjudge.out
python3 p3/xjudge.py table p3 > p3/xjudge-table.out 2>&1
python3 p3/cold.py p3 > p3/cold.out
python3 p3/table.py p3 comm > p3/table.out 2>&1; grep -i traceback p3/table.out
python3 p3/why.py p3 > p3/why.out 2>&1
python3 p3/gatefit.py p3 > p3/gatefit.out 2>&1
python3 spend.py "$S" > spend.out 2>&1
cat p3/table-arms.md; cat p3/table-xjudge.md; cat p3/gatefit.out; cat spend.out
du -sh "$S" | cut -f1; date -u +%H:%M:%SZ
