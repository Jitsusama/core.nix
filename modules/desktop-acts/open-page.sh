# shellcheck shell=bash
# What a node's act runs to open a page on the desktop its account is signed
# in at (README.md says why): it asks that session's niri to start xdg-open on
# the one address it is given, as a press in the launcher does, so the page
# opens in the account's browser, in a scope of its own, with the session's
# environment and none of whoever asked. The session's niri is the one
# desktop-session names.
# Its help and failures take the shape every command of ours does
# (docs/commands.md), by hand.

case "${1:-}" in
-h | --help)
  cat << 'EOF'
open-page  open a page in the browser of the desktop here

  What a node's act runs: the session's niri starts
  xdg-open on the address, as a press in the launcher
  does. It says the desktop was asked, not that the
  browser showed the page.

EXAMPLES
  open-page https://pages.example/notes

EXIT
  0   the desktop was asked to open it
  64  not one https address
  69  no one is signed in at this machine's desktop
EOF
  exit 0
  ;;
*) ;;
esac

if [ "$#" -ne 1 ] || [[ $1 != https://?* ]]; then
  printf '%s\n' "open-page takes one https address" \
    "  try  open-page --help" >&2
  exit 64
fi
address=$1

if ! socket=$(desktop-session 2> /dev/null); then
  echo "no one is signed in at this machine's desktop, so nothing was opened" >&2
  exit 69
fi
if ! said=$(NIRI_SOCKET=$socket niri msg action spawn -- xdg-open "$address" 2>&1); then
  printf '%s\n' "this machine's desktop didn't answer, so nothing was opened" "  $said" >&2
  exit 69
fi
printf 'asked the desktop here to open %s\n' "$address"
