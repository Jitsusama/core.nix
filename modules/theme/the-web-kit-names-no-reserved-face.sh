#!/usr/bin/env bash
# The body of the-web-kit-names-no-reserved-face: each of the kit's mono
# cuts is named Site Mono and spells no reserved name, and fonts.py refuses
# a rename that would leave one behind, one of a family the font isn't, and
# one written without its new name. It takes the python holding fontTools,
# fonts.py, the kit, Monaspace's Neon face to cut, and the reserved names,
# comma-separated.
#
#   the-web-kit-names-no-reserved-face.sh <python> <fonts.py> <kit> <neon.ttf> <names>
set -euo pipefail

python=$1
fonts=$2
kit=$3
neon=$4
reserved=$5

for face in monaspace monaspace-italic; do
  "$python" "$fonts" --names "$kit/fonts/$face.woff2" 'Site Mono' "$reserved"
done

said=$(mktemp)
cut=$(mktemp -d)/cut.woff2
refused() {
  if "$python" "$fonts" "$neon" "$cut" U+0020-007E "$@" 2>"$said"; then
    echo "A cut with $* was let through."
    exit 1
  fi
  cat "$said"
}
refused '--rename=Neon=Site Mono' "--reserved=$reserved"
refused '--rename=Monaspace Xenon=Site Mono'
refused '--rename=Monaspace Neon'
