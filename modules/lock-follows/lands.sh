# shellcheck shell=bash
# Lands one pull request lock-follows opened ready (lock-follows.sh), as
# its writer does, run in lock-follows' clone:
#
#   lock-follows-lands PR-COMMAND MARKS URL HEAD BRANCH WORDS
#
# URL is the pull request, BRANCH its branch and HEAD the tool's own lock
# commit there, which lock-follows has read as its own. It checks BRANCH
# out at HEAD and asks `merge-net ready` of it. Where ready passes, it
# merges the pull request through PR-COMMAND, which takes gh's words, at
# that head alone, so a branch moved since isn't merged, with WORDS as
# the merge's body. Where ready
# refuses, it runs the gate once for that head, as merge-net's run again
# does, waiting its turn where the machine builds for itself, then
# `merge-net needs`, then each VM test the line needs kept names to run
# whole first, and asks ready again. The head is marked in MARKS before
# its gate starts, so a gate that failed isn't run again each quarter
# hour: removing the mark runs it again. A gate or a VM test that found
# nowhere to run, ending 75, failed nothing: its mark is removed, and the
# next run tries again.
#
# It ends 0 once merged, and 1 where something kept it, said in one line
# on stdout. Everything the tools it runs say goes to stderr. Its help
# takes the shape every command of ours does (docs/commands.md), by hand.

case ${1:-} in
-h | --help)
  cat <<'EOF'
lock-follows-lands  lock-follows' own PR, merged once ready

EXAMPLES
  lock-follows-lands gh ~/.local/state/lock-follows/gated \
      https://github.com/Jitsusama/core.nix/pull/1 \
      0123456789abcdef0123456789abcdef01234567 \
      lock-follows/mycelium-01234567 'Moves mycelium.'
      in lock-follows' clone, merge its PR at that head
      once merge-net ready passes there, after the gate
      it runs once for a head ready refuses

EXIT
  0   merged
  1   kept from merging, why in one line on stdout
  64  asked wrongly
EOF
  exit 0
  ;;
*) ;;
esac

set -euo pipefail

if [ "$#" != 6 ]; then
  echo "✕ lock-follows-lands takes a PR command, a folder of marks, a URL, a head, a branch and the merge's words" >&2
  echo "  try  lock-follows-lands --help" >&2
  exit 64
fi
pr=$1
marks=$2
url=$3
head=$4
branch=$5
words=$6
short=${head:0:8}

# Says what kept the pull request from merging, and ends.
kept() {
  echo "$1"
  exit 1
}

# Says WHAT, ended with CODE, kept it: one that found nowhere to run
# failed nothing, so the head's mark goes and the next run tries again.
ended() {
  if [ "$2" = 75 ]; then
    rm -f -- "$marks/$head"
    kept "$1 found nowhere to run at $short, so it's tried next run"
  fi
  kept "$1 failed at $short"
}

command -v merge-net >/dev/null || kept "merge-net isn't on its PATH, so it merges nothing"
git checkout --quiet --force -B "$branch" "$head" >&2 ||
  kept "its branch couldn't be checked out at $short"

passed=true
said=$(merge-net ready "$head" 2>&1) || passed=false
if [ "$passed" = false ]; then
  echo "$said" >&2
  if [ -e "$marks/$head" ]; then
    kept "merge-net ready refused $short: ${said##*$'\n'}"
  fi
  mkdir -p -- "$marks"
  : >"$marks/$head"
  # No session reads this gate's words to take it elsewhere, so it waits
  # its turn, as merge-net's run again does.
  NIX_OFFLOAD_WAITS_HERE=1 nix-offload there --lent-only --changed >&2 || ended "its gate" "$?"
  merge-net needs >&2 || kept "merge-net needs failed at $short"
  # What needs named to run first is read from the line it kept, the
  # head's newest: its words are for a person.
  state=${MERGE_NET_STATE:-$HOME/.local/state/net}
  named=''
  if [ -e "$state/needs.jsonl" ]; then
    lines=$(jq -c --arg head "$head" 'select(.head == $head)
      | {tests: (.tests // []), subtests: (.subtests // [])}' "$state/needs.jsonl") || lines=''
    named=${lines##*$'\n'}
  fi
  if [ -z "$named" ]; then
    kept "merge-net needs kept no line for $short in $state/needs.jsonl"
  fi
  # Subtests and patterns name no one check to build, so a hand runs them.
  subtests=$(jq -r '.subtests | length' <<<"$named")
  if [ "$subtests" != 0 ]; then
    kept "merge-net needs names subtests to run first at $short, which a hand runs"
  fi
  tests=$(jq -r '.tests[]' <<<"$named")
  machine=$(uname -m)
  while read -r test; do
    if [ -z "$test" ]; then
      continue
    fi
    if ! [[ $test =~ ^[a-z0-9][a-z0-9-]*$ ]]; then
      kept "merge-net needs names $test to run first at $short, a pattern a hand runs"
    fi
    nix-offload there . "checks.$machine-linux.$test" >&2 || ended "$test" "$?"
  done <<<"$tests"
  passed=true
  said=$(merge-net ready "$head" 2>&1) || passed=false
  if [ "$passed" = false ]; then
    echo "$said" >&2
    kept "merge-net ready refused $short: ${said##*$'\n'}"
  fi
fi
"$pr" pr merge "$url" --merge --match-head-commit "$head" --body "$words" >&2 ||
  kept "merge-net ready passed at $short, and the merge was refused"
