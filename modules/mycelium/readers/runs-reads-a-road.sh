#!/usr/bin/env bash
# Holds the program a machine's runs reader is told for a road's word
# to reading the folder the machine names for that word, in every round
# that wants it; and holds that program, as the machine packages it, to
# every case the script is held to (runs-ended-cases.sh), so what it
# runs with is all it needs.
#
# Usage: runs-reads-a-road.sh EXECSTART WORD FOLDER CASES
#
# EXECSTART is the reader unit's whole command, whose `--hosts` names
# the file of hosts it is told; WORD the road's word and FOLDER the
# folder the machine names for it; CASES is runs-ended-cases.sh.
set -euo pipefail

reader=$1
word=$2
folder=$3
cases=$4
fail() {
	echo "runs-reads-a-road: $*" >&2
	exit 1
}

read -ra words <<<"$reader"
told=""
for i in "${!words[@]}"; do
	if [[ ${words[i]} == --hosts ]]; then told=${words[i + 1]}; fi
done
[[ -n $told ]] || fail "the reader names no file of hosts: $reader"
hosts=$(jq -c '.hosts | keys' "$told")
[[ $hosts == "[\"$word\"]" ]] || fail "the reader's one host isn't the road's word: $hosts"
# Read in every round that wants it, since a round is started by the
# folder moving and may come a moment after the last.
every=$(jq -r --arg word "$word" '.hosts[$word].every' "$told")
[[ $every == 0 ]] || fail "the reader is told to read each $every s, not in every round: $told"

program=$(jq -r --arg word "$word" '.hosts[$word].programs[0]' "$told")
runs=$(grep '^exec ' "$program")
read -ra run <<<"$runs"
# The program hands on its first word, written as the shell reads it.
first=\"\$1\"
[[ ${run[2]} == "$first" && ${run[3]} == "$word" && ${run[4]} == "$folder" && ${#run[@]} -eq 5 ]] ||
	fail "the word's program doesn't read $folder as $word: ${run[*]}"

# A path that holds nothing: the program is held to what it was
# packaged with.
bash "$cases" "${run[1]}" /var/empty
