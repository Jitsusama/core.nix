#!/usr/bin/env bash
# Reads the head of each ref a machine's cells sense, for the
# refs reader (refs.nix), with one `git ls-remote` a round for the whole
# repository. sense-reader runs it as `refs-git read` through a wrapper
# that adds the repository's URL and the refs beside its branches that
# the machine names, hands it the wanted units on its input,
# a JSON line each as `{"unit", "fields"}`, and takes on its output what
# each branch holds now, a JSON line each as `{"unit", "fields"}`: the
# node holds a line of a source its table says to those two alone.
#
# A unit is `refs/WORD/REST`, WORD naming the repository as the reader's
# table does and REST the ref: `main` is the branch of that name;
# `heads/NAME` is the branch NAME, whose `/` are the unit's own; and
# any other of two parts or more is the ref of that name beside the
# branches, as `judged/main` is `refs/judged/main`. Any other of one
# part, as `judged`, names no branch: it is above the refs beside the
# branches, and is read as each the machine names beneath it, said by
# that ref's own unit, or as nothing where it names none. A ref that stands is
# said with its head, and nothing of one is ever ended. A branch named
# under `heads` that the repository doesn't hold is said with a head of
# forty zeros, git's own word for no commit, so a cell waiting for its
# branch to go, or to come, is told when it does; any other the
# repository doesn't hold is left unsaid, since a ref a cell waits on
# may yet be pushed. `refs/WORD/heads` alone is above every branch and
# names none, so it is read as nothing: the node tells a named branch
# only to a sense of that very unit. The repository's own `HEAD` is
# asked for beside the refs, and an answer that lists nothing at all,
# not that, is no reading of a repository: one emptied or repointed
# answers so, and a branch said gone is acted on, so it is a read that
# failed. A read that fails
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
# A unit of the word alone, `refs/WORD`, is read as its `main` and each
# ref the machine names beside the branches: of what is beneath it the
# node tells its sense only what the table lists by word, and no branch
# another cell named. A unit asked for twice, whole and from above, is
# said once. A round runs the same few programs however many units are
# wanted, since cells choose how many branches they name and the
# reader gives a round a minute for every unit of the word.
# Anything else that fails ends 75 as a read that failed does, keeping
# what wait it can, since 1 would tell the reader some units were read.
# git asks no one for a sign-in it lacks: a round runs with no terminal
# and no person to answer, and a prompt on the desktop from a timer would
# be a stranger's, so a repository that wants one is a read that fails.
# That holds of ssh too, which runs in batch mode and is handed no agent,
# since an agent may ask for a PIN or a touch on the desktop itself: an
# ssh repository is read by a key that needs neither, or not at all.
#
# Usage: refs-git read URL [OTHER...]
#
# Each OTHER is a ref beside the branches by the two words after
# `refs/`, as `judged/main`.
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
mycelium-refs-git  read the heads of refs cells sense

  Reads the head of each ref named on its input, one
  JSON line a unit, from the repository at URL with one
  git ls-remote, and says each as a JSON line. A unit
  is refs/WORD/main for the main branch,
  refs/WORD/heads/NAME for the branch NAME, said with
  forty zeros where the repository holds none, and
  refs/WORD/A/B for the ref refs/A/B. A unit above
  such a ref reads each OTHER beneath it. After a read
  that fails it waits twice as long as before, two
  minutes to ten, before it asks that repository
  again. The refs reader runs it.

USAGE
  mycelium-refs-git read URL [OTHER...]

EXAMPLES
  mycelium-refs-git read https://git.example/a/b.git
  mycelium-refs-git read https://git.example/a/b.git judged/main

EXIT
  0     every ref was read
  64    asked wrongly: not read, a URL and refs of two words
  75    none was read: the read failed or still waits
EOF
	exit 0
	;;
*) ;;
esac

if [[ $# -lt 2 || $1 != read || -z $2 ]]; then
	echo "refs-git: asked as other than its usage: mycelium-refs-git read URL [OTHER...]" >&2
	exit 64
fi
url=$2
others=("${@:3}")
twoWords='^[a-z][a-z0-9-]{0,31}/[a-z][a-z0-9-]{0,31}$'
for other in "${others[@]}"; do
	if ! [[ $other =~ $twoWords ]] || [[ $other == heads/* ]]; then
		echo "refs-git: '$other' is no ref beside the branches: two words, as judged/main" >&2
		exit 64
	fi
done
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

# Each unit to say with the ref it names, a tab between, in the order
# wanted: the unit itself for a branch or a ref of two parts or more,
# and for one above the refs beside the branches, the word alone or a
# first part, each the machine names beneath it and, for the word, its
# main. One that names none, as `heads` alone or a first part the
# machine names nothing beneath, makes no pair.
pairs=$(jq -r '
	$ARGS.positional as $others
	| (.unit | split("/")) as $parts
	| ($parts[0:2] | join("/")) as $word
	| ($parts[2:] | join("/")) as $rest
	| (
		if $rest == "" then ["main"] + $others
		elif ($parts | length) > 3 or $rest == "main" then [$rest]
		else [$others[] | select(startswith($rest + "/"))]
		end
	)[]
	| "\($word)/\(.)\t" + if . == "main" then "refs/heads/main" else "refs/\(.)" end
' --args "${others[@]}")
[ -n "$pairs" ] || exit 0
asked=()
while IFS=$'\t' read -r _ ref; do
	asked+=("$ref")
done <<<"$pairs"

# Keeps a wait twice the last and ends as a read that failed, saying
# why as $1.
failed() {
	pause=$((pause * 2))
	[ "$pause" -ge 120 ] || pause=120
	[ "$pause" -le 600 ] || pause=600
	printf '%s %s\n' "$pause" $((now + pause)) >"$waits"
	echo "refs-git: $url $1; it is asked again in $pause s" >&2
	exit 75
}

if ! heads=$(timeout 45 git ls-remote -- "$url" HEAD "${asked[@]}"); then
	failed "couldn't be read"
fi
[ -n "$heads" ] || failed "listed nothing, not its own HEAD, so nothing is said of it"
rm -f "$waits"

# The listing, a line with nothing on it, then the pairs, joined in one
# pass, each unit said once with the head of its ref. A branch a cell
# named that isn't there is said with no commit, and any other ref
# that isn't there is unsaid.
awk -F'\t' -v none=0000000000000000000000000000000000000000 '
	!listed && $0 == "" { listed = 1; next }
	!listed { if (!($2 in head)) head[$2] = $1; next }
	$1 in said { next }
	{
		said[$1] = 1
		found = ($2 in head) ? head[$2] : ""
		if (found == "" && $1 ~ /^refs\/[^\/]+\/heads\//) found = none
		if (found != "") print $1 "\t" found
	}
' <<<"$heads"$'\n\n'"$pairs" |
	jq -Rc 'split("\t") | {unit: .[0], fields: {head: .[1]}}'
