# shellcheck shell=bash
# What a node's act runs to put text on the clipboard of the desktop its
# account is signed in at (README.md says why): the text on its standard
# input is held in a file of the account's runtime folder, which is memory
# and no other account's to read, and the session's niri, the one
# desktop-session names, is asked to start copy-held on it. What holds the
# clipboard then has the session's environment and a scope of its own, and
# outlives the act. It is held as plain text whatever its bytes look like,
# so nothing pasted is a picture or a list of files of the asker's making.
# A Mac has no niri, and its node is its account's own agent in the account's
# desktop session: its build names macOS' clipboard tool (`clipboard`, set
# ahead of this text by copy-text-mac.nix and left empty by copy-text.nix),
# which is fed the text from this program's memory, so no file holds it.
# Its help and failures take the shape every command of ours does
# (docs/commands.md), by hand.

case "${1:-}" in
-h | --help)
  cat << 'EOF'
copy-text  put text on the clipboard of the desktop here

  What a node's act runs: the session's niri starts
  what holds the text on its standard input as the
  clipboard's, as plain text, and a Mac feeds it to
  its own pbcopy. It says the desktop was asked, not
  that the clipboard holds it.

EXAMPLES
  copy-text < notes.txt

EXIT
  0   the desktop was asked to hold it
  64  a word was given, or no text, or on a Mac text
      that holds a NUL byte
  69  no one is signed in at this machine's desktop,
      or the desktop didn't answer
EOF
  exit 0
  ;;
*) ;;
esac

# Says how it is asked and ends as a wrong ask does.
wrong() {
  printf '%s\n' "copy-text takes text on its standard input and no words" \
    "  try  copy-text --help" >&2
  exit 64
}

[ "$#" -eq 0 ] || wrong

if [ -n "${clipboard:-}" ]; then
  # read ends at a NUL byte and says so by succeeding: a variable holds
  # none, and no text does, so text with one is refused whole rather
  # than copied in part.
  if IFS= read -r -d '' text; then
    printf '%s\n' "copy-text on a Mac takes text with no NUL byte, so nothing was copied" \
      "  try  copy-text --help" >&2
    exit 64
  fi
  [ -n "$text" ] || wrong
  # The tool reads its input as the locale's letters, and an act has no
  # locale: told this one, it keeps every letter as it came.
  if ! said=$(printf '%s' "$text" | LC_CTYPE=UTF-8 "$clipboard" 2>&1); then
    printf '%s\n' "this machine's desktop didn't answer, so nothing was copied" "  $said" >&2
    exit 69
  fi
  bytes=$(printf '%s' "$text" | wc -c)
  printf 'asked the desktop here to hold %s bytes of text on its clipboard\n' "$bytes"
  exit 0
fi

if ! socket=$(desktop-session 2> /dev/null); then
  echo "no one is signed in at this machine's desktop, so nothing was copied" >&2
  exit 69
fi

# Beside the socket, so in the runtime folder of the account asked.
folder=${socket%/*}
# Where niri took an ask and what it started never ran, the text is still
# in its file: one old enough to be no ask under way is taken away.
find "$folder" -maxdepth 1 -type f -name 'copy-text.????????' -mmin +1 -delete 2> /dev/null || true
held=$(mktemp "$folder/copy-text.XXXXXXXX")
# Until niri has it, the file is this program's to take away.
trap 'rm -f -- "$held"' EXIT
cat > "$held"
bytes=$(stat -c %s "$held")
[ "$bytes" -gt 0 ] || wrong

# niri starts a program by its own PATH, so it is named whole.
holder=$(command -v copy-held)
if ! said=$(NIRI_SOCKET=$socket niri msg action spawn -- "$holder" "$held" 2>&1); then
  printf '%s\n' "this machine's desktop didn't answer, so nothing was copied" "  $said" >&2
  exit 69
fi
# copy-held takes the file away once the clipboard holds it.
trap - EXIT
printf 'asked the desktop here to hold %s bytes of text on its clipboard\n' "$bytes"
