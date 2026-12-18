# shellcheck shell=bash
# What a node's act runs to show what a session sent on the desktop its
# account is signed in at (README.md says why): the bytes on its standard
# input are held in a file of the account's runtime folder, which is
# memory and no other account's to read, under a name made here, and the
# session's niri, the one desktop-session names, is asked to start
# show-file on it. Its act's own word says what kind they are, one of the
# few here, so a diff is coloured as one; whoever asks names nothing. The
# window shows them to be read, running nothing in them, and takes the
# file away as it reads it.
# Its help and failures take the shape every command of ours does
# (docs/commands.md), by hand.

case "${1:-}" in
-h | --help)
  cat << 'EOF'
open-sent  show what a session sent on the desktop here

  What a node's act runs: the session's niri starts a
  window that shows the bytes on its standard input,
  to be read, as text, a diff or markdown. It says
  the desktop was asked, not that the window came.

EXAMPLES
  open-sent < notes.txt
  git diff | open-sent diff

EXIT
  0   the desktop was asked to show it
  64  not text, diff or markdown, or nothing sent
  69  no one is signed in at this machine's desktop
EOF
  exit 0
  ;;
*) ;;
esac

# Says how it is asked and ends as a wrong ask does.
wrong() {
  printf '%s\n' "open-sent takes bytes to read, as text, diff or markdown" \
    "  try  open-sent --help" >&2
  exit 64
}

[ "$#" -le 1 ] || wrong
kind=${1:-text}
# The ending a kind's file is named with, which is how Neovim tells it.
case "$kind" in
text) ending="txt" ;;
diff) ending="diff" ;;
markdown) ending="md" ;;
*) wrong ;;
esac

if ! socket=$(desktop-session 2> /dev/null); then
  echo "no one is signed in at this machine's desktop, so nothing was shown" >&2
  exit 69
fi

# Beside the socket, so in the runtime folder of the account asked.
held=$(mktemp --suffix ".$ending" "${socket%/*}/open-sent.XXXXXXXX")
# Until niri has it, the file is this program's to take away.
trap 'rm -f -- "$held"' EXIT
cat > "$held"
bytes=$(stat -c %s "$held")
[ "$bytes" -gt 0 ] || wrong
chmod 400 "$held"

# niri starts a program by its own PATH, so it is named whole.
shower=$(command -v show-file)
if ! said=$(NIRI_SOCKET=$socket niri msg action spawn -- "$shower" --once "$held" 2>&1); then
  printf '%s\n' "this machine's desktop didn't answer, so nothing was shown" "  $said" >&2
  exit 69
fi
# show-file takes the file away.
trap - EXIT
printf 'asked the desktop here to show %s bytes sent, as %s\n' "$bytes" "$kind"
