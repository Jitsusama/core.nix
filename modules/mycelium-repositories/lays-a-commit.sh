#!/usr/bin/env bash
# Lays one commit of a repository in a folder, for a run at a commit
# (mycelium's protocol/the-socket.md): the node of a machine that
# declares the repository runs this with the words the declaration
# names, which of the repository's commits it lays and where the
# repository is fetched from, and then the two the node adds, the
# commit's whole id and a folder that isn't there yet.
#
#   mycelium-lays-a-commit HELD SOURCE ID FOLDER
#
# The node starts it in the root folder with an empty environment, as
# its own account, so it reads no git configuration of the account's
# or the machine's, asks nobody for a name or a password, and fetches
# only a source that needs none.
#
# It lays only a commit the source holds where HELD says: `trunk`, on
# the branch the source names its own, or `branch`, on any branch of
# it. A forge answers a fetch by id for commits no branch holds too,
# the head of a change a stranger proposes among them, and the command
# a run names then runs with what the commit holds. And whoever may
# push to a source adds a branch to it, so `branch` is for a source
# whose every writer's commits may run on the machine, and `trunk` for
# every other. So it first fetches the commits of that branch or of
# every branch, and no file of any, into a folder beside the one it
# was given, asks git whether one of them holds the id, and removes
# that folder however it ends. Only then does it fetch that one commit
# and no history behind it. It ends other than 0, saying why on its
# last line, where the commit isn't held so or the source gave
# another. What it lays is open to the account's group and to nobody
# else, as the scratch around it is. The node removes what a failed
# lay left.
#
# Its help takes the shape every command of ours does (docs/commands.md),
# by hand, and is said with the shell's own words: git and rm are the
# two programs on its path.
set -euo pipefail

case "${1:-}" in
-h | --help)
  while IFS= read -r line; do
    printf '%s\n' "${line}"
  done << 'EOF'
mycelium-lays-a-commit  lay one commit in a new folder

  Fetches one commit of a repository, and no history
  behind it, into a folder that isn't there yet, for a
  run at a commit, and only a commit the repository
  holds where HELD says: trunk, on the branch it names
  its own, or branch, on any of its branches. A
  machine's mycelium node runs it with the words its
  configuration declares; it reads no git configuration
  and is given no name, password or key.

USAGE
  mycelium-lays-a-commit HELD SOURCE ID FOLDER

EXAMPLES
  mycelium-lays-a-commit trunk /srv/git/some-work \
    0123456789abcdef0123456789abcdef01234567 /var/tmp/laid

EXIT
  0     the commit was laid
  1     the source gave another commit than the one asked,
        or the folder beside FOLDER that it reads the
        source's branches in is there already
  64    asked wrongly: other than its four words, or a
        first that is neither trunk nor branch
  77    refused: the source holds the commit on no branch
        HELD names
  else  git's own code, where it couldn't fetch the commit
EOF
  exit 0
  ;;
*) ;;
esac

if [[ $# -ne 4 ]]; then
  echo "mycelium-lays-a-commit takes which commits of a repository it lays, trunk or" \
    "branch, where the repository is fetched from, a commit's whole id and the folder" \
    "to lay it in, and was given $# words" >&2
  exit 64
fi
held=$1 source=$2 id=$3 folder=$4
# What is fetched to know what the source holds there.
case "${held}" in
trunk) fetched='+HEAD:refs/held/trunk' ;;
branch) fetched='+refs/heads/*:refs/held/*' ;;
*)
  echo "mycelium-lays-a-commit lays a commit its source holds on its trunk or on a" \
    "branch, and was given '${held}' for which: say trunk or branch" >&2
  exit 64
  ;;
esac

export GIT_TERMINAL_PROMPT=0 GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1
umask 007

# The commits the source holds there, and whether one of them holds
# the id: asked of what was fetched alone, so a commit held nowhere
# HELD names is never fetched to be looked at.
beside=${folder}.held
if [[ -e ${beside} ]]; then
  echo "mycelium-lays-a-commit: ${beside} is there already, and it is where the" \
    "branches of ${source} are read" >&2
  exit 1
fi
trap 'rm -rf -- "${beside}"' EXIT
git init --quiet --bare -- "${beside}"
git -C "${beside}" fetch --quiet --no-tags --filter=tree:0 -- "${source}" "${fetched}"
holds=$(GIT_NO_LAZY_FETCH=1 git -C "${beside}" for-each-ref --count=1 --contains "${id}" \
  refs/held/ 2> /dev/null) || holds=
if [[ -z ${holds} ]]; then
  if [[ ${held} == trunk ]]; then
    echo "mycelium-lays-a-commit: the trunk of ${source} doesn't hold ${id}" >&2
  else
    echo "mycelium-lays-a-commit: no branch of ${source} holds ${id}" >&2
  fi
  exit 77
fi

git init --quiet -- "${folder}"
git -C "${folder}" fetch --quiet --depth 1 -- "${source}" "${id}"
git -C "${folder}" -c advice.detachedHead=false checkout --quiet --detach FETCH_HEAD
laid=$(git -C "${folder}" rev-parse HEAD)
if [[ ${laid} != "${id}" ]]; then
  echo "mycelium-lays-a-commit: ${source} gave ${laid} for ${id}, which is another commit" >&2
  exit 1
fi
