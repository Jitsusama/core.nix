#!/usr/bin/env bash
# Holds the program a machine's refs reader is told for a word to
# reading that word's repository with the real git: a repository made
# here, at the path the machine named for it, is said with the commit
# its main branch holds, a branch asked by its name with that branch's,
# a ref kept beside the branches with its own, and a named branch the
# repository doesn't hold with no commit. A unit above the ref the
# machine names beside the branches, the word alone or its first part,
# is said that ref, since the program is told it beside the path. And
# it is told to read half a round short of its minute.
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
head=$(git -C work rev-parse HEAD)
git -C work checkout -q -b someone/a-branch
git -C work -c user.name=someone -c user.email=someone@git.example \
	commit -q --allow-empty -m second
branch=$(git -C work rev-parse HEAD)
git -C work update-ref refs/judged/main "$head"
git clone -q --bare work library.git
git -C library.git fetch -q ../work refs/judged/main:refs/judged/main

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
	'{unit: "refs/library/main", fields: {head: $head}}')
[[ $said == "$want" ]] || fail "the word's program said: $said"

# A branch by its name, one the repository doesn't hold and a ref beside
# the branches, read by git's own matching of each ref's whole name.
said=$(printf '{"unit":"refs/library/%s","fields":{}}\n' \
	heads/someone/a-branch heads/a-branch heads/someone judged/main |
	STATE_DIRECTORY=$PWD/state "$program" read)
none=0000000000000000000000000000000000000000
want=$(jq -cn --arg branch "$branch" --arg none "$none" --arg head "$head" '
	{unit: "refs/library/heads/someone/a-branch", fields: {head: $branch}},
	{unit: "refs/library/heads/a-branch", fields: {head: $none}},
	{unit: "refs/library/heads/someone", fields: {head: $none}},
	{unit: "refs/library/judged/main", fields: {head: $head}}')
[[ $said == "$want" ]] || fail "asked for a named branch, the word's program said: $said"

# The word alone is above its main and the ref the machine names beside
# the branches, and that ref's first part is above it alone.
said=$(printf '{"unit":"refs/%s","fields":{}}\n' library library/judged |
	STATE_DIRECTORY=$PWD/state "$program" read)
want=$(jq -cn --arg head "$head" '
	{unit: "refs/library/main", fields: {head: $head}},
	{unit: "refs/library/judged/main", fields: {head: $head}}')
[[ $said == "$want" ]] || fail "asked from above a ref, the word's program said: $said"
