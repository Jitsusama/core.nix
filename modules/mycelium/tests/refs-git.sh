#!/usr/bin/env bash
# Holds refs-git.sh to what the refs reader needs of it: each wanted
# branch read by one `git ls-remote` of the repository and said with its
# head, a branch the repository doesn't hold left unsaid, and a read that
# fails saying nothing, ending 75 and waiting twice the last wait before
# the next, two minutes to ten, asking nothing while it waits.
#
# Usage: tests/refs-git.sh REFS-GIT
#
# The git here is a stand-in, first on the path, that writes each call's
# words to a file the cases read and answers what the case set.
set -euo pipefail

refs=$1
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
export STATE_DIRECTORY=$work/state
mkdir -p "$STATE_DIRECTORY" "$work/bin"
export PATH="$work/bin:$PATH"
url=https://git.example/someone/library.git
one=0123456789abcdef0123456789abcdef01234567
two=89abcdef0123456789abcdef0123456789abcdef

fail() {
	echo "refs-git: $*" >&2
	exit 1
}

# A stand-in git that says $1 and ends $2.
standin() {
	rm -f "$work/calls"
	printf '%s' "$1" >"$work/says"
	cat >"$work/bin/git" <<EOF
#!$BASH
echo "\$*" >>"$work/calls"
cat "$work/says"
exit $2
EOF
	chmod +x "$work/bin/git"
}

# Runs refs-git asked for each unit given, keeping what it said and how
# it ended.
asked() {
	ended=0
	for unit in "$@"; do
		printf '{"unit":"%s","fields":{}}\n' "$unit"
	done | bash "$refs" read "$url" >"$work/said" 2>"$work/why" || ended=$?
}

calls() {
	if [ -e "$work/calls" ]; then wc -l <"$work/calls"; else echo 0; fi
}

# Two branches are read with one ls-remote, each said with its head.
standin "$one	refs/heads/main
$two	refs/heads/next
" 0
asked refs/library/main refs/library/next
[ "$ended" -eq 0 ] || fail "a read of two standing branches ended $ended"
[ "$(cat "$work/calls")" = "ls-remote --heads -- $url refs/heads/main refs/heads/next" ] ||
	fail "the repository wasn't asked once for both: $(cat "$work/calls")"
want="{\"unit\":\"refs/library/main\",\"fields\":{\"head\":\"$one\"},\"ends\":false}
{\"unit\":\"refs/library/next\",\"fields\":{\"head\":\"$two\"},\"ends\":false}"
[ "$(cat "$work/said")" = "$want" ] || fail "the heads weren't said: $(cat "$work/said")"

# A branch the repository doesn't hold is left unsaid, and never ended.
standin "$one	refs/heads/main
" 0
asked refs/library/main refs/library/gone
[ "$ended" -eq 0 ] || fail "a read with a branch missing ended $ended"
[ "$(wc -l <"$work/said")" -eq 1 ] || fail "a missing branch was said: $(cat "$work/said")"
grep -q '"refs/library/main"' "$work/said" || fail "the standing branch wasn't said"

# A head that only ends like the branch's name is not taken for it.
standin "$two	refs/heads/not/main
" 0
asked refs/library/main
[ ! -s "$work/said" ] || fail "another branch's head was said: $(cat "$work/said")"

# Nothing wanted asks nothing.
standin "" 0
asked
[ "$ended" -eq 0 ] || fail "a read of nothing ended $ended"
[ "$(calls)" -eq 0 ] || fail "a read of nothing asked git"

# A read that fails says nothing, ends 75 and waits two minutes.
standin "" 128
asked refs/library/main
[ "$ended" -eq 75 ] || fail "a failed read ended $ended, not 75"
[ ! -s "$work/said" ] || fail "a failed read said something: $(cat "$work/said")"
read -r pause until <"$STATE_DIRECTORY/waits"
[ "$pause" -eq 120 ] || fail "a first failure waits $pause s, not 120"
now=$(date +%s)
((until > now + 110 && until <= now + 120)) || fail "the wait ends at $until, not 120 s on"
grep -q "asked again in 120 s" "$work/why" || fail "the wait wasn't said: $(cat "$work/why")"

# A read while that wait stands asks nothing and ends 75.
standin "$one	refs/heads/main
" 0
asked refs/library/main
[ "$ended" -eq 75 ] || fail "a read inside the wait ended $ended, not 75"
[ "$(calls)" -eq 0 ] || fail "a read inside the wait asked git"
[ ! -s "$work/said" ] || fail "a read inside the wait said something"

# Each failure after a wait doubles it, to ten minutes at most.
for case in "120 240" "240 480" "480 600" "600 600"; do
	read -r before after <<<"$case"
	printf '%s %s\n' "$before" $(($(date +%s) - 1)) >"$STATE_DIRECTORY/waits"
	standin "" 128
	asked refs/library/main
	read -r pause until <"$STATE_DIRECTORY/waits"
	[ "$pause" -eq "$after" ] || fail "a failure after $before s waits $pause s, not $after"
done

# A wait that ends further off than the longest, as after the clock is
# set back, is over, and a read that succeeds takes the wait away.
printf '600 %s\n' $(($(date +%s) + 3600)) >"$STATE_DIRECTORY/waits"
standin "$one	refs/heads/main
" 0
asked refs/library/main
[ "$ended" -eq 0 ] || fail "a read past a wait the clock outran ended $ended"
[ ! -e "$STATE_DIRECTORY/waits" ] || fail "a read that succeeded kept its wait"

# A wait that isn't two numbers, as one cut short, keeps no wait.
for kept in "" "120" "x y" "120 12ab"; do
	printf '%s\n' "$kept" >"$STATE_DIRECTORY/waits"
	standin "$one	refs/heads/main
" 0
	asked refs/library/main
	[ "$ended" -eq 0 ] || fail "a wait kept as '$kept' ended the read $ended"
done

# Asked otherwise than its usage it ends 64, reading nothing; asked for
# its help it says it and ends 0.
standin "" 0
for words in "" "read" "look $url" "read $url more"; do
	ended=0
	# shellcheck disable=SC2086 # each case's words are split as typed
	bash "$refs" $words </dev/null 2>"$work/why" || ended=$?
	[ "$ended" -eq 64 ] || fail "asked as '$words' it ended $ended, not 64"
	[ "$(calls)" -eq 0 ] || fail "asked as '$words' it still asked git"
done
bash "$refs" --help | grep -q '^USAGE' || fail "its help wasn't said"
