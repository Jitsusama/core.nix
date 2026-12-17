#!/usr/bin/env bash
# Holds readers/refs-git.sh to what the refs reader needs of it: each wanted
# ref read by one `git ls-remote` of the repository and said with its
# head, one beside the branches that it doesn't hold left unsaid, and a read that
# fails saying nothing, ending 75 and waiting twice the last wait before
# the next, two minutes to ten, asking nothing while it waits, each
# repository's wait its own; git given 45 s and no way to ask anybody
# for a sign-in.
#
# Usage: tests/refs-git.sh REFS-GIT
#
# The git here is a stand-in, first on the path, that writes each call's
# words to a file the cases read and answers what the case set; so is
# timeout, so a git that hangs is a case that takes no time.
set -euo pipefail

refs=$1
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
export STATE_DIRECTORY=$work/state
mkdir -p "$STATE_DIRECTORY" "$work/bin"
export PATH="$work/bin:$PATH"
url=https://git.example/someone/library.git
# Where refs-git keeps the library's wait, named by its URL.
waits=$STATE_DIRECTORY/waits-$(printf '%s' "$url" | sha256sum | cut -c1-16)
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
echo "\${GIT_TERMINAL_PROMPT-unset}|\${GIT_ASKPASS-unset}|\${SSH_ASKPASS-unset}|\${GIT_SSH_COMMAND-unset}|\${SSH_AUTH_SOCK-unset}" >"$work/env"
cat "$work/says"
exit $2
EOF
	chmod +x "$work/bin/git"
}

# A stand-in timeout, first on the path, that writes the bound it is
# given and runs the rest, or, where a case made $work/hangs, ends 124
# as timeout does on a command that outran its bound, running nothing.
cat >"$work/bin/timeout" <<EOF
#!$BASH
echo "\$1" >"$work/bound"
if [ -e "$work/hangs" ]; then exit 124; fi
shift
exec "\$@"
EOF
chmod +x "$work/bin/timeout"

# Runs refs-git asked for each unit given, keeping how it ended, what
# it said, why, and what it asked git: the calls and how many.
asked() {
	ended=0
	for unit in "$@"; do
		printf '{"unit":"%s","fields":{}}\n' "$unit"
	done | bash "$refs" read "$url" >"$work/said" 2>"$work/why" || ended=$?
	kept
}

# Keeps what the last run said and asked in variables, so each case
# compares words rather than commands.
kept() {
	said=$(<"$work/said")
	why=$(<"$work/why")
	saidLines=$(wc -l <"$work/said")
	called=""
	if [ -e "$work/calls" ]; then called=$(<"$work/calls"); fi
	calls=$(grep -c . <<<"$called" || true)
}

# Two branches are read with one ls-remote, each said with its head.
# The repository's own HEAD is asked for beside them, as the witness
# that it answered at all.
standin "$one	HEAD
$one	refs/heads/main
$two	refs/heads/next
" 0
asked refs/library/main refs/library/heads/next
[ "$ended" -eq 0 ] || fail "a read of two standing branches ended $ended"
[ "$called" = "ls-remote -- $url HEAD refs/heads/main refs/heads/next" ] ||
	fail "the repository wasn't asked once for both: $called"
