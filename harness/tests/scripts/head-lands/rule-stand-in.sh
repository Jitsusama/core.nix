#!/usr/bin/env bash
# A rule's stand-in, as the tree in waiting-lists.sh's cases holds it
# under each of the three rules' names. It is run as a check runs its
# rule: over the tree, with what the rule is given after it. It ends 4
# where its environment holds more than a path, as no check's does;
# 3, saying what it was given, where that isn't what the tree's
# given/NAME holds, each word on a line after `word: ` and a file's
# lines after `file:` in its place; as the tree's ends/NAME says,
# where it holds one; 1 where it holds a says/NAME and no end; and 0
# otherwise. What a says/NAME holds is said first, as a rule says
# what it found.
set -u
name=${0##*/}
name=${name%.sh}
tree=$1
shift
[[ -z ${HOME-}${FAKE_SAID-}${GIT_CONFIG_GLOBAL-} ]] || exit 4
given=
for word in "$@"; do
  if [[ -f $word ]]; then
    given+="file:"$'\n'
    while IFS= read -r line; do given+="$line"$'\n'; done < "$word"
  else
    given+="word: $word"$'\n'
  fi
done
if [[ -f $tree/given/$name ]]; then
  want=
  while IFS= read -r line; do want+="$line"$'\n'; done < "$tree/given/$name"
  if [[ $given != "$want" ]]; then
    echo "the stand-in for $name was given:"
    printf '%s' "$given"
    exit 3
  fi
fi
ends=0
if [[ -f $tree/says/$name ]]; then
  cat "$tree/says/$name"
  ends=1
fi
[[ ! -f $tree/ends/$name ]] || read -r ends < "$tree/ends/$name"
exit "$ends"
