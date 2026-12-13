# shellcheck shell=bash
# Passes only where the copy of the harness the store's programs are
# laid from holds, at its top, the folders and files harness.nix names
# and nothing else: a copy widened back to the whole folder would move
# every home that holds pi-fence with a word changed in a skill. It
# holds the copy's top alone. What lies under those folders it doesn't
# judge, and the package's name and lock are kept though neither
# program loads them, the lock for the build to hold yaml to.
# Usage: copy-holds-what-loads.sh SOURCE
set -o errexit
set -o nounset
set -o pipefail

copy=$1

want="data lib package.json pnpm-lock.yaml scripts "
held=$(find "$copy" -mindepth 1 -maxdepth 1 -printf '%f\n' | LC_ALL=C sort | tr '\n' ' ')
if [[ $held != "$want" ]]; then
  printf '%s\n' "the copy holds at its top: $held" \
    "where this check holds it to: $want" \
    "A copy widened by mistake is mended in modules/pi/fence-run/harness.nix." \
    "One a program now needs more of is said there with why, and this list," \
    "in modules/pi/fence-run/copy-holds-what-loads.sh, follows it." >&2
  exit 1
fi
