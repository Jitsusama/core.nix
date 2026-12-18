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
# folder holding a `home` and a `tmp` for both to start in, whose
# `tmp/jiti` holds what the harness's build made ahead. Neither load may
# write a file there: the harness keeps its source made ahead as well as
# what it built, for the pis started on an extension's source by its
# path, and a file a load writes is one the build no longer made ahead,
# which each such pi would turn again at every start, unsaid. Every file
# there is dated long ago first, so one written is told by its date
# however soon after it was written; and last comes the control, a load
# of an extension nobody made ahead, which must leave a file there, or
# these loads keep what they turn elsewhere and wrote nothing for that.
set -euo pipefail
node=$1
registered=$2
pi=$3
harness=$4
manifest=$5
starts=$6

# registers WHICH FOLDER FROM: what the extensions pi finds in FOLDER
# register, into WHICH, having been read from FROM and nowhere else:
# the folder's whole name, since the built extensions' folder ends in
# the source's. Bounded as a start is.
registers() {
  local ended=0 from
  HOME=$starts/home TMPDIR=$starts/tmp timeout -k 10 300 \
    "$node" "$registered" "$pi" "$2" >"$1" 2>"$1.errors" || ended=$?
  if [ "$ended" != 0 ]; then
    echo "the load of the extensions pi finds in $2 ended $ended (124 is five minutes" \
      "passed), saying:" >&2
    tail -n 20 "$1.errors" >&2
    exit 1
  fi
  from=$(sed -n 's/^harness-registered: [0-9]* extensions read from //p' "$1.errors")
  if [ "$from" != "$3" ]; then
    echo "the extensions pi finds in $2 were read from «$from», not from $3 alone, so" \
      "this compares other files than the built ones and their source" >&2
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
made=$(ls -A "$starts/tmp/jiti" 2>/dev/null) || true
if [ -z "$made" ]; then
  echo "$starts/tmp/jiti holds nothing made ahead, so every file would be turned here and" \
    "nothing could tell which the build left out" >&2
  exit 1
fi
find "$starts/tmp/jiti" -exec touch -d 1980-01-01 {} +
registers built.json "$harness" "$harness/built/extensions"
registers source.json "$PWD/unbuilt" "$PWD/unbuilt/extensions"
if ! diff source.json built.json >&2; then
  echo "the harness's built extensions register other than their source does, as above" \
    "(< source, > built)" >&2
  exit 1
fi
turned=$(find "$starts/tmp/jiti" -type f -newermt 1981-01-01)
if [ -n "$turned" ]; then
  echo "pi's loader turned these files as the built extensions and their source loaded," \
    "each one the harness's build did not make ahead or made as this loader doesn't take:" >&2
  echo "$turned" >&2
  exit 1
fi
mkdir never-made-ahead
printf 'export default function neverMadeAhead() {}\n' >never-made-ahead/index.ts
HOME=$starts/home TMPDIR=$starts/tmp timeout -k 10 300 \
  "$node" "$registered" "$pi" "$PWD/never-made-ahead/index.ts" >control.json 2>control.errors ||
  true
turned=$(find "$starts/tmp/jiti" -type f -newermt 1981-01-01)
if [ -z "$turned" ]; then
  echo "a load of an extension nobody made ahead left no file in $starts/tmp/jiti, so" \
    "nothing here can tell whether the harness's loads turned a file; it said:" >&2
  tail -n 20 control.errors >&2
  exit 1
fi
# The control: an answer that names no tool and no handler would be equal
# to another such, whatever was built.
if ! grep -q '"tools": \[$' built.json || ! grep -q '"handlers": {$' built.json; then
  echo "the harness's extensions are said to register no tool or no handler, so nothing here" \
    "can tell whether the built ones register what their source does" >&2
  exit 1
fi
