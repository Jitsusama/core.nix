# shellcheck shell=bash
# Keeps the notes a hand laid for pi before a switch writes the declared
# ones over them (home.nix says why they are written over). A file a hand
# wrote there, neither a link nor the declared notes byte for byte, is
# moved beside itself as NOTES.laid-by-hand, the one already under that
# name numbered, and a line says where it went and how every session
# reads it again. A link, the declared bytes and no file are left alone.
# usage: keeps-notes.sh <pi's notes file> <the declared notes>
set -euo pipefail
notes=$1
declared=$2

if [ ! -f "$notes" ] || [ -L "$notes" ] || cmp -s "$notes" "$declared"; then
  exit 0
fi
mv --backup=numbered -- "$notes" "$notes.laid-by-hand"
echo "pi: the notes a hand laid at $notes aren't the declared ones, so they're kept at" \
  "$notes.laid-by-hand, where no session reads them. Say them in jitsusama.pi.notes" \
  "and every session reads them again, before the standard for writing to Joel." >&2
