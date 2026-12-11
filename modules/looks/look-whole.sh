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
# usage: look-whole QUESTS QUEST PATH SUM DEST
#
# The want's words are a session's, so nothing here trusts them past
# their shape. The file is taken only where its true path is the one the
# words spell under the quest's own true folder, so no part of it is a
# link, and only where it is a plain file of at most 5 MiB, the most the
# harness copies. Its bytes are read once, into a file of this run's own
# beside DEST, and it is those bytes that are summed: bytes changed
# after are never the ones opened, and a copy whose sum differs from the
# want's is removed. Only then is it renamed to DEST, so what opens DEST
# never reads half, and two runs for one DEST never share a file: each
# sums its own and the last to end names DEST. The file is opened by its
# name after its path is checked, so a link traded in between the two
# is followed; what that reaches is held by the sum all the same.
#
# It ends 0 with the file at DEST; 3 where the quest's folder or the
# file isn't here, as before the share has carried it; 4 where a part of
# its path is a link or it is no plain file; 5 where it is too big; 6
# where its bytes aren't the ones the want named, as once it's written
# again; and 7 where the copy couldn't be made. Each but 0 says why in
# one line on its error stream, which the launcher's journal keeps, and
# leaves DEST as it was:
# a copy an earlier Open made is replaced only by a whole one, since its
# viewer may be opening it yet. Nothing of this run's is left behind,
# whatever ends it.
set -eu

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
    exit 4
    ;;
*) ;;
esac

# What this run wrote goes with it however it ends, a signal too.
trap '[ -z "$part" ] || rm -f -- "$part"' EXIT
trap 'exit 7' HUP INT TERM

folder=$(realpath -e -- "$quests/$quest" 2>/dev/null) || {
    echo "look-whole: the quest's folder isn't here" >&2
    exit 3
}
if [ -L "$quests/$quest" ] || [ ! -d "$folder" ]; then
    echo "look-whole: the quest's folder is a link, or no folder" >&2
    exit 4
fi
[ -e "$folder/$path" ] || [ -L "$folder/$path" ] || {
    echo "look-whole: the file isn't in the quest's folder here" >&2
    exit 3
}
real=$(realpath -e -- "$folder/$path" 2>/dev/null) || real=
if [ "$real" != "$folder/$path" ] || [ -L "$real" ] || [ ! -f "$real" ]; then
    echo "look-whole: a part of the file's path is a link, or it is no plain file" >&2
    exit 4
fi

# A file of this run's own, his alone as mktemp makes one.
part=$(mktemp -- "$dest.XXXXXX" 2>/dev/null) || {
    part=
    echo "look-whole: the copy couldn't be begun" >&2
    exit 7
}
# One byte past the most, so a file that grew past it is seen as too big
# rather than opened short.
head -c "$((most + 1))" -- "$real" > "$part" || {
    echo "look-whole: the file couldn't be copied" >&2
    exit 7
}
size=$(stat -c %s -- "$part") || {
    echo "look-whole: the copy couldn't be measured" >&2
    exit 7
}
if [ "$size" -gt "$most" ]; then
    echo "look-whole: the file is past 5 MiB" >&2
    exit 5
fi
found=$(sha256sum -- "$part") || found=
if [ "${found%% *}" != "$sum" ]; then
    echo "look-whole: the file's bytes aren't the ones its look named" >&2
    exit 6
fi
mv -f -- "$part" "$dest" || {
    echo "look-whole: the copy couldn't be put in place" >&2
    exit 7
}
