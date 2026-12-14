#!/usr/bin/env bash
# Reads the head of each branch a machine's cells sense, for the
# refs reader (refs.nix), with one `git ls-remote` a round for the whole
# repository. sense-reader runs it as `refs-git read` through a wrapper
# that adds the repository's URL, hands it the wanted units on its input,
# a JSON line each as `{"unit", "fields"}`, and takes on its output what
# each branch holds now, a JSON line each as `{"unit", "fields"}`: the
# node holds a line of a source its table says to those two alone.
#
# A unit is `refs/WORD/BRANCH`, WORD naming the repository as the reader's
# table does and BRANCH the rest. A branch that stands is said with its
# head; one the repository doesn't hold is left unsaid, and never ended,
# since a branch a cell waits on may yet be pushed. A read that fails
# says nothing of any unit and ends 75 (try again), which the reader
# takes as none read, so it says the host unread rather than an old head
# as a new one, and the next read waits twice the last wait, the first a
# round's minute, so two minutes, then four and eight, and ten at most,
# kept in `$STATE_DIRECTORY` under a name made of the URL, so a repository
# that can't be read is not asked each minute by every machine at once.
# The reader hands each of its hosts a folder of its own (sense-reader's
# round.rs) and refs.nix makes each word a host, so a word's wait is
# already its own; the URL in its name keeps it so where one folder is
# handed more than one repository, as a host of two programs would be.
# A read that comes before its wait is over ends 75 the same way,
# asking nothing.
#
# A unit of the word alone, `refs/WORD`, names every branch beneath it,
# which the reader's table holds as `main` alone, so it is read as that.
# Anything else that fails ends 75 as a read that failed does, keeping
# what wait it can, since 1 would tell the reader some units were read.
# git asks no one for a sign-in it lacks: a round runs with no terminal
# and no person to answer, and a prompt on the desktop from a timer would
# be a stranger's, so a repository that wants one is a read that fails.
# That holds of ssh too, which runs in batch mode and is handed no agent,
# since an agent may ask for a PIN or a touch on the desktop itself: an
# ssh repository is read by a key that needs neither, or not at all.
#
# Usage: refs-git read URL
#
# Asked otherwise it ends 64 and reads nothing. Its help takes the shape
# every command of ours does (docs/commands.md), by hand.
set -Eeuo pipefail
trap 'exit 75' ERR
export GIT_TERMINAL_PROMPT=0 GIT_ASKPASS='' SSH_ASKPASS='' SSH_ASKPASS_REQUIRE=never
export GIT_SSH_COMMAND='ssh -o BatchMode=yes'
unset SSH_AUTH_SOCK

case "${1:-}" in
-h | --help)
	cat <<'EOF'
mycelium-refs-git  read the heads of branches cells sense

  Reads the head of each branch named on its input, one
  JSON line a unit as refs/WORD/BRANCH, from the
  repository at URL with one git ls-remote, and says
  each as a JSON line. After a read that fails it waits
  twice as long as before, two minutes to ten, before
  it asks that repository again. The refs reader runs
  it.

USAGE
  mycelium-refs-git read URL

EXAMPLES
  mycelium-refs-git read https://git.example/a/b.git

EXIT
  0     every branch was read
  64    asked wrongly: not read and a URL
  75    none was read: the read failed or still waits
EOF
	exit 0
	;;
*) ;;
esac

if [[ $# -ne 2 || $1 != read || -z $2 ]]; then
	echo "refs-git: asked as other than its usage: mycelium-refs-git read URL" >&2
	exit 64
fi
url=$2
waits="${STATE_DIRECTORY:?refs-git keeps its waits in STATE_DIRECTORY}/waits-$(
	printf '%s' "$url" | sha256sum | cut -c1-16
)"
now=$(date +%s)

# The wait kept by the last failed read, as its seconds and the time it
# ends, or none.
pause=0
until=0
if [ -s "$waits" ]; then
	read -r pause until <"$waits" || true
fi
# A file that isn't two numbers, as one cut short, keeps no wait.
if ! [[ $pause =~ ^[0-9]{1,6}$ && $until =~ ^[0-9]{1,12}$ ]]; then
	pause=0
	until=0
fi
if [ "$until" -gt "$now" ] && [ "$until" -le $((now + 600)) ]; then
	echo "refs-git: $url is asked again in $((until - now)) s, after its last read failed" >&2
	exit 75
fi

# Each wanted unit as the branch heads it names, the word's alone as
# its main.
units=$(jq -r '.unit | if test("^refs/[^/]+$") then . + "/main" else . end')
branches=()
while IFS= read -r unit; do
	[ -n "$unit" ] || continue
	branches+=("refs/heads/${unit#refs/*/}")
done <<<"$units"
[ "${#branches[@]}" -gt 0 ] || exit 0

if ! heads=$(timeout 45 git ls-remote --heads -- "$url" "${branches[@]}"); then
	pause=$((pause * 2))
	[ "$pause" -ge 120 ] || pause=120
	[ "$pause" -le 600 ] || pause=600
	printf '%s %s\n' "$pause" $((now + pause)) >"$waits"
	echo "refs-git: $url couldn't be read; it is asked again in $pause s" >&2
	exit 75
fi
rm -f "$waits"

while IFS= read -r unit; do
	[ -n "$unit" ] || continue
	ref="refs/heads/${unit#refs/*/}"
	head=$(awk -v ref="$ref" '$2 == ref { print $1; exit }' <<<"$heads")
	[ -z "$head" ] || jq -cn --arg unit "$unit" --arg head "$head" \
		'{unit: $unit, fields: {head: $head}}'
done <<<"$units"
