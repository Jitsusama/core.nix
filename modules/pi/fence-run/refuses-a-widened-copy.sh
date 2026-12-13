# shellcheck shell=bash
# Passes only where copy-holds-what-loads.sh refuses a copy of the
# harness with a folder more at its top, ending 1 and saying the folder
# and where the copy is named, so its judging is seen to refuse. The
# widened copy holds a link to each thing at the harness's top, which
# the judging reads by name alone, and one folder of its own.
# Usage: refuses-a-widened-copy.sh JUDGE SOURCE
set -o errexit
set -o nounset
set -o pipefail

judge=$1
copy=$2
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

mkdir -p "$work/widened/tideline"
find "$copy" -mindepth 1 -maxdepth 1 -exec ln -s -t "$work/widened" {} +
status=0
bash "$judge" "$work/widened" 2>"$work/said" || status=$?
held="data lib package.json pnpm-lock.yaml scripts tideline"
if [[ $status -ne 1 ]] ||
  ! grep -qF "the copy holds at its top: $held" "$work/said" ||
  ! grep -qF "modules/pi/fence-run/harness.nix" "$work/said"; then
  echo "a copy with a folder more at its top ended $status, saying:" >&2
  cat "$work/said" >&2
  exit 1
fi
