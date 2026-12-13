# shellcheck shell=bash
# Asks the build's own script (harness.sh) to lay the harness with a yaml
# of a version its lock doesn't lock, and passes only where it refuses,
# lays nothing and says where the version is named.
# Usage: holds-yaml-to-the-lock.sh HARNESS_SH HARNESS YAML_TARBALL
set -o errexit
set -o nounset
set -o pipefail

script=$1
harness=$2
yaml=$3

laid=$TMPDIR/laid
said=$TMPDIR/said
status=0
bash "$script" "$harness" "$yaml" 0.0.0 "$laid" 2>"$said" || status=$?
if [[ $status -ne 1 ]]; then
  printf 'the build ended %s for a yaml its lock does not lock, saying:\n' "$status" >&2
  cat "$said" >&2
  exit 1
fi
if [[ -e $laid ]]; then
  echo "the build refused, yet laid the harness out" >&2
  exit 1
fi
if ! grep -q "no longer locks yaml 0.0.0: .*modules/pi/fence-run/harness.nix" "$said"; then
  echo "the refusal doesn't say where the version is named:" >&2
  cat "$said" >&2
  exit 1
fi
