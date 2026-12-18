#!/usr/bin/env bash
# Reads how each run a machine's cells sense ended, for the runs reader
# (runs.nix), from the folder a road lays its ended runs in.
# sense-reader runs it as `runs-ended read` through a wrapper that adds
# the road's word and that folder, hands it the wanted units on its
# input, a JSON line each as `{"unit", "fields"}`, and takes on its
# output what each run that has ended holds, a JSON line each as
# `{"unit", "fields"}`: the node holds a line of a source its table says
# to those two alone.
#
# A unit is `runs/WORD/NAME`, WORD naming the road as the reader's table
# does and NAME the name the run was laid under, which the cell that
# laid it spells. A road says a run's end by a plain file of that name
# in its folder, written whole beside the name and then given it, whose
# first line opens `rc=CODE END TIME`: CODE the run's own end code, one
# to nine digits, or a lowercase word where it ended with no code of its
# own, as one stopped on its asker's word is; TIME when it ended, as
# 2026-12-18T04:03:33Z. What follows on the line, after a space, a colon
# or a semicolon, is the road's own and is never read, and nor is any
# line after the first, so no word of a run's leaves by this.
#
# A run with such a file is said with `state`, passed where its code is
# 0, failed where it is any other number and stopped where it is a word;
# `code`, the number, left out of one that stopped; and `ended`, the
# time. One with no file, an empty one, a link or anything but a plain
# file there has not ended, or not here, and is left unsaid: the node
# tells a cell nothing of it until a round finds it. A run is said again
# each round it is wanted, as it stands, so a cell that senses one that
# ended before it asked is told at the next round, and the node tells
# each cell a reading once. A file whose first line is of another form
# is left unsaid too, and counted in a line of the journal that quotes
# nothing of it.
#
# `runs/WORD` alone is above every run and names none, so it is read as
# nothing: the node tells a named run only to a sense of that very unit.
# A name is read only where it is one a unit's part may be and opens
# with a letter, a digit or `_`, so the file a road is still writing
# beside a name, which opens with a dot, is never read as a run. Only
# the first 256 bytes of a file are read, by the shell itself, and a
# round runs the same two programs however many runs are wanted.
#
# Usage: runs-ended read WORD FOLDER
#
# Asked otherwise it ends 64 and reads nothing. A folder that isn't
# there is read as no run ended, since a road makes its folder as its
# first run ends. Anything that fails ends 75, which the reader takes as
# none read. Its help takes the shape every command of ours does
# (docs/commands.md), by hand.
set -Eeuo pipefail
trap 'exit 75' ERR
export LC_ALL=C

case "${1:-}" in
-h | --help)
	cat <<'EOF'
mycelium-runs-ended  say how the runs cells sense ended

  Reads, for each run named on its input, one JSON line
  a unit as runs/WORD/NAME, the file NAME in FOLDER, where
  a road lays each run that ended with a first line
  rc=CODE END TIME. Says each as a JSON line: its state,
  passed, failed or stopped, its code where it has one and
  when it ended. A run with no file there is left unsaid.
  The runs reader runs it.

USAGE
  mycelium-runs-ended read WORD FOLDER

EXAMPLES
  mycelium-runs-ended read hand /var/lib/runs/ended

EXIT
  0     every run that has ended was said
  64    asked wrongly: not read, a word and a folder
        by its whole path
  75    none was read
EOF
	exit 0
	;;
*) ;;
esac

if [[ $# -ne 3 || $1 != read || ! $2 =~ ^[a-z][a-z0-9-]{0,31}$ || $3 != /* ]]; then
	echo "runs-ended: asked as other than its usage: mycelium-runs-ended read WORD FOLDER" >&2
	exit 64
fi
word=$2
folder=$3

# The names wanted, each once, in the order asked: the last part of a
# unit of three, where it is one a run may be laid under. A line that is
# no JSON, a unit of another word and the word alone name none.
names=$(jq -rR --arg under "runs/$word/" '
	(fromjson? | .unit? // empty | strings)
	| select(startswith($under))
	| .[($under | length):]
	| select(test("^[A-Za-z0-9_][A-Za-z0-9._-]{0,99}$"))
' | awk '!seen[$0]++')
[[ -n $names ]] || exit 0
[[ -d $folder ]] || exit 0

# A run's end as its road writes it: its code or a word, END and a time,
# then nothing, or the road's own words after a space, `:` or `;`.
form='^rc=([0-9]{1,9}|[a-z]{1,16}) END ([0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{2}:[0-9]{2}:[0-9]{2}Z)([ :;].*)?$'
unread=0
said=""
while IFS= read -r name; do
	file=$folder/$name
	if [[ -L $file || ! -f $file || ! -s $file ]]; then
		continue
	fi
	first=""
	IFS= read -r -n 256 first <"$file" 2>/dev/null || true
	if ! [[ $first =~ $form ]]; then
		unread=$((unread + 1))
		continue
	fi
	code=${BASH_REMATCH[1]}
	at=${BASH_REMATCH[2]}
	if [[ $code =~ ^[0-9]+$ ]]; then
		code=$((10#$code))
		if [[ $code -eq 0 ]]; then state=passed; else state=failed; fi
	else
		code=""
		state=stopped
	fi
	said+="$name"$'\t'"$state"$'\t'"$code"$'\t'"$at"$'\n'
done <<<"$names"

if [[ $unread -gt 0 ]]; then
	echo "runs-ended: $unread of the runs wanted of $word have a file whose first line is no end" \
		"this reads (rc=CODE END TIME), and are left unsaid" >&2
fi
[[ -n $said ]] || exit 0
jq -Rc --arg under "runs/$word/" '
	select(length > 0)
	| split("\t")
	| {
		unit: ($under + .[0]),
		fields: (
			{state: .[1], ended: .[3]}
			+ (if .[2] == "" then {} else {code: (.[2] | tonumber)} end)
		)
	}
' <<<"$said"
