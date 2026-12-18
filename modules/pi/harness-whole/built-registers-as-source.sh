# shellcheck shell=bash
# Holds that the extensions a harness built whole keeps built register
# with pi what their source registers: the same tools, commands, flags,
# shortcuts, renderers and handlers, by name and by count, or the build
# dropped, doubled or renamed one. registered.mjs beside this says what
# a folder's extensions register, under the loader of the pi it is given.
# It is asked of the harness by its manifest, which names what was
# built, and of the same harness under the manifest it had before the
# build, which names the source, laid in a folder of this run's over
# links to all else of it. The harness's own build asks it of plain pi,
# and the windowed build's checks of the pi a session runs, whose loader
# the host's patches change.
# Takes the node to run it on, registered.mjs, the folder of the pi whose
# loader reads them, the harness built whole, the manifest its source has, and a
# folder holding a `home` and a `tmp` for both to start in: one whose
# `tmp/jiti` holds what the harness's build made ahead turns nothing
# again.
set -euo pipefail
node=$1
registered=$2
pi=$3
harness=$4
manifest=$5
starts=$6

# registers WHICH FOLDER FROM: what the extensions pi finds in FOLDER
# register, into WHICH, having been read from under FROM. Bounded as a
# start is.
registers() {
  local ended=0
  HOME=$starts/home TMPDIR=$starts/tmp timeout -k 10 300 \
    "$node" "$registered" "$pi" "$2" >"$1" 2>"$1.errors" || ended=$?
  if [ "$ended" != 0 ] || ! grep -qF "extensions read from $3" "$1.errors"; then
    echo "the extensions pi finds in $2 were not all read from $3 (ended $ended), saying:" >&2
    tail -n 20 "$1.errors" >&2
    exit 1
  fi
}

mkdir unbuilt
for each in "$harness"/*; do
  case ${each##*/} in
    package.json | built) ;;
    *) ln -s "$each" unbuilt/ ;;
  esac
done
cp "$manifest" unbuilt/package.json
registers built.json "$harness" "$harness/built/extensions"
registers source.json "$PWD/unbuilt" "$PWD/unbuilt/extensions"
if ! diff source.json built.json >&2; then
  echo "the harness's built extensions register other than their source does, as above" \
    "(< source, > built)" >&2
  exit 1
fi
# The control: an answer that names no tool and no handler would be equal
# to another such, whatever was built.
if ! grep -q '"tools": \[$' built.json || ! grep -q '"handlers": {$' built.json; then
  echo "the harness's extensions are said to register no tool or no handler, so nothing here" \
    "can tell whether the built ones register what their source does" >&2
  exit 1
fi
