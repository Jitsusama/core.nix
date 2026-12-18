# shellcheck shell=bash
# Names the niri of the desktop this machine's account is signed in at, by
# its socket, for the programs of this folder to ask (README.md says why).
# An act hands its command no environment, so the session's niri is found by
# its socket in the account's runtime folder: the one whose process was
# started as the session's (`--session`), never a niri nested in a window. A
# terminal of the session names its niri in NIRI_SOCKET, and that one is
# named.
# Its help and failures take the shape every command of ours does
# (docs/commands.md), by hand.

case "${1:-}" in
-h | --help)
  cat << 'EOF'
desktop-session  name the niri of the desktop signed in here

  Prints the socket of the niri a session started for
  this account, which an act of the desktop asks. A niri
  nested in a window is never named.

EXAMPLES
  desktop-session

EXIT
  0   its socket is printed
  64  a word was given
  69  no one is signed in at this machine's desktop
EOF
  exit 0
  ;;
*) ;;
esac

if [ "$#" -ne 0 ]; then
  printf '%s\n' "desktop-session takes no words" \
    "  try  desktop-session --help" >&2
  exit 64
fi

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
    # The words its process was started with: a process that is gone, or
    # another account's, has none to read and is no session's niri.
    [ -r "/proc/$pid/cmdline" ] || continue
    while IFS= read -r -d '' word; do
      if [ "$word" = --session ]; then
        socket=$found
      fi
    done < "/proc/$pid/cmdline"
  done
fi

if [ -z "$socket" ]; then
  echo "no one is signed in at this machine's desktop" >&2
  exit 69
fi
printf '%s\n' "$socket"
