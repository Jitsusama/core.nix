#!/usr/bin/env bash
# The body of the-web-kit-names-no-reserved-face: each of the kit's mono
# cuts is named Site Mono and spells no reserved name, and its sheet names no
# face by one, neither in a font-family nor in --mono, the name sites set.
# Each of Monaspace's five faces, cut upright and slanted as the kit cuts
# them and renamed, reads back as Site Mono, keeps its kept records as
# released and spells its PostScript names without a space. On Neon, a
# read-back refuses the face as released in any case, and fonts.py refuses
# each bad cut with its own message, so a crash can't pass for a refusal.
# It takes the python holding fontTools, fonts.py, the records check, the
# kit, Monaspace's folder of faces, and the reserved names, comma-separated.
#
#   the-web-kit-names-no-reserved-face.sh <python> <fonts.py> <records.py> <kit> <faces> <names>
set -euo pipefail

if (($# != 6)); then
  echo "the check takes 6 arguments, given $#: $*"
  exit 1
fi
python=$1
fonts=$2
records=$3
kit=$4
faces=$5
reserved=$6
neon="$faces/Monaspace Neon Var.ttf"

for face in monaspace monaspace-italic; do
  "$python" "$fonts" --names "$kit/fonts/$face.woff2" 'Site Mono' "$reserved"
done

if grep -inE "(font-family|--mono):[^;]*(${reserved//,/|})" "$kit/theme.css"; then
  echo "theme.css names a face by a reserved name."
  exit 1
fi
if ! grep -qF 'font-family: "Site Mono";' "$kit/theme.css"; then
  echo "theme.css names no face Site Mono."
  exit 1
fi
if ! grep -qF -- '--mono: "Site Mono",' "$kit/theme.css"; then
  echo "theme.css's --mono doesn't ask for Site Mono first."
  exit 1
fi

work=$(mktemp -d)
said=$work/said
cut=$work/cut.woff2

for subfamily in Argon Krypton Neon Radon Xenon; do
  face="$faces/Monaspace $subfamily Var.ttf"
  for slant in 0 -11; do
    "$python" "$fonts" "$face" "$cut" U+0020-007E \
      "--rename=Monaspace $subfamily=Site Mono" "--reserved=$reserved" wdth=100 "slnt=$slant"
    # The trailing comma is meant: an empty word must not flag every record.
    "$python" "$fonts" --names "$cut" 'Site Mono' "$reserved,"
    "$python" "$records" "$fonts" "$face" "$cut"
  done
done

# Each refusal must exit 1 and say why, not merely fail; a traceback exits
# 1 too, so one never counts. Why is given as one or more lines, each of
# which the refusal must say.
refused() {
  local says=$1
  shift
  local status=0
  "$python" "$fonts" "$@" 2>"$said" || status=$?
  local phrase
  local missed=""
  while IFS= read -r phrase; do
    grep -qF -- "$phrase" "$said" || missed=$phrase
  done <<<"$says"
  if [[ $status -ne 1 ]] || [[ -n $missed ]] || grep -qF Traceback "$said"; then
    echo "fonts.py $* exited $status, not refusing with \"$says\":"
    cat "$said"
    exit 1
  fi
  cat "$said"
}
refused "not 'Site Mono'" --names "$neon" 'Site Mono' ''
refused 'still names a reserved word' --names "$neon" 'Monaspace' "$reserved"
refused 'still names a reserved word' --names "$neon" 'Monaspace' 'MONASPACE'
refused $'still names a reserved word in name records\nif the licence keeps the record, add its ID to KEPT' \
  "$neon" "$cut" U+0020-007E '--rename=Neon=Site Mono' "--reserved=$reserved"
refused 'so the rename would miss it' "$neon" "$cut" U+0020-007E \
  '--rename=Monaspace Xenon=Site Mono'
# A face that isn't there proves the flags are refused before the font is
# read: read first, it would end in a traceback.
missing=$work/missing.ttf
refused 'a rename is written --rename=OLD=NEW' "$missing" "$cut" U+0020-007E \
  '--rename=Monaspace Neon'
refused 'a cut takes one rename, not 2' "$missing" "$cut" U+0020-007E \
  '--rename=Monaspace Neon=Site Mono' '--rename=Site Mono=Site Mono'
refused 'a rename is written --rename=OLD=NEW' "$missing" "$cut" U+0020-007E \
  '--rename= =Site Mono'
refused 'no rename to replace them' "$missing" "$cut" U+0020-007E \
  "--reserved=$reserved"
refused 'an axis is written tag=value' "$missing" "$cut" U+0020-007E wdth
refused 'no such flag: --reserve=Monaspace' "$missing" "$cut" U+0020-007E \
  '--rename=Monaspace Neon=Site Mono' '--reserve=Monaspace'
