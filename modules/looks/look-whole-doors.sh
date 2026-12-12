# shellcheck shell=bash
# Runs look-whole, built from look-whole.sh beside this, through each door it can take, over
# a quests folder made here: the file copied whole and no other way than
# by its bytes' sum, at the most it may be and a byte past; one not here
# yet, or whose quest isn't; a link at its name, at a folder on its way
# and at its quest's folder, each pointing at a file outside whose sum is
# the one asked for, so only the path is what refuses it; a link that
# points nowhere, at a file's name and at a quest's; a quest that steps
# out of the quests' folder; a path with a step that is empty, itself or
# a step up; a file the account can't read; a folder where a file is
# asked; a name with a space and one led by a dash; a
# sum of no sum's shape; a folder standing where the copy goes; and a
# folder to copy to that can't be written. Each runs with no tool on
# its path but what the program brings. Its help and a wrong count of
# words are held as every command's are. Each door is held to how it
# ends, to what it leaves in the folder it copies to, which is the copy
# alone where it copied and the copy an earlier Open made, untouched,
# where it didn't, with no file of its own run's beside either, and to
# saying why in a line where it copied nothing, with one line under it
# that ends by what works for that ending: the call that does, or that
# no call here does and who is told (ends_by).
# usage: look-whole-doors.sh <look-whole>
set -euo pipefail

program=$1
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

# ends_by NAME WAY: what the run just said of why is two lines, the
# second the one line that refusal's WAY has, letter for letter: its help
# where it was asked wrongly; that the same call works once the quest is
# shared, where the file isn't here yet or its bytes are others; that
# nothing copies through a link, on purpose; a DEST that takes a copy
# where one couldn't be laid; and, wherever no call here works, that a
# session that meets it tells its orchestrator, said of a session and
# never to its reader.
ends_by() {
    local name=$1 way=$2 lines want
    local tell="a session that meets this tells its orchestrator, as a finding"
    local chosen="where a program chose DEST, $tell"
    mapfile -t lines < "$work/said"
    [ "${#lines[@]}" = 2 ] \
        || fail "$name: it said ${#lines[@]} lines of why, where two are wanted"
    case $way in
    help) want="try  look-whole --help" ;;
    later)
        want="no call here brings it: the machine that made the quest shares it, and"
        want="$want this same call works once it has; if it never comes, $tell"
        ;;
    never) want="that is refused on purpose, and no call copies through it: $tell" ;;
    big) want="no call copies one that big: its session lays a look of a smaller file; $tell" ;;
    bytes)
        want="this same call works once its quest's share brings those bytes;"
        want="$want if it never does, $tell"
        ;;
    unread) want="no call here copies it: $tell" ;;
    begun) want="this same call works with a DEST in a folder its asker can write; $chosen" ;;
    stands) want="this same call works with a DEST that is a file's name; $chosen" ;;
    *) want="no way named $way" ;;
    esac
    [ "${lines[1]:-}" = "  $want" ] \
        || fail "$name: under its why it says ${lines[1]:-nothing}, where this is wanted:   $want"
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
printf 'shut\n' > "$inside/shut.md"
shut=$(sum_of "$inside/shut.md")
chmod 000 "$inside/shut.md"
ln -s "$work/else/nothing" "$quests/QEST-20261109-DANGLE"
spaced=$(sum_of "$inside/a file.md")
dashed=$(sum_of "$inside/-n.md")

# door NAME ENDS FROM QUEST PATH SUM: the script asked for PATH in QUEST
# by SUM ends ENDS, leaving the copy alone, the bytes of FROM, where it
# ends 0, and the copy an earlier Open made, as it was, where it doesn't,
# which it says why in a line, with the line under it that its way has
# (ENDS as CODE/WAY, ends_by's). That earlier copy lies there first.
door() {
    local name=$1 ends=${2%%/*} way=${2#*/} from=$3 code=0 left said
    shift 3
    printf 'an earlier copy\n' > "$to/out"
    env PATH=/nowhere "$program" "$quests" "$@" "$to/out" 2> "$work/said" || code=$?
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
        ends_by "$name" "$way"
    fi
    rm -f "$to/out"
}

door "the file, by its sum" 0 "$inside/a.md" "$quest" attachments/looks/a.md "$whole"
door "the file, by another's sum" 65/bytes - "$quest" attachments/looks/a.md "$secret"
door "a file of the most it may be" 0 "$inside/most.bin" "$quest" attachments/looks/most.bin "$most"
door "a file a byte past the most" 65/big - "$quest" attachments/looks/past.bin "$past"
door "a file not here yet" 66/later - "$quest" attachments/looks/none.md "$whole"
door "a quest not here" 66/later - QEST-20261109-NOTHER attachments/looks/a.md "$whole"
door "a link at its name" 77/never - "$quest" attachments/looks/link.txt "$secret"
door "a link at a folder on its way" 77/never - "$quest" attachments/aside/secret.txt "$secret"
door "a quest's folder that is a link" 77/never - QEST-20261109-LINKED attachments/looks/a.md \
    "$whole"
