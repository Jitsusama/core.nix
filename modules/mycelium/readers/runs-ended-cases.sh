#!/usr/bin/env bash
# Holds runs-ended.sh to what the runs reader needs of it: a run
# a cell wants that has a file in its road's folder said by its unit as
# passed, failed or stopped, with its code where it has one and when it
# ended, and nothing else of the file; a run with no file, an empty
# one, a link or a folder there left unsaid; a file whose first line is
# no end, or whose time is no second of a day there is, counted and
# never quoted; a file the account can't read counted apart, and a
# folder it can't look into said so; the word alone, another word's
# run and a name no run is laid under read as nothing, a file standing
# where each would be read; a run asked twice said once; a folder that
# isn't there read as no run ended; and three hundred runs read by the
# same two programs as one.
#
# Usage: runs-ended-cases.sh RUNS-ENDED [PATH]
#
# RUNS-ENDED is run with PATH as its whole path, so a program it
# starts that isn't there fails its round: the script by itself is
# given a folder made here that holds jq and awk and nothing else, and
# the program a machine packages is given a path that holds nothing,
# so it is held to bringing its own.
set -euo pipefail

program=$1
work=$(mktemp -d)
trap 'chmod -R u+rwx "$work"; rm -rf "$work"' EXIT
folder=$work/ended
mkdir -p "$folder" "$work/tools"
if [[ $# -ge 2 ]]; then
	tools=$2
else
	tools=$work/tools
	for tool in jq awk; do
		at=$(command -v "$tool")
		ln -s "$at" "$tools/$tool"
	done
fi
# The program, run with that path and no other.
runs_ended=(env PATH="$tools" "$BASH" "$program")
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
	done | "${runs_ended[@]}" read hand "${FOLDER:-$folder}" >"$work/said" 2>"$work/why" || ended=$?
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
# One whose first line runs past the 256 bytes read of it, and one that
# ended on a leap day.
printf 'rc=2 END 2026-12-18T04:15:00Z %0300d %s\n' 0 "$words" >"$folder/long-line"
printf 'rc=0 END 2028-02-29T23:59:59Z\n' >"$folder/leap-day"

asked runs/hand/one-s2-aaaa1111 runs/hand/hgate-two.b_c runs/hand/three-try runs/hand/four \
	runs/hand/no-newline runs/hand/long-line runs/hand/leap-day
says \
	'{"unit":"runs/hand/one-s2-aaaa1111","fields":{"state":"passed","ended":"2026-12-18T04:03:33Z","code":0}}' \
	'{"unit":"runs/hand/hgate-two.b_c","fields":{"state":"failed","ended":"2026-12-18T04:05:00Z","code":1}}' \
	'{"unit":"runs/hand/three-try","fields":{"state":"stopped","ended":"2026-12-18T04:12:30Z"}}' \
	'{"unit":"runs/hand/four","fields":{"state":"failed","ended":"2026-12-18T04:13:00Z","code":74}}' \
	'{"unit":"runs/hand/no-newline","fields":{"state":"passed","ended":"2026-12-18T04:14:00Z","code":0}}' \
	'{"unit":"runs/hand/long-line","fields":{"state":"failed","ended":"2026-12-18T04:15:00Z","code":2}}' \
	'{"unit":"runs/hand/leap-day","fields":{"state":"passed","ended":"2028-02-29T23:59:59Z","code":0}}'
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
# is no unit are read as nothing. A sound file stands where each would
# be read were it taken for a run.
mkdir "$folder/deep" "$folder/other"
for stands in .one-s2-aaaa1111.123.456 deep/more other/one-s2-aaaa1111 -one; do
	printf 'rc=0 END 2026-12-18T04:03:33Z\n' >"$folder/$stands"
done
asked runs/hand runs/other/one-s2-aaaa1111 runs/hand/deep/more runs/hand/other/one-s2-aaaa1111 \
	runs/hand/.one-s2-aaaa1111.123.456 runs/hand/-one refs/hand/one-s2-aaaa1111 \
	runs/hand/../ended/four
says_nothing "none of these names a run of the word"
ended=0
printf 'not json\n{"fields":{}}\n{"unit":7}\n' |
	"${runs_ended[@]}" read hand "$folder" >"$work/said" 2>"$work/why" || ended=$?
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

# A time that is no second of a day there is, which the node would
# refuse, the round ending failed, is counted with them and left unsaid.
at=0
for time in 2026-13-01T00:00:00Z 2026-02-30T00:00:00Z 2027-02-29T00:00:00Z 2026-12-18T24:00:00Z \
	2026-12-18T04:60:00Z 2026-12-18T04:03:60Z 2026-00-10T00:00:00Z 2026-01-00T00:00:00Z \
	9999-12-31T23:59:59Z 0000-01-01T00:00:00Z; do
	at=$((at + 1))
	printf 'rc=0 END %s\n' "$time" >"$folder/no-such-time-$at"
	asked "runs/hand/no-such-time-$at"
	says_nothing "$time is no time the node takes"
	[[ $why == *'1 of the runs wanted of hand'* ]] || fail "$time wasn't counted: $why"
done

# A file the account can't read is counted apart and the round ends 1,
# the runs beside it still said; a folder it can't look into is said
# so, and no run of it is.
printf 'rc=0 END 2026-12-18T04:03:33Z\n' >"$folder/shut"
chmod 000 "$folder/shut"
asked runs/hand/shut runs/hand/four
[[ $ended -eq 1 && $why == *"1 of the runs wanted of hand have a file this account can't read"* ]] ||
	fail "a file the account can't read ended the round $ended: $why"
[[ $said == '{"unit":"runs/hand/four","fields":{"state":"failed","ended":"2026-12-18T04:13:00Z","code":74}}' ]] ||
	fail "beside a file the account can't read it said: $said"
mkdir "$work/shut-folder"
printf 'rc=0 END 2026-12-18T04:03:33Z\n' >"$work/shut-folder/four"
chmod 000 "$work/shut-folder"
FOLDER=$work/shut-folder asked runs/hand/four
[[ $ended -eq 77 && -z $said && $why == *"can't be looked into"* ]] ||
	fail "a folder the account can't look into ended the round $ended, said: $said $why"

# A folder that isn't there is no run ended, and no failure.
FOLDER=$work/none asked runs/hand/one-s2-aaaa1111
says_nothing "the folder isn't there"

# Asked wrongly it ends 64 and reads nothing.
for wrong in "look hand $folder" "read Hand $folder" "read hand ended" "read hand" \
	"read hand $folder more"; do
	ended=0
	# shellcheck disable=SC2086 # Each word is an argument of its own.
	"${runs_ended[@]}" $wrong </dev/null >"$work/said" 2>"$work/why" || ended=$?
	kept
	[[ $ended -eq 64 && -z $said ]] || fail "asked as '$wrong' it ended $ended and said: $said"
done

# Its help is said with no program but the shell.
ended=0
"${runs_ended[@]}" --help >"$work/said" 2>"$work/why" || ended=$?
kept
[[ $ended -eq 0 && $said == mycelium-runs-ended* ]] || fail "its help ended $ended: $said $why"

# Three hundred runs are read by the same two programs as one: the
# round is counted by the processes it starts, each a line of a trace,
# and its path holds no third program for it to start.
many=()
for ((at = 1; at <= 300; at++)); do
	printf 'rc=0 END 2026-12-18T04:03:33Z\n' >"$folder/many-$at"
	many+=("runs/hand/many-$at")
done
# Runs it traced for each unit given, and counts the programs started.
started() {
	for unit in "$@"; do
		printf '{"unit":"%s","fields":{}}\n' "$unit"
	done | BASH_XTRACEFD=9 env PATH="$tools" "$BASH" -x "$program" read hand "$folder" \
		9>"$work/trace" >"$work/said"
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
