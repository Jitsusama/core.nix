# shellcheck shell=bash
# Checks the places the harness lets a look name are those mycelium-link
# lists as opened, a line each in the harness's order, and no other. A
# harness list read as empty fails, so the check can't pass by having
# found nothing to compare.
# usage: the-launcher-opens-each-place-a-look-may-name.sh
#   <the harness's looks/target.ts> <mycelium-link's places.txt>
set -euo pipefail

target=$1
listed=$2
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

sed -n '/^const LAUNCHER_PLACES = \[$/,/^\] as const;$/p' "$target" |
  sed -n 's/^\t"\(.*\)",$/\1/p' > "$work/harness"
if ! [ -s "$work/harness" ]; then
  echo "No place was read from the harness's LAUNCHER_PLACES."
  exit 1
fi
if ! diff "$work/harness" "$listed"; then
  echo "The harness's places a look may name (<) aren't those mycelium-link lists (>)."
  exit 1
fi
