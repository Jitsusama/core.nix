#!/usr/bin/env bash
# Reads that the person typed a line to a session, for the typed reader
# (typed.nix), from the record the harness keeps of their lines: a folder
# of files a day, a JSON line each line they said, as `{"at", "session",
# "address", "quest", "machine", "how", "words"}`. sense-reader runs it
# as `typed-lines read` through a wrapper that adds the machine's word
# and the folder, hands it the wanted units on its input, a JSON line
# each as `{"unit", "fields"}`, and takes on its output a JSON line a
# line typed, as `{"unit", "fields"}`: the unit `typed/WORD/ADDRESS`,
# the address the session goes by, and the fields when it was typed, to
# the second, how many characters it holds, a sum that names the line,
# how it came and the quest its session had loaded, by the last part of
# the quest's id, or NONE.
#
# The sum is keyed: the HMAC-SHA-256, under a secret this program makes
# once, of 32 bytes the kernel gives, and keeps in `$STATE_DIRECTORY`,
# which is the account's alone, of the session's address, the second
# the line was typed in and its words, a byte of nothing between each.
# A cell told a line keeps what it was told wherever its conversation
# goes, and a plain sha256 beside a length names a short line to
# whoever tries the few it could be. Keyed, and made of the session
# and the second too, the sum is an id of that one line and no more:
# the same words typed again, or to another session, say another sum,
# so whoever learns one line's words learns nothing of another, and it
# matches nothing anywhere else, the harness's own sum of a line it
# carries on among them. A cell pairs what it is told with a line by
# the session, the second and the length. The secret is said to
# nobody, on no command's line and in no journal; with none to read or
# make, no line is said, and the journal is told when one is made,
# since every sum said before it then matches none after.
#
# Never a word of the line: what is said of one is made of its length
# and its sum alone, a line that can't be read is counted and never
# quoted, and jq's own complaints, which may quote what it read, go
# nowhere. What it writes to its journal is counts.
#
# Only a line typed at a session's window or said to it from outside is
# handed on (`how` of `typed` or `outside`): an answer to a look, a skill
# asked for by name and the words a session was started with are no line
# the person typed to it. A line whose words hold a mark a carried line
# is framed with is one coming back, typed by nobody, and is handed on
# to nobody. A line of a session no wanted unit names is passed by, so
# no cell is told of a session it didn't ask of.
#
# It reads on from where the last round ended, by a byte's count for
# each file kept in `$STATE_DIRECTORY`, so a line is handed on once. One
# line a session is handed on a round: sense-reader keeps the last said
# of a unit, so of two lines to one session the first would be lost. The
# round ends at the second, which the next round opens with, half a
# minute on, and every line after it waits with it, so they are told in
# the order they were typed. A line the round after can't have: one
# typed over five minutes before it is read, as after hours in which no
# cell wanted any, is passed by, since it would be told as typed now,
# and a file nothing was written to in that time is passed whole. A last
# line with no end is a write still under way and is left for the next
# round.
#
# Whether the node took what was said is not told here, so a line said
# in a round whose node took nothing is not said again.
#
# Usage: typed-lines read WORD FOLDER
#
# Asked otherwise it ends 64 and reads nothing. Anything that fails ends
# 75, which the reader takes as none read. Its help takes the shape
# every command of ours does (docs/commands.md), by hand.
set -Eeuo pipefail
trap 'exit 75' ERR
# A line's length is counted in bytes, as the place read on from is.
export LC_ALL=C

case "${1:-}" in
-h | --help)
	cat <<'EOF'
mycelium-typed-lines  say the lines typed to sessions

  Reads the record of the lines the person said to
  sessions, in FOLDER, on from where the last round
  ended, and says each line typed to a session named on
  its input, one JSON line a unit as typed/WORD or
  typed/WORD/ADDRESS: when, how many characters, a sum
  naming that one line, keyed by a secret kept here,
  how it came and its quest. Never its words. One line
  a session a round. The typed reader runs it.

USAGE
  mycelium-typed-lines read WORD FOLDER

EXAMPLES
  mycelium-typed-lines read kestrel ~/.local/state/lines

EXIT
  0     the record was read
  64    asked wrongly: not read, a word and a folder
  75    none was read: the record or the secret
        couldn't be
EOF
	exit 0
	;;
*) ;;
esac

