#!/usr/bin/env bash
# Holds readers/typed-lines.sh to what the typed reader needs of it: a
# line the person typed to a wanted session said once, by its unit, with
# when, how many characters, the sum of its words keyed by a secret it
# keeps, how it came and its quest, and never a word of it or of the
# secret, to its output or its journal; a line
# that came any other way, one carried back, one typed too long ago and
# one of a session nobody wanted passed by; one line a session a round,
# the next and all after it kept for the round after; and a line still
# being written left until it ends. The marks it knows a carried line by
# are held to the harness's own.
#
# Usage: tests/typed-lines.sh TYPED-LINES LINE-NEED
#
# LINE-NEED is the harness's file that frames a carried line
# (harness/lib/mesh/line-need.ts). The record is made here, each line
# with the time it is written at, so the script's own clock judges it.
set -euo pipefail

typed=$1
frames=$2
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
export STATE_DIRECTORY=$work/state
folder=$work/own-lines
mkdir -p "$STATE_DIRECTORY" "$folder"
record=$folder/2026-12-16-from-kestrel.jsonl
# Words no output may hold a part of, whatever is said of their line.
secret="planted-words of-his"
# Where the script keeps the secret its sums are keyed by, and one
# planted there so a sum can be held to what HMAC-SHA-256 makes of it:
# the sums below were made by another program's HMAC, not this one's.
kept=$STATE_DIRECTORY/sum-secret
planted=000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f
printf '%s' "$planted" >"$kept"

fail() {
	echo "typed-lines: $*" >&2
	exit 1
}

# A time as the record writes one, `ago` seconds before now.
at() {
	local now
	now=$(date +%s)
	date -u -d "@$((now - $1))" +%Y-%m-%dT%H:%M:%S.123Z
}

# Writes a line of the record: how it came, to which address, on which
# quest (or null), its words, and how many seconds ago.
line() {
	local when
	when=$(at "${5:-0}")
	jq -cn --arg at "$when" --arg how "$1" --arg address "$2" --arg quest "$3" \
		--arg words "$4" \
		'{at: $at, session: "01a27e4b-f9bc-72c9-8c08-bb9330225940", address: $address,
		  quest: (if $quest == "null" then null else $quest end), machine: "kestrel",
		  how: $how, words: $words}' >>"$record"
}

# Runs typed-lines asked for each unit given, keeping how it ended,
# what it said and what it wrote of itself.
asked() {
	ended=0
	for unit in "$@"; do
		printf '{"unit":"%s","fields":{}}\n' "$unit"
	done | bash "$typed" read kestrel "$folder" >"$work/said" 2>"$work/why" || ended=$?
	said=$(<"$work/said")
	why=$(<"$work/why")
	saidLines=$(wc -l <"$work/said")
	[[ $said != *planted* && $why != *planted* ]] ||
		fail "a word of a line was said: $said $why"
	if [[ -f $kept && -s $kept ]]; then
		local key
		key=$(<"$kept")
		[[ $said != *"$key"* && $why != *"$key"* ]] ||
			fail "the secret a sum is keyed by was said"
	fi
}

# The field `field` of the one line said of the session `address`.
field() {
	jq -r --arg unit "typed/kestrel/$1" --arg field "$2" \
		'select(.unit == $unit) | .fields[$field]' "$work/said"
}

# Fails, saying `wrong`, unless that field of that session's line is
# `want`.
is() {
	local got
	got=$(field "$1" "$2")
	[[ $got == "$3" ]] || fail "$4: $said $why"
}

# The plain sha256 of `words`, which no line's sum may be.
plain() {
	printf '%s' "$1" | sha256sum | cut -c1-64
}

# The marks a carried line is framed with are the harness's own.
for mark in '[A line the person typed, carried whole by the harness: ' '[The line ends.]'; do
	grep -qF -- "$mark" "$typed" || fail "the script knows no mark: $mark"
	grep -qF -- "\"$mark\"" "$frames" || fail "the harness frames no carried line with: $mark"
done

# No record yet reads as nothing typed.
asked typed/kestrel
[ "$ended" -eq 0 ] || fail "a read of no record ended $ended"
[ -z "$said" ] || fail "a read of no record said something: $said"

# A line typed to a session is said by its unit with when, how long,
# its sum, how it came and its quest's last part, and no more.
line typed 3022594A QEST-20261216-GVLPL9 "$secret"
asked typed/kestrel
[ "$ended" -eq 0 ] || fail "a read of one line ended $ended: $why"
[ "$saidLines" -eq 1 ] || fail "one line typed wasn't said once: $said"
keys=$(jq -c 'keys' "$work/said")
[ "$keys" = '["fields","unit"]' ] || fail "a line says more: $said"
keys=$(jq -c '.fields | keys' "$work/said")
[ "$keys" = '["at","chars","how","quest","sha"]' ] ||
	fail "a line's fields aren't the five: $said"
is 3022594A chars "${#secret}" "its length wasn't said"
is 3022594A sha a0309a8b2121e4b86fd9b69de2abfd45bc0eb5c2ceeac67dda47c8dd45f9713f \
	"its sum wasn't the one its secret keys"
