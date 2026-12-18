# shellcheck shell=bash
# What a node's act runs to open a page on the desktop its account is signed
# in at (README.md says why): it asks that session's niri to start xdg-open on
# the one address it is given, as a press in the launcher does, so the page
# opens in the account's browser, in a scope of its own, with the session's
# environment and none of whoever asked. The session's niri is the one
# desktop-session names. A Mac has no niri, and its node is its account's own
# agent in the account's desktop session: its build names macOS' opener
# (`opener`, set ahead of this text by open-page-mac.nix and left empty by
# open-page.nix), which is started on the address as it stands, as a click on
# a link there starts it. Its node has held the address to the machine's
# hosts already; where the machine names the shapes a path may take too,
# this holds the address to those, since on many hosts another path or a
# query makes of a page a download or an act.
# Its help and failures take the shape every command of ours does
# (docs/commands.md), by hand.

case "${1:-}" in
-h | --help)
  cat << 'EOF'
open-page  open a page in the browser of the desktop here

  What a node's act runs: the session's niri starts
  xdg-open on the address, as a press in the launcher
  does, and a Mac starts its own open on it. It says
  the desktop was asked, not that the browser showed
  the page.

  --path SHAPE  open only an address whose whole path
                is of this shape, an extended regular
                expression, or of another SHAPE named;
                such an address has no query, no
                escape and no part that is dots

EXAMPLES
  open-page https://pages.example/notes
  open-page --path '/n/[0-9]+' https://pages.example/n/12

EXIT
  0   the desktop was asked to open it
  64  not one https address, or one of no shape named
  69  no one is signed in at this machine's desktop,
      or the desktop didn't answer
EOF
  exit 0
  ;;
*) ;;
esac

shapes=()
while [ "$#" -ge 2 ] && [ "$1" = --path ]; do
  shapes+=("$2")
  shift 2
done
if [ "$#" -ne 1 ] || [[ $1 != https://?* ]]; then
  printf '%s\n' "open-page takes one https address" \
    "  try  open-page --help" >&2
  exit 64
fi
address=$1

# Whether the address is of a shape named. A browser keeps what follows
# `#` to itself, so the path ends there. It folds a part that is dots
# into the parts beside it, reads `\` as `/` and undoes an escape, so a
# path holding any is not the one it would ask for, and is of no shape.
shaped() {
  local rest path shape
  rest=${address#https://}
  rest=${rest%%#*}
  [[ $rest != *[?%\\]* ]] || return 1
  path=/
  [[ $rest != */* ]] || path=/${rest#*/}
  [[ ! $path =~ (^|/)\.\.?(/|$) ]] || return 1
  for shape in "${shapes[@]}"; do
    [[ ! $path =~ ^($shape)$ ]] || return 0
  done
  return 1
}
if [ "${#shapes[@]}" -gt 0 ] && ! shaped; then
  printf '%s\n' "this machine's desktop opens no page of that shape, so nothing was opened" \
    "  it opens a path of a shape its machine names, with no query and no escape" >&2
  exit 64
fi

if [ -n "${opener:-}" ]; then
  # A word that opens with a dash would be an option of the opener's: the
  # address opens with https, so it is none.
  if ! said=$("$opener" "$address" 2>&1); then
    printf '%s\n' "this machine's desktop didn't answer, so nothing was opened" "  $said" >&2
    exit 69
  fi
  printf 'asked the desktop here to open %s\n' "$address"
  exit 0
fi

if ! socket=$(desktop-session 2> /dev/null); then
  echo "no one is signed in at this machine's desktop, so nothing was opened" >&2
  exit 69
fi
if ! said=$(NIRI_SOCKET=$socket niri msg action spawn -- xdg-open "$address" 2>&1); then
  printf '%s\n' "this machine's desktop didn't answer, so nothing was opened" "  $said" >&2
  exit 69
fi
printf 'asked the desktop here to open %s\n' "$address"
