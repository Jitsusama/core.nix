# shellcheck shell=bash
# Copies the whole file a look from another machine names, out of a
# quest's folder here to where its caller says, for whatever lists looks
# on this machine to open: the launcher's Open (modules/quickshell's
# launcher/Now.qml) and a program in a terminal alike, so both take a
# file by the one rule. A room's look carries only the start of a long file and
# none of a picture, and four pictures a room had made were carried home
# by hand because nothing here could show them (WCJQSG, 2026-12-11). The
# node's share brings a quest's folder home, so the file lies here under
# a path of this machine's own making, and the look's want says only
# which quest, where within it and the bytes' sum (the harness's
# look-want.ts `copy`; the launcher's LookCopies.js holds each to its
# shape before it runs this, which trusts none of it all the same).
#
# The want's words are a session's, so nothing here trusts them past
# their shape: the quest is one folder's name and the sum 64 small hex
# letters, or nothing is read. The file is taken only where its true
# path is the one the words spell under the quest's own true folder, so
# no part of it is a link, and only where it is a plain file of at most
# 5 MiB, the most the harness copies. Its bytes are read once, into a
# file of this run's own beside DEST, and it is those bytes that are
# summed: bytes changed after are never the ones opened, and a copy
# whose sum differs from the want's is removed. Only then is it renamed
# to DEST, never into a folder that stands there, so what opens DEST
# never reads half, and two runs for one DEST never share a file: each
# sums its own and the last to end names DEST. The file is opened by its
# name after its path is checked, so a link traded in between the two
# is followed; what that reaches is held by the sum all the same.
#
# It is a command as any of ours (docs/commands.md), by hand: its help
# says how it ends, each ending but 0 says why on its error stream,
# which the launcher's journal keeps, and leaves DEST as it was: a copy
# an earlier Open made is replaced only by a whole one, since its viewer
# may be opening it yet. Nothing of this run's is left behind, whatever
# ends it but a kill. It bounds no time of its own, so a caller that
# can't wait on a folder whose store has stopped answering runs it under
# timeout, as the launcher does.
set -eu

case "${1:-}" in
-h | --help)
    cat << 'EOF'
look-whole  copy a look's whole file out of its quest

  For whatever lists looks here: the launcher and a program
  in a terminal take a file by this one rule. It bounds no
  time of its own, so run it under timeout.

USAGE
  look-whole QUESTS QUEST PATH SUM DEST

  QUESTS  the folder holding each quest's folder
  QUEST   the quest's id, one folder's name
  PATH    the file's place within the quest's folder
  SUM     the sha256 of its bytes, 64 small hex letters
  DEST    the file the copy is put at

EXIT
  0   the file is at DEST
  1   the copy couldn't be made
  64  asked wrongly
  65  it is past 5 MiB, or not the bytes SUM names
  66  the quest's folder or the file isn't here yet
  77  a part of its path is a link, or no plain file
EOF
    exit 0
    ;;
*) ;;
esac

if [ "$#" -ne 5 ]; then
    printf '%s\n' "look-whole takes five words" "  try  look-whole --help" >&2
    exit 64
fi

quests=$1
quest=$2
path=$3
sum=$4
dest=$5
most=5242880
part=

# The quest is one name within the quests' folder, never a way out of
# it: LookCopies.js holds it to an id's shape, and this stands alone.
case $quest in
'' | . | .. | */*)
    echo "look-whole: the quest's id is no folder's name" >&2
    exit 64
    ;;
*) ;;
esac
# A sum of another shape names no bytes, so none are read for it.
case $sum in
*[!0-9a-f]*)
    echo "look-whole: the sum isn't 64 small hex letters" >&2
    exit 64
    ;;
*) ;;
esac
if [ "${#sum}" -ne 64 ]; then
    echo "look-whole: the sum isn't 64 small hex letters" >&2
    exit 64
fi

# What this run wrote goes with it however it ends, a signal too.
trap '[ -z "$part" ] || rm -f -- "$part"' EXIT
trap 'exit 130' INT
trap 'exit 1' HUP TERM

folder=$(realpath -e -- "$quests/$quest" 2> /dev/null) || {
    echo "look-whole: the quest's folder isn't here" >&2
    exit 66
}
if [ -L "$quests/$quest" ] || [ ! -d "$folder" ]; then
    echo "look-whole: the quest's folder is a link, or no folder" >&2
    exit 77
fi
[ -e "$folder/$path" ] || [ -L "$folder/$path" ] || {
    echo "look-whole: the file isn't in the quest's folder here" >&2
    exit 66
}
real=$(realpath -e -- "$folder/$path" 2> /dev/null) || real=
if [ "$real" != "$folder/$path" ] || [ -L "$real" ] || [ ! -f "$real" ]; then
    echo "look-whole: a part of the file's path is a link, or it is no plain file" >&2
    exit 77
fi

# A file of this run's own, his alone as mktemp makes one.
part=$(mktemp -- "$dest.XXXXXX" 2> /dev/null) || {
    part=
    echo "look-whole: the copy couldn't be begun" >&2
    exit 1
}
# One byte past the most, so a file that grew past it is seen as too big
# rather than opened short.
head -c "$((most + 1))" -- "$real" > "$part" || {
    echo "look-whole: the file couldn't be copied" >&2
    exit 1
}
size=$(stat -c %s -- "$part") || {
    echo "look-whole: the copy couldn't be measured" >&2
    exit 1
}
if [ "$size" -gt "$most" ]; then
    echo "look-whole: the file is past 5 MiB" >&2
    exit 65
fi
found=$(sha256sum -- "$part") || {
    echo "look-whole: the copy couldn't be summed" >&2
    exit 1
}
if [ "${found%% *}" != "$sum" ]; then
    echo "look-whole: the file's bytes aren't the ones its look named" >&2
    exit 65
fi
# Named DEST itself, never laid inside a folder standing there.
mv -fT -- "$part" "$dest" || {
    echo "look-whole: the copy couldn't be put in place" >&2
    exit 1
}
