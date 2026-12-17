#!/usr/bin/env bash
# Holds readers/refs-git.sh to the units beside a repository's main: a
# branch by its name, `refs/WORD/heads/NAME`, whose `/` are the unit's
# own, and a ref the repository keeps beside its branches, as
# `refs/WORD/judged/main` is `refs/judged/main`. Each is read by the same
# one `git ls-remote` as main; a named branch the repository doesn't hold
# is said with a head of forty zeros, git's own word for no commit, so a
# cell waiting for its branch to go is told; a unit above every branch,
# `refs/WORD/heads`, reads nothing; and a ref beside the branches that
# isn't there is left unsaid, as main is. A unit above such a ref, the
# word alone or `refs/WORD/FIRST`, reads each the machine names beneath
# it and no branch of that name. An answer that lists nothing at all is
# no reading of a repository, so it says no branch gone. And a round
# costs the same few programs however many branches are named.
#
# Usage: tests/refs-git-names.sh REFS-GIT
#
# The git here is a stand-in, first on the path, that writes each call's
# words to a file the cases read and answers what the case set. jq and
# awk are the machine's own behind a line each that counts their calls.
set -euo pipefail

refs=$1
library=https://git.example/someone/library.git
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
export STATE_DIRECTORY=$work/state
mkdir -p "$STATE_DIRECTORY" "$work/bin"
for tool in jq awk; do
	theirs=$(command -v "$tool")
	cat >"$work/bin/$tool" <<EOF
#!$BASH
echo $tool >>"$work/ran"
exec "$theirs" "\$@"
EOF
	chmod +x "$work/bin/$tool"
done
export PATH="$work/bin:$PATH"
# The refs beside its branches the machine names, as refs.nix hands
# them after the URL; none until a case names some.
others=()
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
# it said, what it asked git and how many programs it ran beside it.
asked() {
	ended=0
	rm -f "$work/ran" "$work/calls"
	for unit in "$@"; do
		printf '{"unit":"%s","fields":{}}\n' "$unit"
	done | bash "$refs" read "$library" "${others[@]}" >"$work/said" 2>"$work/why" ||
		ended=$?
	said=$(<"$work/said")
	called=""
	if [ -e "$work/calls" ]; then called=$(<"$work/calls"); fi
	calls=$(grep -c . <<<"$called" || true)
	ran=0
	if [ -e "$work/ran" ]; then ran=$(wc -l <"$work/ran"); fi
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
want="ls-remote -- $library HEAD refs/heads/main refs/heads/someone/a-branch refs/judged/main"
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
[ "$called" = "ls-remote -- $library HEAD refs/heads/a" ] ||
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
rm -f "$STATE_DIRECTORY"/waits-*

# An answer that lists nothing at all, not the repository's own HEAD,
# is no reading of it: an emptied or repointed repository answers so,
# and a branch said gone is acted on. It is a read that failed.
standin ""
asked refs/library/heads/someone/a-branch refs/library/main
[ "$ended" -eq 75 ] || fail "an answer listing nothing ended $ended, not 75"
[ -z "$said" ] || fail "an answer listing nothing said a named branch gone: $said"
grep -q 'listed nothing' "$work/why" ||
	fail "an answer listing nothing wasn't said so: $(<"$work/why")"
ls "$STATE_DIRECTORY"/waits-* >/dev/null 2>&1 ||
	fail "an answer listing nothing kept no wait"
rm -f "$STATE_DIRECTORY"/waits-*

# One that lists the repository's HEAD and no branch asked for is a
# reading, and the branch is gone.
standin "$one	HEAD
"
asked refs/library/heads/someone/a-branch
[ "$ended" -eq 0 ] || fail "an answer listing HEAD alone ended $ended"
says refs/library/heads/someone/a-branch "$none"
[ "$said" = "$want" ] || fail "a branch gone from a standing repository wasn't said so: $said"

# A unit of one part that is neither `main` nor `heads` names no
# branch: it is above the refs beside the branches. Where the machine
# names none beneath it, it reads nothing and asks git nothing.
standin "$one	HEAD
$two	refs/heads/judged
$one	refs/judged/main
"
asked refs/library/judged
[ "$ended" -eq 0 ] || fail "a read above no ref the machine names ended $ended"
[ "$calls" -eq 0 ] || fail "a unit above no ref the machine names asked git: $called"
[ -z "$said" ] || fail "a unit above no ref the machine names was said: $said"

# Where it names some, each beneath the unit is read and said by its
# own unit, and the branch of that name is never asked for.
others=(judged/main mycelium/green)
standin "$one	HEAD
$two	refs/heads/judged
$one	refs/judged/main
$two	refs/mycelium/green
"
asked refs/library/judged
[ "$called" = "ls-remote -- $library HEAD refs/judged/main" ] ||
	fail "a unit above a ref beside the branches wasn't read as that ref: $called"
says refs/library/judged/main "$one"
[ "$said" = "$want" ] || fail "a ref wasn't said to the unit above it: $said"

# The word alone is above its main and each such ref, and a unit asked
# for twice, whole and from above, is said once.
asked refs/library refs/library/judged/main
want="ls-remote -- $library HEAD refs/heads/main refs/judged/main refs/mycelium/green"
[ "$called" = "$want refs/judged/main" ] ||
	fail "the word alone wasn't read as its main and each ref beside it: $called"
says refs/library/judged/main "$one" refs/library/mycelium/green "$two"
[ "$said" = "$want" ] || fail "the word alone wasn't said each ref once: $said"
others=()

# What the machine names beside the URL is two words, or nothing is
# read.
for typed in more a/b/c heads heads/a Judged/main; do
	others=("$typed")
	asked refs/library/main
	[ "$ended" -eq 64 ] || fail "given '$typed' beside the URL it ended $ended, not 64"
	[ "$calls" -eq 0 ] || fail "given '$typed' beside the URL it still asked git"
done
others=()

# A round runs the same few programs for three hundred named branches
# as for one: a cell chooses how many it names, and the reader's
# minute is every cell's.
standin "$one	HEAD
$two	refs/heads/someone/b-7
"
many=()
for at in {1..300}; do many+=("refs/library/heads/someone/b-$at"); done
asked "${many[@]}"
[ "$ended" -eq 0 ] || fail "a read of three hundred named branches ended $ended"
[ "$calls" -eq 1 ] || fail "three hundred named branches asked git $calls times"
[ "$ran" -le 4 ] ||
	fail "three hundred named branches ran jq and awk $ran times, not four at most"
lines=$(grep -c . <<<"$said") || true
[ "$lines" -eq 300 ] || fail "three hundred named branches weren't each said"
says refs/library/heads/someone/b-7 "$two"
grep -qF "$want" <<<"$said" || fail "the one that stands among them wasn't said with its head"
lines=$(grep -c "$none" <<<"$said") || true
[ "$lines" -eq 299 ] || fail "the rest weren't each said gone"
