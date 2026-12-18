# shellcheck shell=bash
# What the session's niri starts for copy-text: it puts the text a file
# holds on the session's clipboard as plain text, then takes the file away
# whether or not the clipboard took it, so the text stays in no file.
# Started by niri, it has the session's display, which copy-text has not.
# Its help and failures take the shape every command of ours does
# (docs/commands.md), by hand.

case "${1:-}" in
-h | --help)
  cat << 'EOF'
copy-held  put a file's text on this session's clipboard

  What niri starts for copy-text: the file's text is
  held as the clipboard's, as plain text, and the file
  is taken away.

EXAMPLES
  copy-held /run/user/1000/copy-text.a1b2c3d4

EXIT
  0   the clipboard holds it and the file is gone
  64  not one file
EOF
  exit 0
  ;;
*) ;;
esac

if [ "$#" -ne 1 ] || [ ! -f "$1" ]; then
  printf '%s\n' "copy-held takes one file" \
    "  try  copy-held --help" >&2
  exit 64
fi

status=0
wl-copy --type text/plain < "$1" || status=$?
rm -f -- "$1"
exit "$status"