door "a quest's folder that is a link to nothing" 77/never - QEST-20261109-DANGLE \
    attachments/looks/a.md "$whole"
door "a folder where a file is asked" 77/never - "$quest" attachments/looks/folder "$whole"
door "a link that points nowhere" 77/never - "$quest" attachments/looks/dangling.txt "$whole"
door "a file this account can't read" 1/unread - "$quest" attachments/looks/shut.md "$shut"
door "a quest that steps out of the folder" 64/help - "../else" secret.txt "$secret"
door "a quest that is the folder itself" 64/help - . "$quest/attachments/looks/a.md" "$whole"
door "a path with a step up" 64/help - "$quest" attachments/looks/../looks/a.md "$whole"
door "a path with an empty step" 64/help - "$quest" attachments//looks/a.md "$whole"
door "a path with a step that is itself" 64/help - "$quest" attachments/./looks/a.md "$whole"
door "a path that opens on a slash" 64/help - "$quest" /attachments/looks/a.md "$whole"
door "a path that ends on a slash" 64/help - "$quest" attachments/looks/a.md/ "$whole"
door "a sum that is no sum" 64/help - "$quest" attachments/looks/a.md ""
door "a sum in capitals" 64/help - "$quest" attachments/looks/a.md "${whole^^}"
door "a sum a letter short" 64/help - "$quest" attachments/looks/a.md "${whole%?}"
door "a name with a space" 0 "$inside/a file.md" "$quest" "attachments/looks/a file.md" "$spaced"
door "a name led by a dash" 0 "$inside/-n.md" "$quest" attachments/looks/-n.md "$dashed"

# A folder standing where the copy goes is never copied into: it ends 1,
# said, the folder left empty and nothing of the run's beside it.
mkdir "$to/stands"
code=0
env PATH=/nowhere "$program" "$quests" "$quest" attachments/looks/a.md "$whole" "$to/stands" \
    2> "$work/said" || code=$?
[ "$code" = 1 ] || fail "a folder where the copy goes: it ended $code, where 1 is wanted"
[ -s "$work/said" ] || fail "a folder where the copy goes: it said nothing of why"
ends_by "a folder where the copy goes" stands
laid=$(ls -A "$to")
within=$(ls -A "$to/stands")
[ "$laid" = stands ] || fail "a folder where the copy goes: it left $laid beside it"
[ -z "$within" ] || fail "a folder where the copy goes: $within was laid inside it"
rmdir "$to/stands"

# Asked for its help it answers on its output alone, opening with its
# name, and ends 0; given too few words or too many it copies nothing,
# says so and ends 64.
code=0
help=$(env PATH=/nowhere "$program" --help 2> "$work/said") || code=$?
[ "$code" = 0 ] || fail "its help: it ended $code, where 0 is wanted"
[ "${help%% *}" = look-whole ] || fail "its help: it opens with ${help%% *}, not its name"
said=$(< "$work/said")
[ -z "$said" ] || fail "its help: it said $said on its error stream"
# miscounted WORD...: given these words, some count other than five.
miscounted() {
    local code=0 laid
    env PATH=/nowhere "$program" "$@" 2> "$work/said" || code=$?
    [ "$code" = 64 ] || fail "$# words: it ended $code, where 64 is wanted"
    [ -s "$work/said" ] || fail "$# words: it said nothing of why"
    ends_by "$# words" help
    laid=$(ls -A "$to")
    [ -z "$laid" ] || fail "$# words: $laid was laid"
}
miscounted
miscounted "$quests" "$quest" attachments/looks/a.md "$whole"
miscounted "$quests" "$quest" attachments/looks/a.md "$whole" "$to/out" more

# A folder to copy to that can't be written ends 1, said, with nothing
# laid there.
code=0
env PATH=/nowhere "$program" "$quests" "$quest" attachments/looks/a.md "$whole" \
    "$work/shut/out" 2> "$work/said" || code=$?
[ "$code" = 1 ] || fail "a folder that can't be written: it ended $code, where 1 is wanted"
[ -s "$work/said" ] || fail "a folder that can't be written: it said nothing of why"
ends_by "a folder that can't be written" begun
laid=$(ls -A "$work/shut")
[ -z "$laid" ] || fail "a folder that can't be written: $laid was laid there"
chmod 700 "$work/shut"

rm -rf "$work"
exit "$failed"