if [[ $# -ne 3 || $1 != read || ! $2 =~ ^[a-z][a-z0-9-]{0,31}$ || -z $3 ]]; then
	echo "typed-lines: asked as other than its usage: mycelium-typed-lines read WORD FOLDER" >&2
	exit 64
fi
word=$2
folder=$3
kept="${STATE_DIRECTORY:?typed-lines keeps where it read to in STATE_DIRECTORY}/read-to"
now=$(date +%s)
# How many seconds old a line may be and still be told as typed now.
fresh=300

# The sessions wanted, by address, or every one where the word alone is.
every=0
declare -A wanted=()
while IFS= read -r unit; do
	case $unit in
	"typed/$word") every=1 ;;
	"typed/$word/"*) wanted[${unit#"typed/$word/"}]=1 ;;
	*) ;;
	esac
done < <(jq -r '.unit // empty' 2>/dev/null || true)
if [[ $every -eq 0 && ${#wanted[@]} -eq 0 ]]; then
	exit 0
fi

# The secret the sums are keyed by, as 64 hex digits, made where none
# is kept or what is kept is no such secret. It is written whole under
# another name and then moved to its own, so a round cut short leaves
# no half of one; moved as a file and never into a folder that stands
# there, and over a link, never through it. mktemp makes a file its
# account alone reads. One round runs at a time, the reader's unit
# being started by one timer, so no two make a secret at once.
secret="$STATE_DIRECTORY/sum-secret"
# Keeps in `key` what is kept there, or nothing where it is no plain
# file to read.
keeps() {
	key=""
	if [[ -f $secret && ! -L $secret && -r $secret ]]; then
		key=$(<"$secret")
	fi
}
keeps
if [[ ! $key =~ ^[0-9a-f]{64}$ ]]; then
	stood="none was kept"
	if [[ -e $secret || -L $secret ]]; then
		stood="what was kept there is none"
	fi
	key=""
	making=""
	if making=$(mktemp "$secret.XXXXXX" 2>/dev/null) &&
		head -c 32 /dev/urandom | od -An -v -tx1 | tr -d ' \n' >"$making" &&
		mv -fT -- "$making" "$secret" 2>/dev/null; then
		keeps
	elif [[ -n $making ]]; then
		rm -f -- "$making"
	fi
	if [[ ! $key =~ ^[0-9a-f]{64}$ ]]; then
		echo "typed-lines: no secret to key a line's sum by could be kept, so none is said" >&2
		exit 75
	fi
	said="typed-lines: a secret to key a line's sum by was made, since $stood"
	echo "$said: no sum said before it matches one said after" >&2
fi
# HMAC's two pads, the secret's 32 bytes and 32 of nothing each set
# against 0x36 and 0x5c, as escapes printf turns into bytes: made here
# of sha256sum, since the secret then goes on no command's line.
inner=""
outer=""
for ((byte = 0; byte < 64; byte++)); do
	of=0
	if [[ $byte -lt 32 ]]; then
		of=$((16#${key:byte*2:2}))
	fi
	printf -v pad '\\x%02x' "$((of ^ 0x36))"
	inner+=$pad
	printf -v pad '\\x%02x' "$((of ^ 0x5c))"
	outer+=$pad
done

# Where each file was read to, a count of bytes and the file's name a
# line. A line that isn't those two keeps nothing.
declare -A read_to=()
if [[ -s $kept ]]; then
	while read -r at name; do
		if [[ $at =~ ^[0-9]{1,15}$ && $name =~ ^[A-Za-z0-9.-]+$ ]]; then
			read_to[$name]=$at
		fi
	done <"$kept"
fi

# What a line of the record is, in one word, with what is said of one
# to hand on: its session's address, when it was typed, how it came,
# its quest and its length. The words go no further than this. Each
# pattern is held to the whole of what it reads (`\A` to `\z`), since
# `^` and `$` would take a line of several.
read -r -d '' judged <<'EOF' || true
def id: type == "string" and test("\\A[A-Z0-9]{1,32}\\z");
if type != "object"
  or (.how | type) != "string" or (.words | type) != "string"
  or (.at | type) != "string"
then "unread"
elif .how != "typed" and .how != "outside" then "other"
elif (.words | contains("[A line the person typed, carried whole by the harness: "))
  or (.words | contains("[The line ends.]"))
then "carried"
else
  (try (.at | sub("\\.[0-9]+Z\\z"; "Z") | fromdateiso8601) catch null) as $when
  | (if .quest == null then "NONE"
     elif (.quest | type) == "string" and (.quest | test("\\A[A-Z]+-[0-9]+-[A-Z0-9]{1,32}\\z"))
     then .quest | sub("\\A.*-"; "")
     else null end) as $quest
  | (.words | length) as $chars
  | if $when == null or $quest == null or (.address | id | not) or $chars >= 1000000000
    then "unread"
    elif $now - $when > $fresh then "old"
    else ["fresh", .address, ($when | todate), .how, $quest, $chars] | join(" ")
    end
end
EOF

handed=0
waits=0
passed=0
other=0
carried=0
old=0
unread=0
declare -A told=()
declare -A next=()

# Keeps in `saying` the line `line` of the session `address` as its
# unit holds it, or nothing where its sum can't be made. It ends well
# either way, so a line that can't be said is counted, not the end of
# the round. The words go from jq to the sum by a pipe and through no
# variable, which would drop a line's last newlines.
says() {
	local line=$1 address=$2 when=$3 how=$4 quest=$5 chars=$6 sha within at
	saying=""
	within=$({
		printf '%b' "$inner"
		printf '%s\0%s\0' "$address" "$when"
		jq -j '.words' <<<"$line" 2>/dev/null
	} | sha256sum | cut -c1-64) || return 0
	[[ $within =~ ^[0-9a-f]{64}$ ]] || return 0
	sha=$outer
	for ((at = 0; at < 64; at += 2)); do
		sha+="\\x${within:at:2}"
	done
	sha=$(printf '%b' "$sha" | sha256sum | cut -c1-64) || return 0
	[[ $sha =~ ^[0-9a-f]{64}$ && $chars =~ ^[0-9]{1,9}$ ]] || return 0
	saying=$(jq -cn --arg unit "typed/$word/$address" --arg at "$when" \
		--argjson chars "$chars" --arg sha "$sha" --arg how "$how" \
		--arg quest "$quest" \
		'{unit: $unit,
		  fields: {at: $at, chars: $chars, sha: $sha, how: $how, quest: $quest}}') || saying=""
}

# Reads `file`, named `name`, on from the byte `from`, saying each line
# to hand on, and keeps where the next round reads on from. It ends
# having set `waits` where a second line to one session stopped it.
reads() {
	local file=$1 name=$2 from=$3 line kind address when how quest chars
	local at=$from
	while IFS= read -r line; do
		kind=unread
		read -r kind address when how quest chars < <(
			jq -r --argjson now "$now" --argjson fresh "$fresh" "$judged" <<<"$line" 2>/dev/null ||
				echo unread
		) || true
		case $kind in
		fresh)
			if [[ $every -eq 0 && -z ${wanted[$address]:-} ]]; then
				passed=$((passed + 1))
			elif [[ -n ${told[$address]:-} ]]; then
				waits=1
				break
			else
				says "$line" "$address" "$when" "$how" "$quest" "$chars"
				if [[ -n $saying ]]; then
					printf '%s\n' "$saying"
					told[$address]=1
					handed=$((handed + 1))
				else
					unread=$((unread + 1))
				fi
			fi
			;;
		other) other=$((other + 1)) ;;
		carried) carried=$((carried + 1)) ;;
		old) old=$((old + 1)) ;;
		*) unread=$((unread + 1)) ;;
		esac
		at=$((at + ${#line} + 1))
	# A file gone since it was listed reads as nothing more written.
	done < <(tail -c "+$((from + 1))" -- "$file" || true)
	next[$name]=$at
}

shopt -s nullglob
whole=0
for file in "$folder"/????-??-??-from-*.jsonl; do
	name=${file##*/}
	# A record is plain files; a link's words are somewhere else's.
	if [[ -L $file || ! -f $file || ! $name =~ ^[A-Za-z0-9.-]+$ ]]; then
		continue
	fi
	size=$(stat -c %s -- "$file")
	written=$(stat -c %Y -- "$file")
	from=${read_to[$name]:-0}
	# A file shorter than it was read to was made again.
	if [[ $from -gt $size ]]; then
		from=0
	fi
	if [[ $waits -eq 1 ]]; then
		next[$name]=$from
	elif [[ $from -eq $size ]]; then
		next[$name]=$size
	elif [[ $((now - written)) -gt $fresh ]]; then
		# Nothing was written to it since a line could be told as new.
		next[$name]=$size
		whole=$((whole + 1))
	else
		reads "$file" "$name" "$from"
	fi
done

fresh_kept=$(mktemp "$kept.XXXXXX")
for name in "${!next[@]}"; do
	printf '%s %s\n' "${next[$name]}" "$name"
done >"$fresh_kept"
mv -f -- "$fresh_kept" "$kept"

said="typed-lines: $handed handed on"
if [[ $waits -eq 1 ]]; then
	said+=", a second line to one session and all after it kept for the next round"
fi
said+="; passed by: $passed of sessions no cell wanted, $other no typed line, $carried carried"
said+=" back, $old typed over $fresh s ago, $unread unread, $whole files not written to since"
echo "$said" >&2
