#!/usr/bin/env bash
# Holds lays-a-commit.sh, built as the command named first, to each
# case, against a repository of two commits made up in a folder of its
# own, with no network: that it lays the one commit it is asked for, an
# older one as readily as the newest, in a folder that wasn't there,
# open to the account's group and closed to everyone else; that a
# commit its source doesn't hold ends it other than 0, naming the
# commit; that asked its help it ends 0 and says nothing of a failure;
# and that given other than its three words it ends 64 and lays
# nothing. It starts the command as a node does: in the root folder,
# with an empty environment.
set -euo pipefail
lays=$1
here=$(mktemp -d)

fail() {
  echo "lays-a-commit: $1" >&2
  exit 1
}

as_someone() {
  git -C "$here/source" -c user.name=someone -c user.email=someone@example.org "$@"
}

# Starts the command as a node does, given the words named, and keeps
# how it ended in `ended` and what it said of why in the file `why`.
ended=0
as_a_node() {
  ended=0
  (cd / && env -i "$lays" "$@") 2> "$here/why" || ended=$?
}

git init --quiet "$here/source"
echo first > "$here/source/said"
as_someone add said
as_someone commit --quiet --message first
first=$(as_someone rev-parse HEAD)
echo second > "$here/source/said"
as_someone commit --quiet --all --message second
second=$(as_someone rev-parse HEAD)

as_a_node "file://$here/source" "$first" "$here/older"
[[ $ended == 0 ]] || fail "an older commit isn't laid"
as_a_node "file://$here/source" "$second" "$here/newer"
[[ $ended == 0 ]] || fail "the newest commit isn't laid"
[[ $(< "$here/older/said") == first ]] || fail "the older commit laid holds another's words"
[[ $(< "$here/newer/said") == second ]] || fail "the newest commit laid holds another's words"
laid=$(git -C "$here/older" rev-parse HEAD)
[[ $laid == "$first" ]] || fail "what is laid is another commit"
open=$(stat --format %a "$here/older/said")
[[ $open == 660 ]] ||
  fail "what is laid is open as $open, not to the account's group and nobody else"

lacked=0123456789abcdef0123456789abcdef01234567
as_a_node "file://$here/source" "$lacked" "$here/lacked"
[[ $ended != 0 ]] || fail "a commit its source doesn't hold is laid"
grep --quiet "$lacked" "$here/why" || fail "a commit its source doesn't hold isn't named"

as_a_node --help
[[ $ended == 0 ]] || fail "its help ends it $ended, not 0"
[[ ! -s $here/why ]] || fail "its help says something of why it failed"

as_a_node "file://$here/source" "$first"
[[ $ended == 64 ]] || fail "two words end it $ended, not 64"
[[ ! -e $here/$first ]] || fail "two words lay something"
grep --quiet "was given 2 words" "$here/why" || fail "two words aren't said to be two"
