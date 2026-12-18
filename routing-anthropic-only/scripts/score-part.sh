#!/usr/bin/env bash
# Score one part once its runs are in: the key-holding judges, the table of marks, the cold
# read by Kimi and Grok, the effort pairs and the keyed quiz.
#   score-part.sh part3 lead | part2 code | part1 inv
set -o nounset -o pipefail
here=$(dirname "$(realpath "$0")")
part=$1; kind=$2
cd "${here}" || exit 1
mkdir -p logs
python3 rig/judge.py "${part}" "${kind}" > "logs/judge-${kind}.log" 2>&1
python3 rig/marks.py "${part}" > "${part}/marks.out" 2>&1
[[ ${kind} == lead ]] && python3 part3/triage.py part3 > part3/triage.out 2>&1
cd cold || exit 1
export KIMI_FAST=1 ALLOW_SHORT=1
python3 cold.py read "${kind}" > "../logs/cold-read-${kind}.log" 2>&1
MODELS=sonnet python3 cold.py effort "${kind}" > "../logs/cold-effort-${kind}.log" 2>&1
python3 cold.py quiz "${kind}" > "../logs/cold-quiz-${kind}.log" 2>&1
python3 cold.py table "${kind}" > "table-${kind}.out" 2>&1
echo "scored ${part} ${kind}"
