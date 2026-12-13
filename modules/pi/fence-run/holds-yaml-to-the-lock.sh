# shellcheck shell=bash
# Asks the build's own script (harness.sh) to lay a made-up harness whose
# lock is written as pnpm writes one: a document for the pnpm it runs,
# then the harness's own, which locks the yaml given as its own and
# another version for a package it uses. The harness's yaml is locked in
# each layout pnpm writes a hash in, alone and with where its tarball is
# fetched from. It passes only where the script lays the harness with
# that yaml beside it and no package the folder held, and refuses,
# laying nothing and saying what the lock holds and where the version
# is named, both the other version and the yaml's own under a hash the
# lock doesn't give it.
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
# A package its checkout ignores, beside a library that could import it.
mkdir -p "$harness/scripts" "$harness/lib/node_modules/yaml"
echo "export {};" >"$harness/scripts/kept.ts"
echo "{}" >"$harness/lib/node_modules/yaml/package.json"

# Writes the made-up lock, its own yaml locked by the resolution $1.
# pnpm's document names the other version among its importers and gives
# the harness's version the other hash, so a reading of both documents
# as one takes the wrong yaml for the harness's or the wrong hash for
# the right one. The harness's document names the other version under a
# package's `yaml:` line outside its importers, a shape pnpm doesn't
# write today, there so a reading not held to the importers fails here.
locks() {
  cat >"$harness/pnpm-lock.yaml" <<LOCK
---
lockfileVersion: '9.0'

importers:

  .:
    configDependencies: {}
    packageManagerDependencies:
      yaml:
        specifier: $other
        version: $other

packages:

  yaml@$version:
    resolution: {integrity: $otherIntegrity}

snapshots:

  yaml@$version: {}

---
lockfileVersion: '9.0'

importers:

  .:
    dependencies:
      yaml:
        specifier: ^$version
        version: $version

packages:

  uses-yaml@1.0.0:
    resolution: {integrity: sha512-uses}
    peerDependenciesMeta:
      yaml:
        version: $other

  yaml@$other:
    resolution: {integrity: $otherIntegrity}

  yaml@$version:
    resolution: $1

snapshots:

  uses-yaml@1.0.0:
    dependencies:
      yaml: $other

  yaml@$other: {}

  yaml@$version: {}
LOCK
}

# Whether the script, asked for yaml $1 by the hash $2, refuses in the
# words $3, saying the lock holds $4 on a line of its own and laying
# nothing.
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
  if ! grep -qxF "  $4" "$said"; then
    echo "the refusal of yaml $1 by $2 doesn't say the lock holds $4:" >&2
    cat "$said" >&2
    return 1
  fi
}

fetched="tarball: https://registry.example/yaml/-/yaml-$version.tgz"
for resolution in "{integrity: $integrity}" "{integrity: $integrity, $fetched}"; do
  locks "$resolution"
  laid=$TMPDIR/laid
  rm -rf "$laid"
  bash "$script" "$harness" "$yaml" "$version" "$integrity" "$laid"
  if [[ ! -f $laid/scripts/kept.ts || ! -f $laid/node_modules/yaml/package.json ]]; then
    echo "the build laid no harness with yaml beside it for a lock saying $resolution" >&2
    exit 1
  fi
  if [[ -e $laid/lib/node_modules ]]; then
    echo "the build kept a package the folder held beside a library, before its yaml" >&2
    exit 1
  fi
  refuses "$other" "$otherIntegrity" "doesn't name yaml $other as its own" "$version"
  refuses "$version" "$otherIntegrity" "doesn't lock yaml $version by the hash given" \
    "$integrity"
done
