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
# each cell a reading once. A file whose first line is of another form,
# or whose time is no second of a day of the years 1 to 9998, which
# the node would refuse, is left unsaid too, and counted in a line of
# the journal that quotes nothing of it. So is a file the account
# can't read, counted apart, and the round then ends 1: some were read.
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
# first run ends; one that is there and that the account can't look
# into ends 77 and says so, since every cell would otherwise wait on
# runs that ended with nothing said of why. Anything else that fails
# ends 75, as the other readers' programs do, which the reader takes
# as none read. Its help takes the shape every command of ours does
# (docs/commands.md), by hand.
set -Eeuo pipefail
trap 'exit 75' ERR
export LC_ALL=C

case "${1:-}" in
-h | --help)
	# Said by the shell itself, so the program needs no more than it
	# reads with.
	mapfile -t help <<'EOF'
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
  1     some were said: a file couldn't be read
  64    asked wrongly: not read, a word and a folder
        by its whole path
  75    none was read
  77    the folder can't be looked into
EOF
	printf '%s\n' "${help[@]}"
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
if [[ ! -r $folder || ! -x $folder ]]; then
	echo "runs-ended: the folder $word lays its ended runs in can't be looked into by this" \
		"account, so no run of it is said" >&2
	exit 77
fi

# A run's end as its road writes it: its code or a word, END and a time,
# then nothing, or the road's own words after a space, `:` or `;`.
form='^rc=([0-9]{1,9}|[a-z]{1,16}) END ([0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{2}:[0-9]{2}:[0-9]{2}Z)([ :;].*)?$'

# Says in `timely` whether a time of that form is a second of a day
# there is, in the years 1 to 9998: the node takes a time only where
# it is one, and a round whose line it refuses ends failed, each round
# for as long as a cell wants that run.
weigh_time() {
	local year=$((10#${1:0:4})) month=$((10#${1:5:2})) day=$((10#${1:8:2}))
	local hour=$((10#${1:11:2})) minute=$((10#${1:14:2})) second=$((10#${1:17:2}))
	local days=31
	case $month in
	4 | 6 | 9 | 11) days=30 ;;
	2)
		days=28
		if ((year % 4 == 0 && (year % 100 != 0 || year % 400 == 0))); then days=29; fi
		;;
	*) ;;
	esac
	timely=$((year >= 1 && year <= 9998 && month >= 1 && month <= 12 && day >= 1 && day <= days && \
		hour <= 23 && minute <= 59 && second <= 59))
}

unread=0
shut=0
timely=0
said=""
while IFS= read -r name; do
	file=$folder/$name
	if [[ -L $file || ! -f $file || ! -s $file ]]; then
		continue
	fi
	if [[ ! -r $file ]]; then
		shut=$((shut + 1))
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
	weigh_time "$at"
	if [[ $timely -eq 0 ]]; then
		unread=$((unread + 1))
		continue
	fi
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
ended=0
if [[ $shut -gt 0 ]]; then
	echo "runs-ended: $shut of the runs wanted of $word have a file this account can't read," \
		"and are left unsaid" >&2
	ended=1
fi
[[ -n $said ]] || exit "$ended"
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
exit "$ended"
