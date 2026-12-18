# shellcheck shell=bash
# What a node's act runs to put text on the clipboard of the desktop its
# account is signed in at (README.md says why). A clipboard changed unseen
# is pasted where it can't be taken back, so the copy is made only once the
# desktop's shell says it showed a sign of it: the shell is asked with the
# one word this is given, the address its act's node proved its asker stands
# at, and the bytes counted here, never the text. On any other answer, no
# answer in time or a call that failed, nothing is copied, and the asker is
# told only that no sign could be shown: why the shell showed none is read
# from the desktop, and stays on the machine. Then the text, held in a file
# of the account's runtime folder, which is memory and no other account's
# to read, is handed to the session's niri, the one desktop-session names,
# which is asked to start copy-held on it. What holds the clipboard then
# has the session's environment and a scope of its own, and outlives the
# act. It is held as plain text whatever its bytes look like, so nothing
# pasted is a picture or a list of files of the asker's making.
# Its help and failures take the shape every command of ours does
# (docs/commands.md), by hand.

case "${1:-}" in
-h | --help)
  cat << 'EOF'
copy-text  put a session's text on the clipboard here

  What a node's act runs, for the session at the
  address: the desktop's shell is asked to show a sign
  of the copy, naming the session and its bytes, and
  only once it says the sign is shown does the
  session's niri start what holds the text on its
  standard input as the clipboard's, as plain text. It
  says the desktop was asked, not that the clipboard
  holds it.

EXAMPLES
  copy-text A1B2C3 < notes.txt

EXIT
  0   its sign was shown and the desktop asked to hold it
  64  not one address of capitals and digits, or no text
  69  no one is signed in at this machine's desktop,
      no sign of the copy could be shown on it, or
      the desktop didn't answer
EOF
  exit 0
  ;;
*) ;;
esac

# Says how it is asked and ends as a wrong ask does.
wrong() {
  printf '%s\n' \
    "copy-text takes text on its standard input and one session's address, of capitals and digits" \
    "  try  copy-text --help" >&2
  exit 64
}

# Says why nothing was copied, with any lines given under it, and the way
# left to its asker, whose person reads its reply, and ends as a desktop
# that can't be asked does.
uncopied() {
  printf '%s\n' "$1, so nothing was copied; say the text in your reply instead" "${@:2}" >&2
  exit 69
}

[ "$#" -eq 1 ] || wrong
# An address as a node hands one to an act, and as the shell signs a copy
# for: a hypha's six, the eight a session with no hypha stands as,
# thirty-two at the most.
case "$1" in
*[!0-9A-Z]*) wrong ;;
*) ;;
esac
if [ "${#1}" -lt 6 ] || [ "${#1}" -gt 32 ]; then
  wrong
fi
address=$1

if ! socket=$(desktop-session 2> /dev/null); then
  uncopied "no one is signed in at this machine's desktop"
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

# The shell is found as the account's own programs find it: by the runtime
# folder it serves in and the home its configuration is under. An act hands
# its command neither, so the first is niri's and the second is read here,
# where an unset HOME makes of ~ the home the account's record names. With
# no locale Quickshell warns of one where its answer is read, so one is
# said, and it is asked on whatever display it is on, since an act has
# none. It answers at once or not at all: one that takes longer is no
# answer.
sign=$(XDG_RUNTIME_DIR=$folder HOME=~ LANG=C.UTF-8 timeout 5 \
  qs ipc --any-display call clipboard copied "$address" "$bytes" 2> /dev/null) || sign=
# `shown` alone, whole: a sign it dropped, an ask it refused and words it
# never says are each no sign, told apart from none of the others.
if [ "$sign" != shown ]; then
  uncopied "no sign of the copy could be shown on this machine's desktop"
fi

# niri starts a program by its own PATH, so it is named whole.
holder=$(command -v copy-held)
if ! said=$(NIRI_SOCKET=$socket niri msg action spawn -- "$holder" "$held" 2>&1); then
  uncopied "this machine's desktop didn't answer" "  $said"
fi
# copy-held takes the file away once the clipboard holds it.
trap - EXIT
printf 'asked the desktop here to hold %s bytes of text on its clipboard\n' "$bytes"
