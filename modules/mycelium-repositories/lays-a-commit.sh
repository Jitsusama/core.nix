#!/usr/bin/env bash
# Lays one commit of a repository in a folder, for a run at a commit
# (mycelium's protocol/the-socket.md): the node of a machine that
# declares the repository runs this with the words the declaration
# names, where the repository is fetched from, and then the two the
# node adds, the commit's whole id and a folder that isn't there yet.
#
#   mycelium-lays-a-commit SOURCE ID FOLDER
#
# The node starts it in the root folder with an empty environment, as
# its own account, so it reads no git configuration of the account's
# or the machine's, asks nobody for a name or a password, and fetches
# only a source that needs none. It fetches that one commit and no
# history behind it, and ends other than 0, saying why on its last
# line, where the source holds no such commit or gave another. What it
# lays is open to the account's group and to nobody else, as the
# scratch around it is. The node removes what a failed lay left.
#
# Its help takes the shape every command of ours does (docs/commands.md),
# by hand, and is said with the shell's own words: git is the one
# program on its path.
set -euo pipefail

case "${1:-}" in
-h | --help)
  while IFS= read -r line; do
    printf '%s\n' "${line}"
  done << 'EOF'
mycelium-lays-a-commit  lay one commit in a new folder

  Fetches one commit of a repository, and no history
  behind it, into a folder that isn't there yet, for a
  run at a commit. A machine's mycelium node runs it
  with the source its configuration declares; it reads
  no git configuration and is given no name, password
  or key.

USAGE
  mycelium-lays-a-commit SOURCE ID FOLDER

EXAMPLES
  mycelium-lays-a-commit /srv/git/some-work \
    0123456789abcdef0123456789abcdef01234567 /var/tmp/laid

EXIT
  0     the commit was laid
  1     the source gave another commit than the one asked
  64    asked wrongly: other than its three words
  else  git's own code, where it couldn't fetch the commit
EOF
  exit 0
  ;;
*) ;;
esac

if [[ $# -ne 3 ]]; then
  echo "mycelium-lays-a-commit takes where a repository is fetched from, a commit's" \
    "whole id and the folder to lay it in, and was given $# words" >&2
  exit 64
fi
source=$1 id=$2 folder=$3

export GIT_TERMINAL_PROMPT=0 GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1
umask 007

git init --quiet -- "${folder}"
git -C "${folder}" fetch --quiet --depth 1 -- "${source}" "${id}"
git -C "${folder}" -c advice.detachedHead=false checkout --quiet --detach FETCH_HEAD
laid=$(git -C "${folder}" rev-parse HEAD)
if [[ ${laid} != "${id}" ]]; then
  echo "mycelium-lays-a-commit: ${source} gave ${laid} for ${id}, which is another commit" >&2
  exit 1
fi