got=$(field 3022594A sha)
bare=$(plain "$secret")
[[ $got != "$bare" ]] || fail "a line's sum is the plain sha256 of its words"
is 3022594A how typed "how it came wasn't said"
is 3022594A quest GVLPL9 "its quest wasn't said"
when=$(field 3022594A at)
[[ $when =~ ^2[0-9]{3}-[0-9]{2}-[0-9]{2}T[0-9:]{8}Z$ ]] ||
	fail "when it was typed wasn't said to the second: $said"
[[ $why == "typed-lines: 1 handed on; "* ]] || fail "the round wasn't counted: $why"

# It is said once: the next round reads on from where this one ended.
asked typed/kestrel
[ -z "$said" ] || fail "a line was said twice: $said"

# A line from outside is said so, and a session on no quest says NONE.
line outside ZJW0VK null "$secret"
asked typed/kestrel
is ZJW0VK how outside "a line from outside wasn't said"
is ZJW0VK quest NONE "no quest wasn't said as NONE"

# A look's answer, a skill, a session's start, a line carried back and
# one typed over five minutes ago are passed by, and counted.
line look 3022594A null "$secret"
line skill 3022594A null "$secret"
line start 3022594A null "$secret"
line typed 3022594A null "$secret [A line the person typed, carried whole by the harness: x"
line typed 3022594A null "$secret [The line ends.]"
line typed 3022594A null "$secret" 400
asked typed/kestrel
[ -z "$said" ] || fail "a line nobody typed now was said: $said"
[[ $why == *"3 no typed line, 2 carried back, 1 typed over 300 s ago"* ]] ||
	fail "the lines passed by weren't counted: $why"

# What can't be read as a line is counted, never quoted, and the lines
# after it are still read.
{
	echo 'planted-words {not json'
	echo '"planted-words"'
	echo '{"at":"planted","address":"3022594A","quest":null,"how":"typed","words":"planted-words"}'
	echo '{"at":"2026-12-16T10:00:00Z","address":"planted words","how":"typed","words":"x"}'
	echo '{"at":"2026-12-16T10:00:00Z","address":"AB","quest":"planted words","how":"typed","words":"x"}'
} >>"$record"
line typed 3022594A QEST-20261216-GVLPL9 "after"
asked typed/kestrel
[ "$saidLines" -eq 1 ] || fail "a line after unread ones wasn't said: $said $why"
[[ $why == *"5 unread"* ]] || fail "the unread lines weren't counted: $why"

# Only a wanted session's line is said, and the others are passed by
# for good, not kept for a cell that asks later.
line typed 3022594A null "one"
line typed ZJW0VK null "other"
asked typed/kestrel/ZJW0VK
[ "$saidLines" -eq 1 ] || fail "a session nobody wanted was said: $said"
is ZJW0VK chars 5 "the wanted session's line wasn't said"
[[ $why == *"1 of sessions no cell wanted"* ]] || fail "the line passed by wasn't counted: $why"
asked typed/kestrel
[ -z "$said" ] || fail "a line passed by was said to a later asker: $said"

# Another word's units are no ask of this machine's lines.
line typed 3022594A null "one"
asked typed/osprey typed/osprey/3022594A
[ -z "$said" ] || fail "another machine's word was answered: $said"
asked typed/kestrel
[ "$saidLines" -eq 1 ] || fail "a line nobody asked of was passed by unasked: $said"

# Of two lines to one session the first is said, and the second and
# every line after it wait for the next round, in the order typed.
line typed 3022594A null "first"
line typed 3022594A null "second one"
line typed ZJW0VK null "third"
asked typed/kestrel
[ "$saidLines" -eq 1 ] || fail "two lines to one session weren't parted: $said"
is 3022594A chars 5 "the first of two wasn't the one said"
[[ $why == *"kept for the next round"* ]] || fail "the wait wasn't said: $why"
asked typed/kestrel
[ "$saidLines" -eq 2 ] || fail "the lines kept weren't said the round after: $said"
is 3022594A chars 10 "the second of two wasn't said"
is ZJW0VK chars 5 "the line after the second wasn't said"

# Letters past ASCII are counted as characters and summed as written,
# and the line after them is read from the right byte.
line typed 3022594A null "né 字 🙂"
line typed ZJW0VK null "next"
asked typed/kestrel
is 3022594A chars 6 "characters weren't counted"
is 3022594A sha fc4a4358ff9aad957883c55b503fa61c29dca80c60a29a155a275534f3c94974 \
	"letters past ASCII weren't summed as written"
is ZJW0VK chars 4 "the line after them wasn't read"

# A line still being written is left, and said once it ends.
when=$(at 0)
unended=$(jq -cn --arg at "$when" \
	'{at: $at, address: "3022594A", quest: null, how: "typed", words: "whole"}')
printf '%s' "$unended" >>"$record"
asked typed/kestrel
[ -z "$said" ] || fail "a line with no end was said: $said"
echo >>"$record"
asked typed/kestrel
is 3022594A chars 5 "a line wasn't said once it ended"

