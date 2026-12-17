# shellcheck shell=bash
# What a node's act runs to open a page on the desktop its account is signed
# in at (README.md says why): it asks that session's niri to start xdg-open on
# the one address it is given, as a press in the launcher does, so the page
# opens in the account's browser, in a scope of its own, with the session's
# environment and none of whoever asked. An act hands its command no
# environment, so the session's niri is found by its socket in the account's
# runtime folder: the one whose process was started as the session's
# (`--session`), never a niri nested in a window. A terminal of the session
# names its niri in NIRI_SOCKET, and that one is asked.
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

# Whether the process of this id was started as a session's niri.
is_the_sessions() {
  local word
  while IFS= read -r -d '' word; do
    [ "$word" = --session ] && return 0
  done < "/proc/$1/cmdline"
  return 1
}

socket=${NIRI_SOCKET:-}
if [ -z "$socket" ]; then
  runtime=${XDG_RUNTIME_DIR:-/run/user/$(id -u)}
  # niri names its socket for its display and its own process.
  for found in "$runtime"/niri.*.sock; do
    [ -S "$found" ] || continue
    pid=${found%.sock}
    pid=${pid##*.}
    case "$pid" in
    '' | *[!0-9]*) continue ;;
    *) ;;
    esac
    # shellcheck disable=SC2310 # A process that is gone or another's is no session's niri.
    if is_the_sessions "$pid" 2> /dev/null; then
      socket=$found
    fi
  done
fi

if [ -z "$socket" ]; then
  echo "no one is signed in at this machine's desktop, so nothing was opened" >&2
  exit 69
fi
if ! said=$(NIRI_SOCKET=$socket niri msg action spawn -- xdg-open "$address" 2>&1); then
  printf '%s\n' "this machine's desktop didn't answer, so nothing was opened" "  $said" >&2
  exit 69
fi
printf 'asked the desktop here to open %s\n' "$address"
