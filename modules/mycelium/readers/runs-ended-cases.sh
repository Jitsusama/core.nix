#!/usr/bin/env bash
# Holds runs-ended.sh to what the runs reader needs of it: a run
# a cell wants that has a file in its road's folder said by its unit as
# passed, failed or stopped, with its code where it has one and when it
# ended, and nothing else of the file; a run with no file, an empty
# one, a link or a folder there left unsaid; a file whose first line is
# no end counted and never quoted; the word alone, another word's run
# and a name no run is laid under read as nothing; a run asked twice
# said once; a folder that isn't there read as no run ended; and three
# hundred runs read by the same two programs as one.
#
# Usage: runs-ended-cases.sh RUNS-ENDED
set -euo pipefail

program=$1
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
folder=$work/ended
mkdir -p "$folder"
# Words no output may hold a part of, whatever is said of their run.
words="planted-words of-a-run"

fail() {
	echo "runs-ended: $*" >&2
	exit 1
}

# Keeps what the last run said and what it wrote of itself, and holds
# that neither has a word of a run's file in it.
kept() {
	said=$(<"$work/said")
	why=$(<"$work/why")
	if [[ $said$why == *planted-words* || $said$why == *of-a-run* ]]; then
		fail "a word of a run's file was said: $said $why"
	fi
}

# Runs runs-ended asked for each unit given, in the folder FOLDER names
# or the one made here, keeping how it ended, what it said and what it
# wrote of itself.
asked() {
	ended=0
	for unit in "$@"; do
		printf '{"unit":"%s","fields":{}}\n' "$unit"
	done | bash "$program" read hand "${FOLDER:-$folder}" >"$work/said" 2>"$work/why" || ended=$?
	kept
}

# Holds what was last said to the lines given, in their order, and that
# the round ended well.
says() {
	local want
	want=$(printf '%s\n' "$@")
	[[ $ended -eq 0 ]] || fail "a round ended $ended: $why"
	[[ $said == "$want" ]] || fail "it said: $said, not: $want"
}

says_nothing() {
	[[ $ended -eq 0 ]] || fail "a round ended $ended: $why"
	[[ -z $said ]] || fail "$1, and it said: $said"
}

# A run that passed, one that failed, one stopped on a word and one
# whose road wrote more after the time, each with lines after the first.
printf 'rc=0 END 2026-12-18T04:03:33Z began 2026-12-18T04:00:01Z\nout: %s\n' "$words" \
	>"$folder/one-s2-aaaa1111"
printf 'rc=1 END 2026-12-18T04:05:00Z began 2026-12-18T04:04:00Z\n%s\n' "$words" \
	>"$folder/hgate-two.b_c"
printf 'rc=ended END 2026-12-18T04:12:30Z: %s\n' "$words" >"$folder/three-try"
printf 'rc=074 END 2026-12-18T04:13:00Z; %s\n' "$words" >"$folder/four"
printf 'rc=0 END 2026-12-18T04:14:00Z' >"$folder/no-newline"

asked runs/hand/one-s2-aaaa1111 runs/hand/hgate-two.b_c runs/hand/three-try runs/hand/four \
	runs/hand/no-newline
says \
	'{"unit":"runs/hand/one-s2-aaaa1111","fields":{"state":"passed","ended":"2026-12-18T04:03:33Z","code":0}}' \
	'{"unit":"runs/hand/hgate-two.b_c","fields":{"state":"failed","ended":"2026-12-18T04:05:00Z","code":1}}' \
	'{"unit":"runs/hand/three-try","fields":{"state":"stopped","ended":"2026-12-18T04:12:30Z"}}' \
	'{"unit":"runs/hand/four","fields":{"state":"failed","ended":"2026-12-18T04:13:00Z","code":74}}' \
	'{"unit":"runs/hand/no-newline","fields":{"state":"passed","ended":"2026-12-18T04:14:00Z","code":0}}'
[[ -z $why ]] || fail "a round of sound files wrote of itself: $why"

