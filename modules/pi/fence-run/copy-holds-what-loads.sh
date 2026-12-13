# shellcheck shell=bash
# Passes only where the copy of the harness the store's programs are
# laid from holds what harness.nix says they can load, and nothing else
# at its top: a copy widened back to the whole folder would move every
# home that holds pi-fence with a word changed in a skill.
# Usage: copy-holds-what-loads.sh SOURCE
set -o errexit
set -o nounset
set -o pipefail

copy=$1

want="data lib package.json pnpm-lock.yaml scripts "
held=$(find "$copy" -mindepth 1 -maxdepth 1 -printf '%f\n' | LC_ALL=C sort | tr '\n' ' ')
if [[ $held != "$want" ]]; then
  echo "the copy holds: $held" >&2
  echo "where the programs load: $want" >&2
  exit 1
fi
