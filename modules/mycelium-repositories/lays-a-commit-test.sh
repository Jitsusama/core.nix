#!/usr/bin/env bash
# Holds lays-a-commit.sh, built as the command named first, to each
# case, against a repository made up in a folder of its own, with no
# network. Told `trunk`: that it lays the one commit it is asked for,
# an older one as readily as the newest, in a folder that wasn't
# there, open to the account's group and closed to everyone else,
# leaving nothing beside it; and that a commit only another branch
# holds ends it 77 and lays nothing, naming the commit. Told `branch`:
# that it lays that other branch's commit; and that a commit its
# source holds on no branch, as it holds the head of a change a
# stranger proposes, ends it 77 and lays nothing, naming the commit.
# Told either: that a commit its source doesn't hold ends it other
# than 0, naming the commit; that where the folder it reads the
# branches in is there already it ends 1, lays nothing and leaves that
# folder be; that asked its help it ends 0 and says nothing of a
# failure; and that given other than its four words, or a first that
# is neither `trunk` nor `branch`, it ends 64 and lays nothing. It
# starts the command as a node does: in the root folder, with an empty
# environment.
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

# What lies in the test's folder, by name and in order.
lies_there() {
  (cd "$here" && printf '%s ' ./*)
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
trunk=$(as_someone symbolic-ref --short HEAD)
# A commit of another branch, and one no branch holds: a stranger's
# change, which a forge keeps under a name of its own that is no
# branch's.
as_someone checkout --quiet -b beside
echo beside > "$here/source/said"
as_someone commit --quiet --all --message beside
beside=$(as_someone rev-parse HEAD)
as_someone checkout --quiet --detach "$first"
echo proposed > "$here/source/said"
as_someone commit --quiet --all --message proposed
proposed=$(as_someone rev-parse HEAD)
as_someone update-ref refs/pull/1/head "$proposed"
as_someone checkout --quiet "$trunk"
# As a forge answers: with only what is asked for, where it is asked.
as_someone config uploadpack.allowFilter true

as_a_node trunk "file://$here/source" "$first" "$here/older"
[[ $ended == 0 ]] || fail "an older commit of the trunk isn't laid"
as_a_node trunk "file://$here/source" "$second" "$here/newer"
[[ $ended == 0 ]] || fail "the newest commit of the trunk isn't laid"
[[ $(< "$here/older/said") == first ]] || fail "the older commit laid holds another's words"
[[ $(< "$here/newer/said") == second ]] || fail "the newest commit laid holds another's words"
laid=$(git -C "$here/older" rev-parse HEAD)
[[ $laid == "$first" ]] || fail "what is laid is another commit"
open=$(stat --format %a "$here/older/said")
[[ $open == 660 ]] ||
  fail "what is laid is open as $open, not to the account's group and nobody else"

as_a_node trunk "file://$here/source" "$beside" "$here/branched"
[[ $ended == 77 ]] || fail "told trunk, a commit of another branch ends it $ended, not 77"
[[ ! -e $here/branched ]] || fail "told trunk, a commit of another branch is laid"
grep --quiet "the trunk of .* doesn't hold $beside" "$here/why" ||
  fail "told trunk, a commit of another branch isn't said to be off the trunk"
as_a_node branch "file://$here/source" "$beside" "$here/branched"
[[ $ended == 0 ]] || fail "told branch, a commit of another branch isn't laid"
[[ $(< "$here/branched/said") == beside ]] ||
  fail "the commit of another branch laid holds another's words"
left=$(lies_there)
[[ $left == "./branched ./newer ./older ./source ./why " ]] ||
  fail "three lays leave more than what they laid: $left"

for told in trunk branch; do
  as_a_node "$told" "file://$here/source" "$proposed" "$here/proposed"
  [[ $ended == 77 ]] ||
    fail "told $told, a commit no branch of its source holds ends it $ended, not 77"
  [[ ! -e $here/proposed ]] || fail "told $told, a commit no branch of its source holds is laid"
  grep --quiet "$proposed" "$here/why" ||
    fail "told $told, a commit no branch of its source holds isn't named"
done
grep --quiet "no branch of .* holds $proposed" "$here/why" ||
  fail "a commit no branch of its source holds isn't said to be one"
left=$(lies_there)
[[ $left == "./branched ./newer ./older ./source ./why " ]] ||
  fail "a lay refused leaves more than what was laid before: $left"

lacked=0123456789abcdef0123456789abcdef01234567
as_a_node trunk "file://$here/source" "$lacked" "$here/lacked"
[[ $ended != 0 ]] || fail "a commit its source doesn't hold is laid"
grep --quiet "$lacked" "$here/why" || fail "a commit its source doesn't hold isn't named"

mkdir "$here/taken.held"
as_a_node trunk "file://$here/source" "$first" "$here/taken"
[[ $ended == 1 ]] || fail "a folder there already beside the one to lay ends it $ended, not 1"
[[ ! -e $here/taken ]] || fail "a folder there already beside the one to lay has it lay"
[[ -d $here/taken.held ]] || fail "a folder there already beside the one to lay is removed"

as_a_node --help
[[ $ended == 0 ]] || fail "its help ends it $ended, not 0"
[[ ! -s $here/why ]] || fail "its help says something of why it failed"

as_a_node "file://$here/source" "$first" "$here/three"
[[ $ended == 64 ]] || fail "three words end it $ended, not 64"
[[ ! -e $here/three ]] || fail "three words lay something"
grep --quiet "was given 3 words" "$here/why" || fail "three words aren't said to be three"

as_a_node any "file://$here/source" "$first" "$here/any"
[[ $ended == 64 ]] || fail "a first word that is neither trunk nor branch ends it $ended, not 64"
[[ ! -e $here/any ]] || fail "a first word that is neither trunk nor branch has it lay"
grep --quiet "say trunk or branch" "$here/why" ||
  fail "a first word that is neither trunk nor branch isn't put right"
