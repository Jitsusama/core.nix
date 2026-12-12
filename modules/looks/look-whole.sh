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
# and under it what works from where its asker stands or that nothing
# asked here does and who is told (said), which the launcher's journal
# keeps, and leaves DEST as it was: a copy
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
  PATH    the file's place within the quest's folder, each
          step a name: none empty, none . or ..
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

# said WHY WORKS: why this run copies nothing, and under it what works from
# where its asker stands, or that nothing asked here does and who is told,
# so no ending leaves a session or a hand guessing at the next call.
said() {
    printf '%s\n' "look-whole: $1" "  $2" >&2
}
help="try  look-whole --help"
# Said of a session, never to the reader: the launcher asks this on his own press too, and
# the line his journal then keeps must tell him to do nothing.
tell="a session that meets this tells its orchestrator, as a finding"
later="no call here brings it: the machine that made the quest shares it, and"
later="$later this same call works once it has; if it never comes, $tell"
never="that is refused on purpose, and no call copies through it: $tell"
again="this same call may work asked again; if it fails again, $tell"
chosen="where a program chose DEST, $tell"

# PATH is spelt in names alone, so a path refused below as a link is one:
# a step up, an empty step or a slash at either end is asked wrongly, and
# the plain spelling of the same file copies it.
case "/$path/" in
*//* | */./* | */../*)
    said "PATH isn't spelt in names alone: a step is empty, . or .." "$help"
    exit 64
    ;;
*) ;;
esac

# The quest is one name within the quests' folder, never a way out of
# it: LookCopies.js holds it to an id's shape, and this stands alone.
case $quest in
'' | . | .. | */*)
    said "the quest's id is no folder's name" "$help"
    exit 64
    ;;
*) ;;
esac
# A sum of another shape names no bytes, so none are read for it.
case $sum in
*[!0-9a-f]*)
    said "the sum isn't 64 small hex letters" "$help"
    exit 64
    ;;
*) ;;
esac
if [ "${#sum}" -ne 64 ]; then
    said "the sum isn't 64 small hex letters" "$help"
    exit 64
fi

# What this run wrote goes with it however it ends, a signal too.
trap '[ -z "$part" ] || rm -f -- "$part"' EXIT
trap 'exit 130' INT
trap 'exit 1' HUP TERM

# A link at the quest's name is refused before it is followed, one that
# points nowhere too: no share mends that.
if [ -L "$quests/$quest" ]; then
    said "the quest's folder is a link, or no folder" "$never"
    exit 77
fi
folder=$(realpath -e -- "$quests/$quest" 2> /dev/null) || {
    said "the quest's folder isn't here yet" "$later"
    exit 66
}
if [ ! -d "$folder" ]; then
    said "the quest's folder is a link, or no folder" "$never"
    exit 77
fi
[ -e "$folder/$path" ] || [ -L "$folder/$path" ] || {
    said "the file isn't in the quest's folder here yet" "$later"
    exit 66
}
real=$(realpath -e -- "$folder/$path" 2> /dev/null) || real=
if [ "$real" != "$folder/$path" ] || [ -L "$real" ] || [ ! -f "$real" ]; then
    said "a part of the file's path is a link, or it is no plain file" "$never"
    exit 77
fi
# One this account can't read is said so, since asking again reads no more.
[ -r "$real" ] || {
    said "the file isn't this account's to read" "no call here copies it: $tell"
    exit 1
}

# A file of this run's own, his alone as mktemp makes one.
part=$(mktemp -- "$dest.XXXXXX" 2> /dev/null) || {
    part=
    said "the copy couldn't be begun beside DEST" \
        "this same call works with a DEST in a folder its asker can write; $chosen"
    exit 1
}
# One byte past the most, so a file that grew past it is seen as too big
# rather than opened short. What a tool says of its own failing is left
# unsaid, here and below: the two lines say why and what works, and a
# tool's words would carry a path into a journal.
head -c "$((most + 1))" -- "$real" > "$part" 2> /dev/null || {
    said "the file couldn't be copied" "$again"
    exit 1
}
size=$(stat -c %s -- "$part" 2> /dev/null) || {
    said "the copy couldn't be measured" "$again"
    exit 1
}
if [ "$size" -gt "$most" ]; then
    said "the file is past 5 MiB, the most a look's file may be" \
        "no call copies one that big: its session lays a look of a smaller file; $tell"
    exit 65
fi
found=$(sha256sum -- "$part" 2> /dev/null) || {
    said "the copy couldn't be summed" "$again"
    exit 1
}
if [ "${found%% *}" != "$sum" ]; then
    said "the file's bytes aren't the ones its look named" \
        "this same call works once its quest's share brings those bytes; if it never does, $tell"
    exit 65
fi
# Named DEST itself, never laid inside a folder standing there, which is
# said as that; any other way the rename fails may pass, asked again.
mv -fT -- "$part" "$dest" 2> /dev/null || {
    if [ -d "$dest" ]; then
        said "the copy couldn't be put in place: a folder stands at DEST" \
            "this same call works with a DEST that is a file's name; $chosen"
    else
        said "the copy couldn't be put in place" "$again"
    fi
    exit 1
}
