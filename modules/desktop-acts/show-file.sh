# shellcheck shell=bash
# What the session's niri starts for open-file and open-sent: a kitty
# window of its own holding Neovim on one file, to be read and not
# changed, as view.lua sets it, which runs nothing the file or its folder
# brings. Started by niri, it has the session's display, which neither act
# has. A file a session sent (--once) is taken away by Neovim as it reads
# it, and here once the window closes, whether or not Neovim ever read it.
# Its help and failures take the shape every command of ours does
# (docs/commands.md), by hand.

case "${1:-}" in
-h | --help)
  cat << 'EOF'
show-file  show a file in a window here, to be read

  What niri starts for open-file and open-sent: kitty
  holding Neovim on the file, which can't be changed
  there and runs nothing of its own. With --once the
  file is taken away.

EXAMPLES
  show-file /srv/notes/today.md
  show-file --once /run/user/1000/open-sent.a1b2c3d4.diff

EXIT
  0   the window was shown and closed
  64  not one file
EOF
  exit 0
  ;;
*) ;;
esac

once=
if [ "${1:-}" = --once ]; then
  once=1
  shift
fi
if [ "$#" -ne 1 ] || [ ! -f "$1" ]; then
  printf '%s\n' "show-file takes one file, after --once to take it away" \
    "  try  show-file --help" >&2
  exit 64
fi
file=$1

# The window takes the keys as it opens, so keys meant for another window
# may land in it. Neovim's shell is a program that runs nothing, so none
# of them runs a command (:! and :terminal start the shell).
nothing=$(type -P false)

# No folder is Neovim's to look in but its own: it is started at the
# root, with none of the account's configuration (--clean) but view.lua,
# no plugin, no swap file, and the file read-only and unchangeable.
shown=(nvim --clean -u "${SHOW_FILE_VIEW:?}" --noplugin -n -R -M --cmd "let &shell = '$nothing'")
if [ -n "$once" ]; then
  shown+=(--cmd 'let g:held = 1')
fi
status=0
kitty --directory / "${shown[@]}" -- "$file" || status=$?
if [ -n "$once" ]; then
  rm -f -- "$file"
fi
exit "$status"
