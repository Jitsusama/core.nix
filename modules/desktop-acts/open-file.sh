# shellcheck shell=bash
# What a node's act runs to open a file of this machine on the desktop
# its account is signed in at (README.md says why): the one path it is
# given is followed through every link, held to the folders its act names
# (--under), and the session's niri, the one desktop-session names, is
# asked to start show-file on where it leads. The window then has the
# session's environment and a scope of its own, and shows the file to be
# read, running nothing of it. Whoever asked hears that the desktop was
# asked, in the path's own words, or one refusal for every path it won't
# open, and nothing of the file.
# Its help and failures take the shape every command of ours does
# (docs/commands.md), by hand.

case "${1:-}" in
-h | --help)
  cat << 'EOF'
open-file  open a file of this machine on the desktop here

  What a node's act runs: the session's niri starts a
  window that shows the file, to be read and not
  changed. The path is followed through its links and
  opened only where it ends at a file under a folder
  named. It says the desktop was asked, not that the
  window came.

EXAMPLES
  open-file --under /srv/notes /srv/notes/today.md

EXIT
  0   the desktop was asked to open it
  64  not one whole path after its folders, or no
      file the act opens
  69  no one is signed in at this machine's desktop
EOF
  exit 0
  ;;
*) ;;
esac

# Says how it is asked and ends as a wrong ask does.
wrong() {
  printf '%s\n' "open-file takes --under and a folder, then one whole path" \
    "  try  open-file --help" >&2
  exit 64
}

roots=()
while [ "${1:-}" = --under ]; do
  [ "$#" -ge 2 ] || wrong
  roots+=("$2")
  shift 2
done
# The act's own words name the folders and whoever asks adds one word,
# so a word of theirs names no folder.
if [ "$#" -ne 1 ] || [ "${#roots[@]}" -eq 0 ]; then
  wrong
fi
path=$1
if [[ $path != /* || $path == *[[:cntrl:]]* ]]; then
  wrong
fi

if ! socket=$(desktop-session 2> /dev/null); then
  echo "no one is signed in at this machine's desktop, so nothing was opened" >&2
  exit 69
fi

# Where the path leads once every link is followed, kept only where that
# is a file to read under a folder named, itself followed the same way.
# A path that isn't there, one that is no plain file and one that leads
# out from under them are refused alike, so nothing past those folders
# is told apart.
found=
if real=$(realpath -e -- "$path" 2> /dev/null) && [ -f "$real" ] && [ -r "$real" ]; then
  for root in "${roots[@]}"; do
    under=$(realpath -e -- "$root" 2> /dev/null) || continue
    # The root folder would name every file of the machine, so it names
    # none.
    if [ "$under" != / ] && [ -d "$under" ] && [[ $real == "$under"/* ]]; then
      found=$real
    fi
  done
fi
if [ -z "$found" ]; then
  printf '%s\n' "$path is no file this act opens: it opens a file under" "${roots[@]/#/  }" >&2
  exit 64
fi

# niri starts a program by its own PATH, so it is named whole.
shower=$(command -v show-file)
if ! said=$(NIRI_SOCKET=$socket niri msg action spawn -- "$shower" "$found" 2>&1); then
  printf '%s\n' "this machine's desktop didn't answer, so nothing was opened" "  $said" >&2
  exit 69
fi
printf 'asked the desktop here to open %s\n' "$path"