# The node holds a line of a source its table says to its unit and
# fields alone, so a line saying more is refused whole.
want="{\"unit\":\"refs/library/main\",\"fields\":{\"head\":\"$one\"}}
{\"unit\":\"refs/library/heads/next\",\"fields\":{\"head\":\"$two\"}}"
[ "$said" = "$want" ] || fail "the heads weren't said: $said"

# git is asked with no way to ask anybody for a sign-in, whatever the
# account's own environment holds.
standin "$one	refs/heads/main
" 0
GIT_ASKPASS=/bin/askpass SSH_ASKPASS=/bin/askpass GIT_TERMINAL_PROMPT=1 \
	SSH_AUTH_SOCK=/run/agent GIT_SSH_COMMAND=ssh asked refs/library/main
env=$(<"$work/env")
[ "$env" = "0|||ssh -o BatchMode=yes|unset" ] || fail "git could ask for a sign-in: $env"

# git is given 45 s to answer, and one that doesn't is a read that
# fails: nothing said, 75, and the first wait.
[ "$(<"$work/bound")" = 45 ] || fail "git was given $(<"$work/bound") s, not 45"
touch "$work/hangs"
asked refs/library/main
rm "$work/hangs"
[ "$ended" -eq 75 ] || fail "a read that outran its bound ended $ended, not 75"
[ -z "$said" ] || fail "a read that outran its bound said something: $said"
read -r pause _ <"$waits"
[ "$pause" -eq 120 ] || fail "a read that outran its bound waits $pause s, not 120"
rm "$waits"

# A unit of the word alone is read as its main.
standin "$one	refs/heads/main
" 0
asked refs/library
[ "$called" = "ls-remote -- $url HEAD refs/heads/main" ] ||
	fail "the word alone wasn't read as its main: $called"
[[ $said == *'"refs/library/main"'*"\"$one\""* ]] ||
	fail "the word alone wasn't said as its main: $said"

# A ref beside the branches that the repository doesn't hold is left
# unsaid, and never ended.
standin "$one	refs/heads/main
" 0
asked refs/library/main refs/library/judged/gone
[ "$ended" -eq 0 ] || fail "a read with a ref missing ended $ended"
[ "$saidLines" -eq 1 ] || fail "a missing ref was said: $said"
[[ $said == *'"refs/library/main"'* ]] || fail "the standing branch wasn't said"

# A head that only ends like the branch's name is not taken for it.
standin "$two	refs/heads/not/main
" 0
asked refs/library/main
[ -z "$said" ] || fail "another branch's head was said: $said"

# Nothing wanted asks nothing.
standin "" 0
asked
[ "$ended" -eq 0 ] || fail "a read of nothing ended $ended"
[ "$calls" -eq 0 ] || fail "a read of nothing asked git"

# A read that fails says nothing, ends 75 and waits two minutes.
standin "" 128
asked refs/library/main
[ "$ended" -eq 75 ] || fail "a failed read ended $ended, not 75"
[ -z "$said" ] || fail "a failed read said something: $said"
read -r pause until <"$waits"
[ "$pause" -eq 120 ] || fail "a first failure waits $pause s, not 120"
now=$(date +%s)
((until > now + 110 && until <= now + 120)) || fail "the wait ends at $until, not 120 s on"
[[ $why == *"asked again in 120 s"* ]] || fail "the wait wasn't said: $why"

# A read while that wait stands asks nothing and ends 75.
standin "$one	refs/heads/main
" 0
asked refs/library/main
[ "$ended" -eq 75 ] || fail "a read inside the wait ended $ended, not 75"
[ "$calls" -eq 0 ] || fail "a read inside the wait asked git"
[ -z "$said" ] || fail "a read inside the wait said something"

# Another repository read in the same folder, as a host of two programs
# would be, is read while that wait stands, and reading it well leaves
# the wait; one failing waits on its own and moves no other's.
library=$url
url=https://git.example/someone/archive.git
asked refs/archive/main
[ "$ended" -eq 0 ] || fail "another repository was held by the library's wait: $ended"
[ "$calls" -eq 1 ] || fail "another repository wasn't asked inside the library's wait"
[ -e "$waits" ] || fail "another repository's good read ended the library's wait"
now=$(date +%s)
printf '480 %s\n' $((now + 400)) >"$waits"
standin "" 128
asked refs/archive/main
[ "$ended" -eq 75 ] || fail "another repository's failed read ended $ended, not 75"
[[ $why == *"archive.git"*"asked again in 120 s"* ]] ||
	fail "another repository's failure didn't wait on its own: $why"
read -r pause _ <"$waits"
[ "$pause" -eq 480 ] || fail "another repository's failure moved the library's wait to $pause s"
url=$library

# Each failure after a wait doubles it, to ten minutes at most.
for case in "120 240" "240 480" "480 600" "600 600"; do
	read -r before after <<<"$case"
	now=$(date +%s)
	printf '%s %s\n' "$before" $((now - 1)) >"$waits"
	standin "" 128
	asked refs/library/main
	read -r pause until <"$waits"
	[ "$pause" -eq "$after" ] || fail "a failure after $before s waits $pause s, not $after"
done

# A wait that ends further off than the longest, as after the clock is
# set back, is over, and a read that succeeds takes the wait away.
now=$(date +%s)
printf '600 %s\n' $((now + 3600)) >"$waits"
standin "$one	refs/heads/main
" 0
asked refs/library/main
[ "$ended" -eq 0 ] || fail "a read past a wait the clock outran ended $ended"
[ ! -e "$waits" ] || fail "a read that succeeded kept its wait"

# A wait that isn't two numbers, as one cut short, keeps no wait.
for wait in "" "120" "x y" "120 12ab"; do
	printf '%s\n' "$wait" >"$waits"
	standin "$one	refs/heads/main
" 0
	asked refs/library/main
	[ "$ended" -eq 0 ] || fail "a wait kept as '$wait' ended the read $ended"
done

# A failure of anything else, as a state folder it can't write to,
# ends 75 too, never 1, which the reader takes as some units read.
chmod 500 "$STATE_DIRECTORY"
standin "" 128
asked refs/library/main
chmod 700 "$STATE_DIRECTORY"
[ "$ended" -eq 75 ] || fail "a failed read it couldn't keep a wait for ended $ended, not 75"
standin "" 0
ended=0
printf 'not json\n' | bash "$refs" read "$url" >/dev/null 2>&1 || ended=$?
[ "$ended" -eq 75 ] || fail "input it couldn't read ended $ended, not 75"

# Asked otherwise than its usage it ends 64, reading nothing; asked for
# its help it says it and ends 0.
standin "" 0
for typed in "" "read" "look $url" "read $url more"; do
	read -ra words <<<"$typed"
	ended=0
	bash "$refs" "${words[@]}" </dev/null >"$work/said" 2>"$work/why" || ended=$?
	kept
	[ "$ended" -eq 64 ] || fail "asked as '$typed' it ended $ended, not 64"
	[ "$calls" -eq 0 ] || fail "asked as '$typed' it still asked git"
done
bash "$refs" --help | grep -q '^USAGE' || fail "its help wasn't said"
