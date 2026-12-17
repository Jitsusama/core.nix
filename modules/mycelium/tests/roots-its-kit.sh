#!/usr/bin/env bash
# Sees that what roots a node's kit as it starts (../kits/roots-its-kit.sh)
# roots the folder the node's link leads to and never keeps the node
# down. $1 is that program built over a stand-in store, whose nix-store
# writes its words to the file $STORE_SAID names and fails where
# $STORE_FAILS is set.
set -euo pipefail

roots=$1
work=$(mktemp -d)
export STORE_SAID=$work/said
mkdir -p "$work/kit-of-today/bin" "$work/laid/kits"
ln -s "$work/kit-of-today" "$work/generation"
ln -s "$work/generation" "$work/laid/kits/home"
link=$work/laid/kits/home
root=$work/state/mycelium.kit

# Ends the test, saying what was wrong and what the store was last asked,
# which is what most cases here turn on.
fail() {
  local asked=nothing
  [[ ! -e $STORE_SAID ]] || asked=$(<"$STORE_SAID")
  echo "roots-its-kit: $1 (the store was last asked: $asked)" >&2
  exit 1
}

# As the step before a Linux node's start: the folder the link leads to,
# through every link on the way, is rooted at the root, and it ends well.
"$roots" "$root" "$link" || fail "rooting a kit ended badly"
[[ $(<"$STORE_SAID") == "--add-root $root --realise $work/kit-of-today" ]] ||
  fail "the store wasn't asked to root the folder the link leads to"

# As a Mac's node is started: it roots, then becomes the program, with
# its words as they were given.
rm "$STORE_SAID"
became=$("$roots" "$root" "$link" -- printf '%s|' node --realm 'a realm' --kit "$link")
[[ $became == "node|--realm|a realm|--kit|$link|" ]] ||
  fail "it became $became, not the program with its words"
[[ $(<"$STORE_SAID") == "--add-root $root --realise $work/kit-of-today" ]] ||
  fail "it became the program without rooting the kit first"

# A store that refuses is said, and the program starts all the same.
rm "$STORE_SAID"
became=$(STORE_FAILS=1 "$roots" "$root" "$link" -- echo started 2>"$work/errors")
[[ $became == started ]] || fail "a store that refused kept the program from starting"
grep -q "isn't kept at $root" "$work/errors" || fail "a store that refused went unsaid"

# A link that leads nowhere asks the store nothing, is said, and the
# program starts all the same; alone, it still ends well.
rm "$STORE_SAID"
became=$("$roots" "$root" "$work/laid/kits/gone" -- echo started 2>"$work/errors")
[[ $became == started ]] || fail "a link that leads nowhere kept the program from starting"
[[ ! -e $STORE_SAID ]] || fail "the store was asked to root a link that leads nowhere"
grep -q "isn't kept at $root" "$work/errors" || fail "a link that leads nowhere went unsaid"
"$roots" "$root" "$work/laid/kits/gone" 2>/dev/null ||
  fail "a link that leads nowhere ended the step badly"

# Words not set apart by --, none after it, or too few are refused.
status=0
"$roots" "$root" "$link" echo started >/dev/null 2>&1 || status=$?
((status == 64)) || fail "a program not set apart by -- ended $status, not 64"
status=0
"$roots" "$root" "$link" -- >/dev/null 2>&1 || status=$?
((status == 64)) || fail "no program after -- ended $status, not 64"
status=0
"$roots" "$root" >/dev/null 2>&1 || status=$?
((status == 64)) || fail "a root with no link ended $status, not 64"
