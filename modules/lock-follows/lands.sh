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
# whole first, and asks ready again. The head is marked in MARKS once its
# gate has judged it, with how: `passed`, so the gate isn't run again each
# quarter hour while ready refuses for what no gate cures, though needs,
# the VM tests and ready are asked again each run, as a newer merge-net
# needs; or `failed` and what failed, so nothing is run again until the
# mark is removed, which the line it says names. Until 7 December the
# mark was written before the gate began and removed only where the gate
# found nowhere to run, so a gate no builder answered, or one killed
# midway, held its head as failed for good. A gate or a VM test that
# judged nothing leaves the mark as it was, and the next run tries
# again: with no bound where it found nowhere to run or no builder
# answered, which costs seconds and ends by itself, and four times in
# all where its command couldn't be run, a fault of nix-offload's own
# ended it or a signal did, counted beside the mark (gated/HEAD.unjudged),
# since each may cost a whole gate and nothing says the next ends
# otherwise. After the fourth the head is marked as failed. A failed
# mark and its line say how the run ended.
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

# Marks the head with HOW its gate or a VM test ended, which ends the
# count of its runs that judged nothing.
mark() {
  mkdir -p -- "$marks"
  echo "$1" >"$marks/$head"
  rm -f -- "$marks/$head.unjudged"
}

# How many runs that judged nothing a head is given before it is marked
# as failed, where nothing says the next would end otherwise.
tries=4

# Says WHAT, ended with CODE, kept it. One that found nowhere to run, 75,
# or that no builder answered, 69, judged nothing: the head's mark stays
# as it was and the next run tries again, however often. One nix-offload
# was asked wrongly for, 64, that a fault of its own ended, 70, or its
# configuration, 78, whose command couldn't be run, 126 and 127, or that
# a signal ended, judged nothing either, and is tried again until the
# head's count of them reaches the bound, which marks it. Any other
# failed, and marks it.
ended() {
  local tried=0
  case $2 in
  75) kept "$1 found nowhere to run at $short, so it's tried next run" ;;
  69) kept "$1 ended $2 at $short, judging nothing, so it's tried next run" ;;
  64 | 70 | 78 | 126 | 127 | 12[89] | 1[3-9][0-9] | 2[0-9][0-9])
    if [ -e "$marks/$head.unjudged" ]; then
      tried=$(<"$marks/$head.unjudged")
    fi
    # A count that isn't a number, as one cut short, counts none.
    if ! [[ $tried =~ ^[0-9]+$ ]]; then
      tried=0
    fi
    tried=$((tried + 1))
    if [ "$tried" -ge "$tries" ]; then
      mark "failed $1 (ended $2, judging nothing, $tried times)"
      kept "$1 ended $2 at $short, judging nothing, $tried times, and runs again once $marks/$head is removed"
    fi
    mkdir -p -- "$marks"
    echo "$tried" >"$marks/$head.unjudged"
    kept "$1 ended $2 at $short, judging nothing (try $tried of $tries), so it's tried next run"
    ;;
  *) ;;
  esac
  mark "failed $1 (ended $2)"
  kept "$1 failed at $short, ending $2"
}

command -v merge-net >/dev/null || kept "merge-net isn't on its PATH, so it merges nothing"
git checkout --quiet --force -B "$branch" "$head" >&2 ||
  kept "its branch couldn't be checked out at $short"

passed=true
said=$(merge-net ready "$head" 2>&1) || passed=false
if [ "$passed" = false ]; then
  echo "$said" >&2
  # A mark with no words is one written before 7 December, as its gate
  # began: it says nothing of how that gate ended, so the gate runs.
  how=''
  if [ -e "$marks/$head" ]; then
    how=$(<"$marks/$head")
  fi
  # Where the gate passed in an earlier run, a refusal says the mark
  # that keeps it from running again.
  before=''
  case $how in
  failed\ *)
    kept "${how#failed } failed at $short before, and runs again once $marks/$head is removed"
    ;;
  passed)
    before="; its gate passed there before, and runs again only once $marks/$head is removed"
    ;;
  *)
    # No session reads this gate's words to take it elsewhere, so it
    # waits its turn, as merge-net's run again does.
    NIX_OFFLOAD_WAITS_HERE=1 nix-offload there --lent-only --changed >&2 </dev/null ||
      ended "its gate" "$?"
    mark passed
    ;;
  esac
  merge-net needs >&2 || kept "merge-net needs failed at $short"
  # What needs named to run first is read from the line it kept, the
  # head's newest: its words are for a person. A line that isn't JSON,
  # as one a crash cut short, is passed over as merge-net passes it.
  state=${MERGE_NET_STATE:-$HOME/.local/state/net}
  named=''
  if [ -e "$state/needs.jsonl" ]; then
    lines=$(jq -c -R --arg head "$head" \
      'fromjson? | select(type == "object" and .head == $head)' "$state/needs.jsonl") || lines=''
    named=${lines##*$'\n'}
  fi
  if [ -z "$named" ]; then
    kept "merge-net needs kept no line for $short in $state/needs.jsonl"
  fi
  # A line naming no list of tests says nothing of what runs first, which
  # isn't that nothing does.
  lists=$(jq -r '"\(.tests | type) \(.subtests | type)"' <<<"$named")
  if [ "$lists" != "array array" ]; then
    kept "merge-net needs kept no line naming its tests for $short in $state/needs.jsonl"
  fi
  # Subtests and patterns name no one check to build, so a hand runs them.
  subtests=$(jq -r '.subtests | length' <<<"$named")
  if [ "$subtests" != 0 ]; then
    kept "merge-net needs names subtests to run first at $short, which a hand runs"
  fi
  tests=$(jq -r '.tests[]' <<<"$named")
  while read -r test; do
    if [ -z "$test" ]; then
      continue
    fi
    if ! [[ $test =~ ^[a-z0-9][a-z0-9-]*$ ]]; then
      kept "merge-net needs names $test to run first at $short, a pattern a hand runs"
    fi
    # The check ready holds a pass of, whatever this machine is; and
    # nothing of the list is left for the build to read in the test's
    # place.
    nix-offload there . "checks.x86_64-linux.$test" >&2 </dev/null || ended "$test" "$?"
  done <<<"$tests"
  passed=true
  said=$(merge-net ready "$head" 2>&1) || passed=false
  if [ "$passed" = false ]; then
    echo "$said" >&2
    kept "merge-net ready refused $short: ${said##*$'\n'}$before"
  fi
fi
"$pr" pr merge "$url" --merge --match-head-commit "$head" --body "$words" >&2 ||
  kept "merge-net ready passed at $short, and the merge was refused"
