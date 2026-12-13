# shellcheck shell=bash
# Reads the account's declared git settings as git reads them, in
# repositories whose remote matches a glob emailByRemote names and in ones
# whose remote doesn't, and fails where git would commit under the wrong
# email. modules/git/checks.nix says why.
# usage: email-follows-the-remote.sh <home-files> <identity's email> <remote's email> <matching URL>...
set -euo pipefail

files=$1
identity=$2
remote=$3
shift 3
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cd "$work"
export HOME=$work/home GIT_CONFIG_NOSYSTEM=1
export GIT_CONFIG_GLOBAL=$files/.config/git/declared.config

# Says, and fails, when git in the repository at $1 would commit under
# another email than $2.
expect() {
  local actual
  actual=$(git -C "$1" config --get user.email || true)
  if [ "$actual" != "$2" ]; then
    echo "$3: user.email is '$actual', not '$2'"
    exit 1
  fi
}

mkdir -p "$HOME"
git init --quiet bare
expect bare "$identity" "in a repository with no remote"

git init --quiet other
git -C other remote add origin https://example.com/another/repository.git
expect other "$identity" "where no glob matches the remote"

for url in "$@"; do
  git init --quiet "matching"
  git -C matching remote add origin "$url"
  expect matching "$remote" "where the remote is $url"
  git -C matching remote add upstream https://example.com/another/repository.git
  expect matching "$remote" "where one of two remotes is $url"
  rm -rf matching
done
