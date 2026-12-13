# shellcheck shell=bash
# Asks the build's own script (harness.sh) to lay a made-up harness whose
# lock locks the yaml given as its own and another version for a package
# it uses. It passes only where the script lays the harness with that
# yaml beside it, and refuses, laying nothing and saying where the
# version is named, both the other version and the yaml's own under a
# hash the lock doesn't give it.
# Usage: holds-yaml-to-the-lock.sh HARNESS_SH YAML_TARBALL VERSION INTEGRITY
set -o errexit
set -o nounset
set -o pipefail

script=$1
yaml=$2
version=$3
integrity=$4

other=0.0.1
otherIntegrity=sha512-another
harness=$TMPDIR/harness
mkdir -p "$harness/scripts"
echo "export {};" >"$harness/scripts/kept.ts"
cat >"$harness/pnpm-lock.yaml" <<LOCK
lockfileVersion: '9.0'

importers:

  .:
    dependencies:
      yaml:
        specifier: ^$version
        version: $version

packages:

  yaml@$other:
    resolution: {integrity: $otherIntegrity}

  yaml@$version:
    resolution: {integrity: $integrity}

snapshots:

  yaml@$other: {}

  yaml@$version: {}
LOCK

# Whether the script, asked for yaml $1 by the hash $2, refuses in the
# words $3, laying nothing.
refuses() {
  local laid=$TMPDIR/refused said=$TMPDIR/said status=0
  bash "$script" "$harness" "$yaml" "$1" "$2" "$laid" 2>"$said" || status=$?
  if [[ $status -ne 1 ]]; then
    printf 'the build ended %s for yaml %s by %s, saying:\n' "$status" "$1" "$2" >&2
    cat "$said" >&2
    return 1
  fi
  if [[ -e $laid ]]; then
    echo "the build refused yaml $1 by $2, yet laid the harness out" >&2
    return 1
  fi
  if ! grep -qF "$3" "$said" || ! grep -qF "modules/pi/fence-run/harness.nix" "$said"; then
    echo "the refusal of yaml $1 by $2 doesn't say what failed and where it is named:" >&2
    cat "$said" >&2
    return 1
  fi
}

laid=$TMPDIR/laid
bash "$script" "$harness" "$yaml" "$version" "$integrity" "$laid"
if [[ ! -f $laid/scripts/kept.ts || ! -f $laid/node_modules/yaml/package.json ]]; then
  echo "the build laid no harness with yaml beside it for the yaml its lock locks" >&2
  exit 1
fi
refuses "$other" "$otherIntegrity" "doesn't name yaml $other as its own"
refuses "$version" "$otherIntegrity" "doesn't lock yaml $version by the hash given"
