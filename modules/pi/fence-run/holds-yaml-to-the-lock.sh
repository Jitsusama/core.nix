# shellcheck shell=bash
# Asks the build's own script (harness.sh) to lay a made-up harness whose
# lock is written as pnpm writes one: a document for the pnpm it runs,
# then the harness's own, which locks the yaml given as its own and
# another version for a package it uses; and as a pnpm that doesn't
# manage itself wrote one, the harness's document alone. The harness's
# yaml is locked in each layout pnpm writes a hash in, alone and with
# where its tarball is fetched from. It passes only where the script
# lays the harness with that yaml beside it and no package the folder
# held, at its top as a folder or a link or beside a library under the
# name in any case, the harness given as a folder or through a link,
# which it leaves as it was, and its yaml named by one importer or by
# two at the one version; and refuses, laying nothing and saying what
# the lock holds and where the version is named: the other version, the
# yaml's own under a hash the lock doesn't give it, a yaml the
# harness's document doesn't name or gives no hash, one two importers
# name at two versions, both said, and a harness with no lock.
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
elsewhere=$TMPDIR/elsewhere
# Packages its checkout ignores, beside libraries that could import
# them, one under a name a disk that folds case reads as the same.
mkdir -p "$harness/scripts/Node_Modules/yaml" "$harness/lib/node_modules/yaml" \
  "$elsewhere/other"
echo "export {};" >"$harness/scripts/kept.ts"
echo "{}" >"$harness/lib/node_modules/yaml/package.json"
echo "{}" >"$harness/scripts/Node_Modules/yaml/package.json"
echo "{}" >"$elsewhere/other/package.json"

# Gives the harness the packages an install leaves at its top, as $1: a
# folder of its own, or a link to one kept elsewhere, as a worktree's is.
installs() {
  rm -rf "$harness/node_modules"
  if [[ $1 == link ]]; then
    ln -s "$elsewhere" "$harness/node_modules"
  else
    cp -r "$elsewhere" "$harness/node_modules"
  fi
}

# pnpm's own document, which names the other version among its importers
# and gives the harness's version the other hash, so a reading of both
# documents as one takes the wrong yaml for the harness's or the wrong
# hash for the right one.
pnpms() {
  cat <<LOCK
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

LOCK
}

# The harness's document, its own yaml locked by the resolution $1 and
# named among its importers as $2, and by a second importer at the
# version $3 where one is given. It names the other version under a
# package's `yaml:` line outside its importers, a shape pnpm doesn't
# write today, there so a reading not held to the importers fails here.
owns() {
  cat <<LOCK
lockfileVersion: '9.0'

importers:

  .:
    dependencies:
      $2:
        specifier: ^$version
        version: $version
LOCK
  if [[ -n ${3-} ]]; then
    cat <<LOCK

  beside:
    dependencies:
      yaml:
        specifier: ^$3
        version: $3
LOCK
  fi
  cat <<LOCK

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

# Writes the made-up lock in $1 documents, two as pnpm writes it today
# and one as it did, its own yaml locked by the resolution $2 and named
# among its importers as $3, or as yaml, a second importer naming it at
# the version $4 where one is given.
locks() {
  local lock=$harness/pnpm-lock.yaml
  : >"$lock"
  if [[ $1 == two ]]; then
    {
      echo "---"
      pnpms
      echo "---"
    } >>"$lock"
  fi
  owns "$2" "${3-yaml}" "${4-}" >>"$lock"
}

# Whether the script, asked for yaml $1 by the hash $2, refuses in the
# words $3, saying the lock holds $4 on a line of its own, where one is
# given, and laying nothing.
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
  if [[ -n ${4-} ]] && ! grep -qxF "  $4" "$said"; then
    echo "the refusal of yaml $1 by $2 doesn't say the lock holds $4:" >&2
    cat "$said" >&2
    return 1
  fi
}

fetched="tarball: https://registry.example/yaml/-/yaml-$version.tgz"
alone="{integrity: $integrity}"
# Each lock the script must read: how many documents it has, how the
# harness's yaml is locked, and what the folder holds at its top.
while read -r documents installed resolution <&3; do
  locks "$documents" "$resolution"
  installs "$installed"
  laid=$TMPDIR/laid
  rm -rf "$laid"
  # The harness itself as its packages are: a folder, or a link to it.
  given=$harness
  if [[ $installed == link ]]; then
    given=$TMPDIR/led
    ln -sfn "$harness" "$given"
  fi
  bash "$script" "$given" "$yaml" "$version" "$integrity" "$laid"
  if [[ ! -f $laid/scripts/kept.ts || ! -f $laid/node_modules/yaml/package.json ]]; then
    echo "the build laid no harness with yaml beside it for a lock of $documents" \
      "saying $resolution" >&2
    exit 1
  fi
  beside=("$laid"/node_modules/*)
  if [[ -L $laid/node_modules || ${beside[*]} != "$laid/node_modules/yaml" ]]; then
    echo "the build kept the packages the folder held at its top, as a $installed:" \
      "${beside[*]}" >&2
    exit 1
  fi
  if [[ -e $elsewhere/yaml ]]; then
    echo "the build laid its yaml through the folder's link, into the packages it led to" >&2
    exit 1
  fi
  if [[ -e $laid/lib/node_modules || -e $laid/scripts/Node_Modules ]]; then
    echo "the build kept a package the folder held beside a library, before its yaml" >&2
    exit 1
  fi
  refuses "$other" "$otherIntegrity" "doesn't name yaml $other as its own" "$version"
  refuses "$version" "$otherIntegrity" "doesn't lock yaml $version by the hash given" \
    "$integrity"
  if [[ -L $given ]]; then
    if [[ ! -d $harness/lib/node_modules || ! -e $harness/node_modules ]]; then
      echo "the build wrote into the folder a harness given through a link leads to" >&2
      exit 1
    fi
    if [[ -L $laid ]]; then
      echo "the build laid a harness given through a link as that link" >&2
      exit 1
    fi
  fi
done 3<<CASES
two folder $alone
two link {integrity: $integrity, $fetched}
one folder $alone
CASES

# A lock that holds nothing to say is refused as one that says another
# thing, in the same words: its own document naming no yaml, though
# pnpm's does, and its yaml given no hash.
locks two "$alone" not-yaml
refuses "$version" "$integrity" "doesn't name yaml $version as its own" none
locks two "{$fetched}"
refuses "$version" "$integrity" "doesn't lock yaml $version by the hash given" none

# Two importers naming yaml at the one version name one yaml, which is
# laid; at two versions the harness has no one yaml of its own, and the
# refusal says both, each on a line of its own.
locks two "$alone" yaml "$version"
rm -rf "$TMPDIR/laid"
bash "$script" "$harness" "$yaml" "$version" "$integrity" "$TMPDIR/laid"
if [[ ! -f $TMPDIR/laid/node_modules/yaml/package.json ]]; then
  echo "the build laid no yaml for a lock whose two importers name the one version" >&2
  exit 1
fi
locks two "$alone" yaml "$other"
refuses "$version" "$integrity" "doesn't name yaml $version as its own" "$version"
refuses "$version" "$integrity" "doesn't name yaml $version as its own" "$other"
refuses "$other" "$otherIntegrity" "doesn't name yaml $other as its own" "$other"
rm "$harness/pnpm-lock.yaml"
refuses "$version" "$integrity" "holds no pnpm-lock.yaml"
