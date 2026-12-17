# shellcheck shell=bash
# Holds that pi as a session runs it takes what the harness's build made
# ahead for its loader: started on a copy of the harness's `.jiti`, every
# file of it dated long ago, it loads every extension and writes no file
# there. The harness's own build holds this of plain pi alone, and a room's
# session runs the windowed build, whose loader the host's patches change:
# one that came to name or mark what it keeps another way would pass every
# other check and turn the whole harness again at every start, unsaid.
# The control comes first: started with an empty temporary folder, this pi
# keeps there what it turns, so a pi that loads no harness for these words,
# or keeps what it turns elsewhere, fails here rather than passing by
# writing nothing.
# Takes the pi to start and the harness built whole.
set -euo pipefail
pi=$1
harness=$2

# starts WHICH: pi on the harness with WHICH's home and temporary folder,
# bounded, failing where it ends badly or loaded less than all of it.
starts() {
  local ended=0
  HOME=$PWD/$1/home TMPDIR=$PWD/$1/tmp PI_SKIP_VERSION_CHECK=1 \
    timeout -k 10 300 "$pi" --offline -e "$harness" --help >"$1/said" 2>"$1/errors" || ended=$?
  if [ "$ended" != 0 ]; then
    echo "pi, started $1 with the harness, ended $ended (124 is five minutes passed), saying:" >&2
    tail -n 20 "$1/errors" >&2
    exit 1
  fi
  if grep -F 'Failed to load extension' "$1/errors" >&2; then
    echo "pi, started $1 with the harness, could not load all of it" >&2
    exit 1
  fi
}

mkdir -p cold/home cold/tmp warm/home warm/tmp
starts cold
kept=$(ls -A cold/tmp/jiti 2>/dev/null) || kept=
if [ -z "$kept" ]; then
  echo "pi, started with the harness and an empty temporary folder, kept nothing in its jiti" \
    "folder, so nothing here can tell whether it reads what was made ahead" >&2
  exit 1
fi
cp -rT --no-preserve=mode "$harness/.jiti" warm/tmp/jiti
find warm/tmp/jiti -exec touch -d 1980-01-01 {} +
starts warm
written=$(find warm/tmp/jiti -type f -newermt 1981-01-01)
if [ -n "$written" ]; then
  echo "pi as a session runs it wrote these files though what was made ahead for its loader" \
    "lay in its jiti folder, each one made as its loader doesn't take:" >&2
  echo "$written" >&2
  exit 1
fi