# A run that hasn't ended, and what stands under a name that is no
# plain file holding a line, are left unsaid and are no failure.
: >"$folder/empty"
ln -s one-s2-aaaa1111 "$folder/linked"
mkdir "$folder/a-folder"
asked runs/hand/still-running runs/hand/empty runs/hand/linked runs/hand/a-folder
says_nothing "none of these has ended"
[[ -z $why ]] || fail "a run that hasn't ended was written of: $why"

# The word alone is above every run and names none; another word's run,
# a unit deeper than a run, a name no run is laid under and a line that
# is no unit are read as nothing.
printf 'rc=0 END 2026-12-18T04:03:33Z\n' >"$folder/.one-s2-aaaa1111.123.456"
asked runs/hand runs/other/one-s2-aaaa1111 runs/hand/one-s2-aaaa1111/more \
	runs/hand/.one-s2-aaaa1111.123.456 runs/hand/-one refs/hand/one-s2-aaaa1111
says_nothing "none of these names a run of the word"
ended=0
printf 'not json\n{"fields":{}}\n{"unit":7}\n' |
	bash "$program" read hand "$folder" >"$work/said" 2>"$work/why" || ended=$?
kept
says_nothing "no line named a unit"

# A file whose first line is no end is counted, never quoted, and the
# runs beside it are still said; a run asked twice is said once.
printf '%s\nrc=0 END 2026-12-18T04:03:33Z\n' "$words" >"$folder/other-form"
printf 'rc=0 END yesterday %s\n' "$words" >"$folder/no-time"
printf 'rc=0 END 2026-12-18T04:03:33Z%s\n' "$words" >"$folder/run-on"
printf 'RC=0 END 2026-12-18T04:03:33Z\n' >"$folder/capitals"
printf 'rc=1234567890 END 2026-12-18T04:03:33Z\n' >"$folder/ten-digits"
asked runs/hand/other-form runs/hand/four runs/hand/no-time runs/hand/run-on runs/hand/capitals \
	runs/hand/ten-digits runs/hand/four
says '{"unit":"runs/hand/four","fields":{"state":"failed","ended":"2026-12-18T04:13:00Z","code":74}}'
[[ $why == *'5 of the runs wanted of hand'* ]] ||
	fail "five files of another form weren't counted: $why"

# A folder that isn't there is no run ended, and no failure.
FOLDER=$work/none asked runs/hand/one-s2-aaaa1111
says_nothing "the folder isn't there"

# Asked wrongly it ends 64 and reads nothing.
for wrong in "look hand $folder" "read Hand $folder" "read hand ended" "read hand" \
	"read hand $folder more"; do
	ended=0
	# shellcheck disable=SC2086 # Each word is an argument of its own.
	bash "$program" $wrong </dev/null >"$work/said" 2>"$work/why" || ended=$?
	kept
	[[ $ended -eq 64 && -z $said ]] || fail "asked as '$wrong' it ended $ended and said: $said"
done

# Three hundred runs are read by the same two programs as one: the
# round is counted by the processes it starts, each a line of a trace.
many=()
for ((at = 1; at <= 300; at++)); do
	printf 'rc=0 END 2026-12-18T04:03:33Z\n' >"$folder/many-$at"
	many+=("runs/hand/many-$at")
done
# Runs it traced for each unit given, and counts the programs started.
started() {
	for unit in "$@"; do
		printf '{"unit":"%s","fields":{}}\n' "$unit"
	done | BASH_XTRACEFD=9 bash -x "$program" read hand "$folder" 9>"$work/trace" >"$work/said"
	programs=$(grep -cE '^\++ (jq|awk) ' "$work/trace" || true)
}
started runs/hand/many-1
few=$programs
started "${many[@]}"
most=$programs
mapfile -t lines <"$work/said"
[[ ${#lines[@]} -eq 300 ]] || fail "of 300 runs it said ${#lines[@]}"
[[ $few -eq $most && $few -gt 0 ]] ||
	fail "one run started $few programs and three hundred started $most"
echo "runs-ended: every case holds"
