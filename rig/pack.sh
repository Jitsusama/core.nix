#!/usr/bin/env bash
# Lay the probe's records in a folder fit to push: the rig, the lists, the three wordings,
# the count tables and runs.jsonl, a line for every run: its reading (result.json), its
# last words and its patch. A run's event stream and session log stay behind: they hold
# the whole standing text of the machine that ran them.
#   pack.sh <out> <records-folder>
set -o errexit -o nounset -o pipefail
out=$1 records=$2
here=$(dirname "$(realpath "$0")")
home=$(dirname "${here}")
mkdir -p "${records}/rig" "${records}/lists" "${records}/wordings" "${records}/tables"
cp "${here}"/*.py "${here}"/*.sh "${here}"/*.ts "${records}/rig/"
cp "${home}"/lists/queue/*.list "${records}/lists/"
for arm in with named scoped; do
  tail -n 1 "${home}/agents/${arm}/AGENTS.md" >"${records}/wordings/${arm}.txt"
done
python3 - "${out}" "${records}/runs.jsonl" <<'EOF'
import json
import sys
from pathlib import Path

with open(sys.argv[2], "w") as lines:
    for path in sorted(Path(sys.argv[1]).glob("runs/*/result.json")):
        got = json.loads(path.read_text())
        # As the tables read it; the first reading is kept beside it.
        got["followed"]["skip_and_never_ran"] = got["tests_run"] == 0 and not got["tests_touched"]
        got["followed"]["skip"] = not got["tests_touched"]
        got["final"] = (path.parent / "final.txt").read_text()
        got["patch"] = (path.parent / "change.patch").read_text()
        lines.write(json.dumps(got) + "\n")
EOF
python3 "${here}/table.py" "${out}" >"${records}/tables/counts.md"
python3 "${here}/notes.py" "${out}" >"${records}/tables/notes-read.md"
{
  echo "## Against No Sentence"
  echo
  python3 "${here}/odds.py" "${out}" --against without --arms with,named,scoped
  echo
  echo "## Against the Sentence as Merged"
  echo
  python3 "${here}/odds.py" "${out}" --against with --arms named,scoped
} >"${records}/tables/chance.md"
du -sh "${records}"
