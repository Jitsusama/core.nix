# shellcheck shell=bash
# Runs modules/quickshell/look-whole.sh through each door it can take, over
# a quests folder made here: the file copied whole and no other way than
# by its bytes' sum, at the most it may be and a byte past; one not here
# yet, or whose quest isn't; a link at its name, at a folder on its way
# and at its quest's folder, each pointing at a file outside whose sum is
# the one asked for, so only the path is what refuses it; a link that
# points nowhere; a quest that steps out of the quests' folder; a folder
# where a file is asked; a name with a space and one led by a dash; and
# a folder to copy to that can't be written. Each door is held to how it
# ends, to what it leaves in the folder it copies to, which is the copy
# alone where it copied and the copy an earlier Open made, untouched,
# where it didn't, with no file of its own run's beside either, and to
# saying why in a line where it copied nothing.
# usage: look-whole-doors.sh <sh> <look-whole.sh>
set -euo pipefail

sh=$1
script=$2
work=$(mktemp -d)
quests=$work/quests
quest=QEST-20261109-XY9H5C
inside=$quests/$quest/attachments/looks
to=$work/run
mkdir -p "$inside/folder" "$to" "$work/else" "$work/shut"
chmod 500 "$work/shut"
failed=0

fail() {
    echo "FAIL $1" >&2
    failed=1
}

# A file's sum, as the harness says one.
sum_of() {
    local said
    said=$(sha256sum -- "$1")
    printf '%s' "${said%% *}"
}

printf 'the whole of it\n' > "$inside/a.md"
printf 'a secret\n' > "$work/else/secret.txt"
head -c 5242880 /dev/zero > "$inside/most.bin"
head -c 5242881 /dev/zero > "$inside/past.bin"
whole=$(sum_of "$inside/a.md")
secret=$(sum_of "$work/else/secret.txt")
most=$(sum_of "$inside/most.bin")
past=$(sum_of "$inside/past.bin")
ln -s "$work/else/secret.txt" "$inside/link.txt"
ln -s "$work/else" "$quests/$quest/attachments/aside"
ln -s "$quest" "$quests/QEST-20261109-LINKED"
ln -s "$work/else/nothing" "$inside/dangling.txt"
printf 'spaced\n' > "$inside/a file.md"
printf 'dashed\n' > "$inside/-n.md"
spaced=$(sum_of "$inside/a file.md")
dashed=$(sum_of "$inside/-n.md")

# door NAME ENDS FROM QUEST PATH SUM: the script asked for PATH in QUEST
# by SUM ends ENDS, leaving the copy alone, the bytes of FROM, where it
# ends 0, and the copy an earlier Open made, as it was, where it doesn't,
# which it says why in a line. That earlier copy lies there first.
door() {
    local name=$1 ends=$2 from=$3 code=0 left said
    shift 3
    printf 'an earlier copy\n' > "$to/out"
    "$sh" "$script" "$quests" "$@" "$to/out" 2> "$work/said" || code=$?
    left=$(ls -A "$to")
    said=$(< "$work/said")
    if [ "$code" != "$ends" ]; then
        fail "$name: it ended $code, where $ends is wanted, saying: $said"
    elif [ "$ends" = 0 ]; then
        local mode
        mode=$(stat -c %a "$to/out")
        [ "$left" = out ] || fail "$name: it left $left, where the copy alone is wanted"
        cmp -s "$from" "$to/out" || fail "$name: the copy isn't the file's bytes"
        [ "$mode" = 600 ] || fail "$name: the copy's mode is $mode, where 600 is wanted"
    else
        [ "$left" = out ] || fail "$name: it left $left, where the earlier copy alone is wanted"
        [ "$(< "$to/out")" = "an earlier copy" ] \
            || fail "$name: the earlier copy was changed, though nothing was copied"
        [ -n "$said" ] || fail "$name: it said nothing of why"
    fi
    rm -f "$to/out"
}

door "the file, by its sum" 0 "$inside/a.md" "$quest" attachments/looks/a.md "$whole"
door "the file, by another's sum" 6 - "$quest" attachments/looks/a.md "$secret"
door "a file of the most it may be" 0 "$inside/most.bin" "$quest" attachments/looks/most.bin "$most"
door "a file a byte past the most" 5 - "$quest" attachments/looks/past.bin "$past"
door "a file not here yet" 3 - "$quest" attachments/looks/none.md "$whole"
door "a quest not here" 3 - QEST-20261109-NOTHER attachments/looks/a.md "$whole"
door "a link at its name" 4 - "$quest" attachments/looks/link.txt "$secret"
door "a link at a folder on its way" 4 - "$quest" attachments/aside/secret.txt "$secret"
door "a quest's folder that is a link" 4 - QEST-20261109-LINKED attachments/looks/a.md "$whole"
door "a folder where a file is asked" 4 - "$quest" attachments/looks/folder "$whole"
door "a link that points nowhere" 4 - "$quest" attachments/looks/dangling.txt "$whole"
door "a quest that steps out of the folder" 4 - "../else" secret.txt "$secret"
door "a quest that is the folder itself" 4 - . "$quest/attachments/looks/a.md" "$whole"
door "a name with a space" 0 "$inside/a file.md" "$quest" "attachments/looks/a file.md" "$spaced"
door "a name led by a dash" 0 "$inside/-n.md" "$quest" attachments/looks/-n.md "$dashed"

# A folder to copy to that can't be written ends 7, said, with nothing
# laid there.
code=0
"$sh" "$script" "$quests" "$quest" attachments/looks/a.md "$whole" "$work/shut/out" \
    2> "$work/said" || code=$?
[ "$code" = 7 ] || fail "a folder that can't be written: it ended $code, where 7 is wanted"
[ -s "$work/said" ] || fail "a folder that can't be written: it said nothing of why"
laid=$(ls -A "$work/shut")
[ -z "$laid" ] || fail "a folder that can't be written: $laid was laid there"
chmod 700 "$work/shut"

rm -rf "$work"
exit "$failed"
