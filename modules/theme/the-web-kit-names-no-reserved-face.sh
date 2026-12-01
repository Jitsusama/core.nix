#!/usr/bin/env bash
# The body of the-web-kit-names-no-reserved-face: each of the kit's mono
# cuts is named Site Mono and spells no reserved name, and its sheet names no
# face by one. On a fixture face, Monaspace's Neon, a renamed cut keeps its
# kept records as released, a read-back refuses the face as released in any
# case, and fonts.py refuses each bad cut with its own message, so a crash
# can't pass for a refusal. It takes the python holding fontTools, fonts.py,
# the kit, the Neon face, and the reserved names, comma-separated.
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

if grep -inE "font-family:[^;]*(${reserved//,/|})" "$kit/theme.css"; then
  echo "theme.css names a face by a reserved name."
  exit 1
fi
if ! grep -qF 'font-family: "Site Mono";' "$kit/theme.css"; then
  echo "theme.css names no face Site Mono."
  exit 1
fi

work=$(mktemp -d)
said=$work/said
cut=$work/cut.woff2

"$python" "$fonts" "$neon" "$cut" U+0020-007E \
  '--rename=Monaspace Neon=Site Mono' "--reserved=$reserved"
"$python" "$fonts" --names "$cut" 'Site Mono' "$reserved,"
"$python" - "$neon" "$cut" <<'PYTHON'
import sys

from fontTools.ttLib import TTFont

KEPT = {0, 7, 8, 9, 10, 11, 12, 13, 14}


def kept(path):
    return {
        (r.nameID, r.platformID, r.platEncID, r.langID): r.toUnicode()
        for r in TTFont(path)["name"].names
        if r.nameID in KEPT
    }


released, cut = kept(sys.argv[1]), kept(sys.argv[2])
if not released or released != cut:
    sys.exit(f"the cut changed its kept records: {sorted(set(released.items()) ^ set(cut.items()))}")
PYTHON

# Each refusal must exit 1 and say why, not merely fail.
refused() {
  local says=$1
  shift
  local status=0
  "$python" "$fonts" "$@" 2>"$said" || status=$?
  if [[ $status -ne 1 ]] || ! grep -qF "$says" "$said"; then
    echo "fonts.py $* exited $status, not refusing with \"$says\":"
    cat "$said"
    exit 1
  fi
  cat "$said"
}
refused 'still names a reserved word' --names "$neon" 'Monaspace' "$reserved"
refused 'still names a reserved word' --names "$neon" 'Monaspace' 'MONASPACE'
refused 'still names a reserved word' "$neon" "$cut" U+0020-007E \
  '--rename=Neon=Site Mono' "--reserved=$reserved"
refused 'so the rename would miss it' "$neon" "$cut" U+0020-007E \
  '--rename=Monaspace Xenon=Site Mono'
refused 'a rename is written --rename=OLD=NEW' "$neon" "$cut" U+0020-007E \
  '--rename=Monaspace Neon'
refused 'a rename is written --rename=OLD=NEW' "$neon" "$cut" U+0020-007E \
  '--rename= =Site Mono'
refused 'no rename to replace them' "$neon" "$cut" U+0020-007E \
  "--reserved=$reserved"
refused 'an axis is written tag=value' "$neon" "$cut" U+0020-007E wdth
