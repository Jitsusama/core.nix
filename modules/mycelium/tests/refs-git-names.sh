#!/usr/bin/env bash
# Holds readers/refs-git.sh to the units beside a repository's main: a
# branch by its name, `refs/WORD/heads/NAME`, whose `/` are the unit's
# own, and a ref the repository keeps beside its branches, as
# `refs/WORD/judged/main` is `refs/judged/main`. Each is read by the same
# one `git ls-remote` as main; a named branch the repository doesn't hold
# is said with a head of forty zeros, git's own word for no commit, so a
# cell waiting for its branch to go is told; a unit above every branch,
# `refs/WORD/heads`, reads nothing; and a ref beside the branches that
# isn't there is left unsaid, as main is.
#
# Usage: tests/refs-git-names.sh REFS-GIT
#
# The git here is a stand-in, first on the path, that writes each call's
# words to a file the cases read and answers what the case set.
set -euo pipefail

refs=$1
library=https://git.example/someone/library.git
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
export STATE_DIRECTORY=$work/state
mkdir -p "$STATE_DIRECTORY" "$work/bin"
export PATH="$work/bin:$PATH"
one=0123456789abcdef0123456789abcdef01234567
two=89abcdef0123456789abcdef0123456789abcdef
none=0000000000000000000000000000000000000000

fail() {
	echo "refs-git-names: $*" >&2
	exit 1
}

# A stand-in git that says $1 and ends 0.
standin() {
	rm -f "$work/calls"
	printf '%s' "$1" >"$work/says"
	cat >"$work/bin/git" <<EOF
#!$BASH
echo "\$*" >>"$work/calls"
cat "$work/says"
EOF
	chmod +x "$work/bin/git"
}

# Runs refs-git asked for each unit given, keeping how it ended, what
# it said and what it asked git.
asked() {
	ended=0
	for unit in "$@"; do
		printf '{"unit":"%s","fields":{}}\n' "$unit"
	done | bash "$refs" read "$library" >"$work/said" 2>"$work/why" || ended=$?
	said=$(<"$work/said")
	called=""
	if [ -e "$work/calls" ]; then called=$(<"$work/calls"); fi
	calls=$(grep -c . <<<"$called" || true)
}

# Sets `want` to what a read says of the units given, each followed by
# its head: a line each, in the order given. It sets a name and prints
# nothing, so no case reads it through a substitution that would hide
# how it ended.
says() {
	want=""
	while [ $# -gt 0 ]; do
		printf -v want '%s{"unit":"%s","fields":{"head":"%s"}}\n' "$want" "$1" "$2"
		shift 2
	done
	want=${want%$'\n'}
}

# A named branch, its main and a ref beside the branches are read with
# one ls-remote, each said by the unit it was asked as.
standin "$one	refs/heads/main
$two	refs/heads/someone/a-branch
$one	refs/judged/main
"
asked refs/library/main refs/library/heads/someone/a-branch refs/library/judged/main
[ "$ended" -eq 0 ] || fail "a read of a named branch ended $ended: $(<"$work/why")"
[ "$calls" -eq 1 ] || fail "the repository was asked $calls times, not once: $called"
want="ls-remote -- $library refs/heads/main refs/heads/someone/a-branch refs/judged/main"
[ "$called" = "$want" ] || fail "the repository wasn't asked for each ref by its name: $called"
says refs/library/main "$one" refs/library/heads/someone/a-branch "$two" \
	refs/library/judged/main "$one"
[ "$said" = "$want" ] || fail "each wasn't said by its unit: $said"

# A branch named `main` under heads is the same branch, said by the
# unit it was asked as.
standin "$one	refs/heads/main
"
asked refs/library/heads/main
says refs/library/heads/main "$one"
[ "$said" = "$want" ] || fail "main asked by name wasn't said so: $said"

# A named branch the repository doesn't hold is said with no commit,
# while main and a ref beside the branches that aren't there are left
# unsaid.
standin "$two	refs/heads/not/someone/gone
"
asked refs/library/heads/someone/gone refs/library/main refs/library/judged/main
[ "$ended" -eq 0 ] || fail "a read with a named branch missing ended $ended"
says refs/library/heads/someone/gone "$none"
[ "$said" = "$want" ] ||
	fail "a named branch that isn't there wasn't said with no commit alone: $said"

# A unit above every branch names none, so it reads nothing, and alone
# asks git nothing.
standin "$one	refs/heads/main
$two	refs/heads/heads
"
asked refs/library/heads
[ "$ended" -eq 0 ] || fail "a read of what is above every branch ended $ended"
[ "$calls" -eq 0 ] || fail "what is above every branch asked git: $called"
[ -z "$said" ] || fail "what is above every branch was said: $said"
asked refs/library/heads refs/library/heads/a
[ "$called" = "ls-remote -- $library refs/heads/a" ] ||
	fail "beside a branch, what is above every branch was asked for: $called"
says refs/library/heads/a "$none"
[ "$said" = "$want" ] ||
	fail "beside a branch, what is above every branch was said: $said"

# A read that fails says nothing of a named branch, never that it is
# gone.
standin ""
cat >"$work/bin/git" <<EOF
#!$BASH
exit 128
EOF
asked refs/library/heads/someone/a-branch
[ "$ended" -eq 75 ] || fail "a failed read of a named branch ended $ended, not 75"
[ -z "$said" ] || fail "a failed read said a named branch gone: $said"
