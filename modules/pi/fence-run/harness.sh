# shellcheck shell=bash
# Lays the harness's source out with yaml beside it, where node finds a
# package for a file by its real path, refusing a harness whose lock no
# longer locks the yaml given, by its version or by its tarball's hash,
# so the two can't drift apart unseen.
# Usage: harness.sh HARNESS YAML_TARBALL YAML_VERSION YAML_INTEGRITY OUT
set -o errexit
set -o nounset
set -o pipefail

harness=$1
yaml=$2
version=$3
integrity=$4
out=$5

lock=$harness/pnpm-lock.yaml
named="in modules/pi/fence-run/harness.nix"
reading="or, where only the lock's layout moved, mend how harness.sh reads it"

# The lock names the harness's own version of each package only in its
# importers, as a `version:` line two below the package's name. Another
# version of yaml locked for a package the harness uses isn't its own.
if ! sed -n '/^importers:/,/^packages:/p' "$lock" |
  grep -A2 -x '      yaml:' | grep -qx "        version: $version"; then
  printf '%s\n' "the harness's lock doesn't name yaml $version as its own:" \
    "name the version it locks, and that tarball's hash, $named," \
    "$reading" >&2
  exit 1
fi
# And each version's tarball among its packages, by the hash the fetch
# of the tarball given was held to.
if ! sed -n '/^packages:/,/^snapshots:/p' "$lock" |
  grep -A1 -x "  yaml@$version:" |
  grep -qxF "    resolution: {integrity: $integrity}"; then
  printf '%s\n' "the harness's lock doesn't lock yaml $version by the hash given:" \
    "name the hash it gives that version $named," \
    "$reading" >&2
  exit 1
fi
cp -r "$harness" "$out"
chmod -R u+w "$out"
mkdir -p "$out/node_modules/yaml"
tar -xzf "$yaml" -C "$out/node_modules/yaml" --strip-components=1
