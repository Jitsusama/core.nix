#!/usr/bin/env bash
# A build a machine names for its nodes says the commit it is named at
# and is otherwise the build it was copied from (outputs.nix's `named`).
#
# usage: named-test.sh PLAIN NAMED UNCOMMITTED REVISION COMMIT
#
# PLAIN is the build as the crate makes it, NAMED that build named at
# REVISION and COMMIT, UNCOMMITTED the same named at REVISION with no
# commit. Each is a folder holding bin/mycelium.
set -euo pipefail

plain=$1
named=$2
uncommitted=$3
revision=$4
commit=$5

failed=0
wrong() {
  echo "named-test: $1" >&2
  failed=1
}

# What a file says, left in `told`, or `nothing` where there is none.
told=nothing
say() {
  told=nothing
  if [[ -e $1 ]]; then
    told=$(<"$1")
  fi
}

for file in revision commit; do
  if [[ -e $plain/share/mycelium/$file ]]; then
    say "$plain/share/mycelium/$file"
    wrong "the build named at no commit says a $file: $told"
  fi
done

for build in "$named" "$uncommitted"; do
  if ! cmp -s "$plain/bin/mycelium" "$build/bin/mycelium"; then
    wrong "$build's command is not the one it was copied from, $plain's"
  fi
  say "$build/share/mycelium/revision"
  if [[ $told != "$revision" ]]; then
    wrong "$build says the revision $told, not $revision"
  fi
done

say "$named/share/mycelium/commit"
if [[ $told != "$commit" ]]; then
  wrong "$named says the commit $told, not $commit"
fi
if [[ -e $uncommitted/share/mycelium/commit ]]; then
  say "$uncommitted/share/mycelium/commit"
  wrong "the build named with no commit says one: $told"
fi

exit "$failed"
