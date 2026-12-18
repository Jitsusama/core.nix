#!/usr/bin/env bash
# Lay the trees for the "run the gate" pieces: for each of the trial's four harness
# tasks, the merged change with its tests (the gate is green) and the same with one
# source file put back to what it was before the change (the gate fails as it would on
# a change that missed that file). Each tree is a sparse checkout of `harness/` alone,
# with its packages installed from the machine's store, offline.
#
# Usage: gate_prep.sh <tasks-folder> <trees-folder>
#   tasks-folder  holds h1..h4, each with `solution/` (the trial's rig lays them)
set -o errexit -o nounset -o pipefail
tasks=$1
trees=$2
declare -A broken=(
  [h1]=harness/lib/mesh/sense-watch.ts
  [h2]=harness/extensions/quest-workflow/lifecycle.ts
  [h3]=harness/lib/core/work/carry.ts
  [h4]=harness/lib/internal/quest/documents/plan-drift.ts
)
mkdir -p "${trees}"
for task in h1 h2 h3 h4; do
  for state in good bad; do
    tree=${trees}/${task}-${state}
    [[ -d ${tree}/harness/node_modules ]] && continue
    rm -rf "${tree}"
    git clone -q --no-checkout "${tasks}/${task}/solution" "${tree}"
    git -C "${tree}" remote remove origin
    git -C "${tree}" sparse-checkout set harness
    git -C "${tree}" checkout -q -B task HEAD
    if [[ ${state} == bad ]]; then
      git -C "${tree}" show "HEAD^1:${broken[${task}]}" >"${tree}/${broken[${task}]}"
    fi
    (cd "${tree}/harness" && pnpm install --frozen-lockfile --offline >/dev/null 2>&1)
    echo "${tree} laid"
  done
done