# A file nothing was written to in five minutes is passed whole, a new
# day's file is read from its start, and a link is never read.
old=$folder/2026-12-14-from-kestrel.jsonl
jq -cn --arg at "$when" \
	'{at: $at, address: "3022594A", quest: null, how: "typed", words: "stale"}' >"$old"
touch -d '10 minutes ago' "$old"
record=$folder/2026-12-17-from-kestrel.jsonl
line typed ZJW0VK null "new day"
ln -s "$old" "$folder/2026-12-18-from-kestrel.jsonl"
asked typed/kestrel
[ "$saidLines" -eq 1 ] || fail "a new day's file wasn't read alone: $said $why"
is ZJW0VK chars 7 "a new day's line wasn't said"
[[ $why == *"1 files not written to since"* ]] || fail "the file passed whole wasn't counted: $why"

# A file made again shorter is read from its start.
: >"$record"
line typed ZJW0VK null "again"
asked typed/kestrel
is ZJW0VK chars 5 "a file made again wasn't read from its start"

# Nothing wanted reads nothing and keeps its place.
line typed ZJW0VK null "unasked"
asked
[ "$ended" -eq 0 ] || fail "a read of nothing wanted ended $ended"
[ -z "$said$why" ] || fail "a read of nothing wanted said something: $said $why"
asked typed/kestrel
[ "$saidLines" -eq 1 ] || fail "a line typed while nothing was wanted was lost: $said"

# A secret whose bytes meet HMAC's pads, and one of nothing, keys as
# any other.
printf '%s' 365c00ff365c00ff365c00ff365c00ff365c00ff365c00ff365c00ff365c00ff >"$kept"
line typed ZJW0VK null "yes"
asked typed/kestrel
is ZJW0VK sha 71b84c9070be07576741f44e2717898e9f4755d0e32e5fb8795bca7176ff4fc3 \
	"a secret whose bytes meet the pads keyed wrongly"

# With no secret kept one is made, for the account alone, and the same
# words then say the same sum each time and never their plain sha256.
rm -f -- "$kept"
line typed ZJW0VK null "yes"
asked typed/kestrel
[ "$ended" -eq 0 ] || fail "with no secret kept it ended $ended: $why"
made=$(<"$kept")
[[ $made =~ ^[0-9a-f]{64}$ && $made != "$planted" ]] ||
	fail "no secret was made where none was kept"
mode=$(stat -c %a -- "$kept")
[ "$mode" = 600 ] || fail "the secret made is open to more than its account"
first=$(field ZJW0VK sha)
bare=$(plain yes)
[[ $first =~ ^[0-9a-f]{64}$ && $first != "$bare" ]] ||
	fail "a short line's sum is its plain sha256: $said"
line typed ZJW0VK null "yes"
asked typed/kestrel
is ZJW0VK sha "$first" "the same words said another sum under the same secret"
[ "$(<"$kept")" = "$made" ] || fail "a secret kept was made again"

# Another secret says another sum, so a sum is an id on one machine.
printf '%s' "$planted" >"$kept"
line typed ZJW0VK null "yes"
asked typed/kestrel
got=$(field ZJW0VK sha)
[[ $got != "$first" ]] || fail "two secrets said one sum of the same words"

# What is kept there and is no secret is made again, never keyed by.
printf 'short' >"$kept"
line typed ZJW0VK null "yes"
asked typed/kestrel
[ "$saidLines" -eq 1 ] || fail "a line wasn't said once its secret was made again: $said $why"
[[ $(<"$kept") =~ ^[0-9a-f]{64}$ ]] || fail "what was no secret was kept"

# Where no secret can be kept no line is said, it ends 75, and the
# line is said once one can.
rm -f -- "$kept"
mkdir -- "$kept"
line typed ZJW0VK null "yes"
asked typed/kestrel
[ "$ended" -eq 75 ] || fail "with no secret to keep it ended $ended, not 75"
[ -z "$said" ] || fail "a line was said with no secret to key its sum: $said"
rm -rf -- "$kept"
asked typed/kestrel
[ "$saidLines" -eq 1 ] || fail "a line wasn't said once a secret could be kept: $said $why"

# Asked wrongly it ends 64, and its help ends 0.
for words in "" "read" "read kestrel" "read Kestrel $folder" "write kestrel $folder"; do
	ended=0
	read -ra each <<<"$words"
	bash "$typed" "${each[@]}" </dev/null >/dev/null 2>&1 || ended=$?
	[ "$ended" -eq 64 ] || fail "asked as '$words' it ended $ended, not 64"
done
bash "$typed" --help | grep -q '^USAGE$' || fail "its help has no usage"

# With nowhere to keep its place it reads none, and says 75.
ended=0
echo '{"unit":"typed/kestrel","fields":{}}' |
	STATE_DIRECTORY=$work/nowhere bash "$typed" read kestrel "$folder" >/dev/null 2>&1 || ended=$?
[ "$ended" -eq 75 ] || fail "with no state folder it ended $ended, not 75"
