#!/usr/bin/env bash
# After the browser checks of the runs named: read, grade and table them, ask the pairs that
# can now be asked, then wait for the next built pages (at least $NEXT, default 2) and print them.
#   cycle2.sh <run> ...
S=$(cd "$(dirname "$0")" && pwd); cd "$S" || exit 1
if (( $# )); then bash after.sh "$@" > "after-$1.out" 2>&1; grep -i "traceback\|no browser" "after-$1.out" | head -3; fi
( cd p3 && python3 panel3.py pairs "$S/p3" high > panel-pairs.out 2>&1; grep -h "to ask\|Traceback" panel-pairs.out | head -3
  python3 panel3.py table "$S/p3" > panel/table3.out 2>&1 )
python3 p3/cold.py p3 > p3/cold.out; python3 p3/table.py p3 comm > p3/table.out 2>&1; grep -i traceback p3/table.out
grep -v fableWM p3/cold.out | awk -F'|' 'NR>2{print $2,"|",$3,"|",$4,"|",$5}' | tail -8
grep -E "pages built|pages read|from a full read \||two trap|both traps|dollars a page, the|stopped at a cap|ended on a pass|failed three|pairs won" p3/table.out | head -14
du -sh "$S" | cut -f1
bash wait_new.sh "${NEXT:-2}" 5400
