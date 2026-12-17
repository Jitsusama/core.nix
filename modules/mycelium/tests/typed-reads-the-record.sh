#!/usr/bin/env bash
# Holds the program a machine's typed reader is told for its word to
# reading the harness's record of the person's lines, in the home
# realm's folder of the account's state, under that word, half a round
# short of its half minute; and holds that program, as the machine
# packages it, to every case the script is held to
# (tests/typed-lines.sh), so what it runs with is all it needs.
#
# Usage: tests/typed-reads-the-record.sh EXECSTART WORD RECORD CASES LINE-NEED
#
# EXECSTART is the reader unit's whole command, whose `--hosts` names
# the file of hosts it is told; WORD the machine's word and RECORD the
# folder its record is kept in; CASES is tests/typed-lines.sh and
# LINE-NEED the harness's file it reads the marks of a carried line in.
set -euo pipefail

reader=$1
word=$2
record=$3
cases=$4
frames=$5
fail() {
	echo "typed-reads-the-record: $*" >&2
	exit 1
}

read -ra words <<<"$reader"
told=""
for i in "${!words[@]}"; do
	if [[ ${words[i]} == --hosts ]]; then told=${words[i + 1]}; fi
done
[[ -n $told ]] || fail "the reader names no file of hosts: $reader"
hosts=$(jq -c '.hosts | keys' "$told")
[[ $hosts == "[\"$word\"]" ]] || fail "the reader's one host isn't the machine's word: $hosts"
# Told half a round short of the half minute it reads by, so a round
# that comes a moment sooner than the one before isn't passed by.
every=$(jq -r --arg word "$word" '.hosts[$word].every' "$told")
[[ $every == 15 ]] || fail "the reader is told to read each $every s, not 15: $told"

program=$(jq -r --arg word "$word" '.hosts[$word].programs[0]' "$told")
runs=$(grep '^exec ' "$program")
read -ra run <<<"$runs"
# The program hands on its first word, written as the shell reads it.
first=\"\$1\"
[[ ${run[2]} == "$first" && ${run[3]} == "$word" && ${run[4]} == "$record" && ${#run[@]} -eq 5 ]] ||
	fail "the word's program doesn't read $record as $word: ${run[*]}"

bash "$cases" "${run[1]}" "$frames"
