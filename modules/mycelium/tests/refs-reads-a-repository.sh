#!/usr/bin/env bash
# Holds the program a machine's refs reader is told for a word to
# reading that word's repository with the real git: a repository made
# here, at the path the machine named for it, is said with the commit
# its main branch holds. And it is told to read half a round short of
# its minute.
#
# Usage: tests/refs-reads-a-repository.sh EXECSTART
#
# EXECSTART is the reader unit's whole command, whose `--hosts` names
# the file of hosts it is told. It runs in the folder the machine's
# path for the word, `library.git`, is read from.
set -euo pipefail

reader=$1
fail() {
	echo "refs-reads-a-repository: $*" >&2
	exit 1
}

# git keeps nothing of the account's: its own home, and a commit named.
HOME=$(mktemp -d)
export HOME
git init -q -b main work
git -C work -c user.name=someone -c user.email=someone@git.example \
	commit -q --allow-empty -m first
git clone -q --bare work library.git
head=$(git -C work rev-parse HEAD)

read -ra words <<<"$reader"
told=""
for i in "${!words[@]}"; do
	if [[ ${words[i]} == --hosts ]]; then told=${words[i + 1]}; fi
done
[[ -n $told ]] || fail "the reader names no file of hosts: $reader"
program=$(jq -r '.hosts.library.programs[0]' "$told")
# Told half a round short of the minute it reads by, so a round that
# comes a moment sooner than the one before isn't passed by.
every=$(jq -r '.hosts.library.every' "$told")
[[ $every == 30 ]] || fail "the reader is told to read each $every s, not 30: $told"

mkdir -p state
said=$(echo '{"unit":"refs/library/main","fields":{}}' |
	STATE_DIRECTORY=$PWD/state "$program" read)
want=$(jq -cn --arg head "$head" \
	'{unit: "refs/library/main", fields: {head: $head}, ends: false}')
[[ $said == "$want" ]] || fail "the word's program said: $said"
