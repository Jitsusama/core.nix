# shellcheck shell=bash
# Lays the harness's source out with yaml beside it, where node finds a
# package for a file by its real path, refusing a harness whose lock no
# longer locks the yaml given, by its version or by its tarball's hash,
# so the two can't drift apart unseen. Each refusal says what the lock
# does hold.
# Usage: harness.sh HARNESS YAML_TARBALL YAML_VERSION YAML_INTEGRITY OUT
# Needs awk, chmod, cp, find, grep, gzip, mkdir, rm, sed, sort and tar on
# its path, which a build's standard environment holds.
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
reading="Or, where only the lock's layout moved, mend how harness.sh reads it."

# What $1, lines of the lock, holds, each on a line of its own, or that
# it holds none.
held() {
  local line
  if [[ -z $1 ]]; then
    echo "  none"
    return
  fi
  while IFS= read -r line; do
    echo "  $line"
  done <<<"$1"
}

if [[ ! -f $lock ]]; then
  printf '%s\n' "the harness holds no pnpm-lock.yaml, so nothing locks the yaml named" \
    "$named." >&2
  exit 1
fi

# pnpm writes the lock as YAML documents, one for the pnpm it runs and
# then the harness's, each with importers and packages of its own. The
# harness's is what follows the last `---`, or the whole of a lock with
# none; a yaml the other document names is pnpm's, never the harness's.
own=$(awk '/^---$/ { document = ""; next }
  { document = document $0 "\n" }
  END { printf "%s", document }' "$lock")

# The lock names the harness's own version of each package only in its
# importers, as a `version:` line two below the package's name. Another
# version of yaml locked for a package the harness uses isn't its own.
locked=$(sed -n '/^importers:/,/^packages:/p' <<<"$own" |
  grep -A2 -x '      yaml:' | sed -n 's/^        version: //p' | sort -u) || true
if [[ $locked != "$version" ]]; then
  holds=$(held "$locked")
  printf '%s\n' "the harness's lock doesn't name yaml $version as its own; it names:" \
    "$holds" \
    "Name that version, and its tarball's hash, $named." \
    "$reading" >&2
  exit 1
fi
# And each version's tarball among its packages, by the hash the fetch
# of the tarball given was held to. pnpm writes the hash alone, or with
# where the tarball is fetched from after it; either is read.
hashes=$(sed -n '/^packages:/,/^snapshots:/p' <<<"$own" |
  grep -A1 -xF "  yaml@$version:" |
  sed -n 's/^    resolution: {integrity: \([^,}]*\)[,}].*$/\1/p' | sort -u) || true
if [[ $hashes != "$integrity" ]]; then
  holds=$(held "$hashes")
  printf '%s\n' "the harness's lock doesn't lock yaml $version by the hash given; it gives:" \
    "$holds" \
    "Name that hash $named." \
    "$reading" >&2
  exit 1
fi
# What the folder holds, into a folder made here: a harness given by a
# link would otherwise be laid as that link, and the folder it leads to
# written into below.
mkdir "$out"
cp -r "$harness/." "$out"
chmod -R u+w "$out"
# A harness read from a folder as it stands may hold packages its
# checkout ignores, and node takes one beside the file importing it
# before the yaml laid here, so none is kept, under the name in any
# case, as a disk that folds case reads them all as the one.
find "$out" -iname node_modules -prune -exec rm -rf {} +
mkdir -p "$out/node_modules/yaml"
tar -xzf "$yaml" -C "$out/node_modules/yaml" --strip-components=1
