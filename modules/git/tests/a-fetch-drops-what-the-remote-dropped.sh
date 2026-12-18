# shellcheck shell=bash
# Fetches, under the account's declared git settings, from a remote that has
# dropped a branch, and fails where the clone still tracks it afterwards, or
# where the fetch took anything else away. modules/git/checks.nix says why.
# usage: a-fetch-drops-what-the-remote-dropped.sh <home-files>
set -euo pipefail

files=$1
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cd "$work"
export HOME=$work/home GIT_CONFIG_NOSYSTEM=1
export GIT_CONFIG_GLOBAL=$files/.config/git/declared.config
mkdir -p "$HOME"

# Says, and fails, unless the clone's ref $1 is there ($2 is "kept") or gone
# ($2 is "gone").
expect() {
  local found=gone
  if git -C clone rev-parse --verify --quiet "$1" > /dev/null; then
    found=kept
  fi
  if [ "$found" != "$2" ]; then
    echo "after the fetch $1 is $found, not $2"
    exit 1
  fi
}

git init --quiet --bare remote.git
git clone --quiet remote.git clone 2> /dev/null
git -C clone -c user.name=someone -c user.email=someone@example.org \
  commit --quiet --allow-empty --no-gpg-sign -m first
git -C clone push --quiet origin HEAD:main HEAD:ended HEAD:standing
git -C clone branch --quiet ended origin/ended
git -C clone fetch --quiet
expect refs/remotes/origin/ended kept

# The remote drops the branch itself, as a code host does when a change ends.
git -C remote.git update-ref -d refs/heads/ended
git -C clone fetch --quiet
expect refs/remotes/origin/ended gone
expect refs/remotes/origin/standing kept
expect refs/remotes/origin/main kept
# The clone's own branch is work, which no fetch takes.
expect refs/heads/ended kept
