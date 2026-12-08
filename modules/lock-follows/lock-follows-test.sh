#!/usr/bin/env bash
# The test of lock-follows (lock-follows.sh), against stand-ins: origin is
# a bare repository whose main locks a mycelium from GitHub and a nixpkgs,
# upstream is a repository git reaches in GitHub's place, and gh, nix,
# merge-net and nix-offload are stand-ins. gh keeps its pull requests in a
# JSON file, opens one only for a branch origin has, closes one whose
# branch is deleted, and merges one open ready into origin's main at the
# head named alone, as GitHub does; merge-net's ready passes at a head
# whose gate nix-offload's stand-in ran, once each VM test its needs
# named ran there too; nix's `flake update INPUT` locks INPUT at what upstream's
# HEAD is, and `flake lock --override-input mycelium REF` at REF's rev,
# touching nothing else, for REF github:Jitsusama/mycelium/ and a rev in
# full alone. Long because every case runs on the state the cases before
# it left, the pull requests, branches and locks one run leaves being
# what the next is about, so split it would repeat that state in each
# part. Eighty-two cases: up to date does
# nothing; behind opens one, each upstream subject in a code span, so a
# "Fixes #12" closes nothing; behind with one open does nothing; newer,
# after main moved on, opens the newer and replaces the older draft,
# naming it, commenting on it, then closing it, then deleting its
# branch; newest replaces none of an older whose lock commit someone
# amended (another input's rev in its lock, or a line added to its
# message), one marked ready, another input's or a fork's (whose name
# origin's branch of the tool's commit shares), naming none and keeping
# each branch; declined, its draft closed by hand, isn't opened again or
# pushed over; declined with its branch deleted isn't opened again
# either; taken, a branch of its name holding the tool's commit with
# someone's file amended in, is left untouched with none opened; a
# failed create exits non-zero naming the step, and its next run opens
# on the branch already pushed, a fork's closed draft of that name
# declining nothing; a failed close leaves the older open, its branch
# kept; a refused delete leaves the olders closed, their branches kept,
# and says so; a failed listing of pull requests exits 75; a failed
# fetch exits 75 and writes its line. Then, given a green ref and
# --ready: the ref missing, off the branch followed, merged into it from
# the side, at main's lock or behind it, does nothing, as does a newer
# one while main's lock is off upstream's main; a newer one opens ready,
# locking the green commit, not upstream's newest, saying the move in
# full on a line of its own, and replaces its own older draft and its
# own ready one that moves the lock from a rev main no longer locks;
# with that one open it does nothing, until GitHub says it opened over
# two hours ago or main's lock moves under it, when it says it's stuck,
# on stderr too, and ends 1; with main's lock naming no rev it does
# nothing; with green moved on it waits on that one, opened under two
# hours ago, its commit three hours old or not, and once opened over two
# hours ago says it's stuck and ends 1, after a second input has had its
# turn; a hand moving main's lock under it, it replaces that one; and
# when nix doesn't take the rev, or moves more than it, it stops before
# pushing, naming the step, then opens once nix moves the rev alone.
# Then, given --merge too: with no merge-net on its PATH it waits, saying
# so; with its gate finding nowhere to run, or no builder answering it,
# it waits unmarked and tries next run; with its gate's command not
# found, or its gate ending another way that judged nothing, it counts
# the try and marks the head as failed at the fourth, a signal's try
# counted over a count that is no number; with a failed build's end it
# marks the head as failed; with nowhere taking its gate it leaves
# the tries counted before; with a count written 08 it reads eight;
# with its lander ended with its gate it counts each run as it began
# and begins no fifth; with its gate failing it waits,
# saying so, and runs no gate again at that head, naming the mark to
# remove; with a VM test judging nothing it counts that test's tries
# apart, its pass ending its count, leaves them as counted where
# nowhere takes the test, and marks the head at its fourth;
# with a VM test failing it marks the head with the test and runs
# nothing there again; with a mark that has no words it gates again;
# with needs naming subtests it waits for a hand, and with its
# line naming no tests says so; with ready refusing a head whose gate
# passed it runs the VM test needs names, merges nothing, and asks needs
# and ready again each run with no gate run again; with ready passing
# after each VM test needs names ran, it
# merges its own at its head, saying both revs and a line for the
# person, after which it's up to date; a newer green
# opens one saying it merges it itself; green moving on, it lands the
# one it waited on rather than waiting; without --merge it lands none,
# asking merge-net nothing; a refused merge is said, and the next run,
# its clone left elsewhere, merges on the branch with no gate run again;
# one of its name whose lock
# writes a revCount too is waited on unmerged, and one moving the
# node's repo is no one of its own; one whose rev is past the green it
# now follows is waited on unmerged; and --merge without --ready is
# asked wrongly.
#
#   lock-follows-test.sh LOCK-FOLLOWS
set -euo pipefail

program=$1
here=$PWD
bin=$here/bin
checkout=$here/state/checkout
record=$here/state/runs.jsonl
prs=$here/prs.json
mkdir -p "$bin"

export HOME=$here/home
export GIT_CONFIG_GLOBAL=$here/gitconfig
export GIT_CONFIG_NOSYSTEM=1
git config --global user.name "lock-follows test"
git config --global user.email "test@example.com"
git config --global init.defaultBranch main
git config --global commit.gpgsign false
# GitHub, as flake.lock names upstream, is a folder here.
git config --global url."$here/github/".insteadOf "https://github.com/"

cat >"$bin/gh" <<EOF
#!$BASH
set -euo pipefail
prs=$prs
[ -e "\$prs" ] || echo '[]' >"\$prs"
echo "gh \$*" >>$here/gh-said
[ "\$1" = pr ] || { echo "gh stand-in: asked \$*" >&2; exit 1; }
case \$2 in
list)
  # A listing fails once while its flag stands, as GitHub's can.
  if [ -e $here/list-fails ]; then
    rm $here/list-fails
    echo "gh stand-in: couldn't list the pull requests" >&2
    exit 1
  fi
  if [ "\$*" = "pr list --state open --limit 100 --json number,headRefName,url,isCrossRepository,isDraft,createdAt" ]; then
    jq -c 'map(select(.state == "open")
      | {number, headRefName, url, isCrossRepository: (.isCrossRepository // false),
        isDraft: .draft, createdAt: .created})' "\$prs"
  elif [ "\$#" = 8 ] && [ "\$3 \$4 \$5 \$7 \$8" = "--state closed --head --json number,isCrossRepository" ]; then
    jq -c --arg head "\$6" 'map(select(.state == "closed" and .headRefName == \$head)
      | {number, isCrossRepository: (.isCrossRepository // false)})' "\$prs"
  else
    echo "gh stand-in: listed by \$*" >&2
    exit 1
  fi
  ;;
create)
  # Opened as a draft, or ready when no --draft is given.
  draft=false
  if [ "\$3" = --draft ]; then
    draft=true
  else
    set -- "\$1" "\$2" --ready "\${@:3}"
  fi
  [ "\$4 \$5 \$6 \$8" = "--base main --head --title" ] ||
    { echo "gh stand-in: opened by \$*" >&2; exit 1; }
  # A create fails once while its flag stands, as GitHub's can.
  if [ -e $here/create-fails ]; then
    rm $here/create-fails
    echo "gh stand-in: couldn't open the pull request" >&2
    exit 1
  fi
  [ "\${10}" = --body-file ] || { echo "gh stand-in: no body file" >&2; exit 1; }
  git ls-remote --exit-code $here/origin.git "refs/heads/\$7" >/dev/null ||
    { echo "gh stand-in: origin has no branch \$7" >&2; exit 1; }
  number=\$((\$(jq length "\$prs") + 1))
  created=\$(date -u +%Y-%m-%dT%H:%M:%SZ)
  jq --argjson number "\$number" --arg head "\$7" --arg title "\$9" \
    --rawfile body "\${11}" --argjson draft "\$draft" --arg created "\$created" \
    '. + [{number: \$number, headRefName: \$head, title: \$title, body: \$body,
      draft: \$draft, state: "open", created: \$created,
      url: "https://example.com/pull/\(\$number)"}]' \
    "\$prs" >"\$prs.new"
  mv "\$prs.new" "\$prs"
  echo "Creating draft pull request for \$7 into main"
  echo "https://example.com/pull/\$number"
  ;;
comment)
  [ "\$#" = 5 ] && [ "\$4" = --body ] || { echo "gh stand-in: commented by \$*" >&2; exit 1; }
  jq --argjson number "\$3" --arg comment "\$5" \
    'map(if .number == \$number then .comments += [\$comment] else . end)' \
    "\$prs" >"\$prs.new"
  mv "\$prs.new" "\$prs"
  ;;
close)
  [ "\$#" = 3 ] || { echo "gh stand-in: closed by \$*" >&2; exit 1; }
  # A close fails once while its flag stands, as GitHub's can.
  if [ -e $here/close-fails ]; then
    rm $here/close-fails
    echo "gh stand-in: couldn't close the pull request" >&2
    exit 1
  fi
  state=\$(jq -r --argjson number "\$3" '.[] | select(.number == \$number) | .state' "\$prs")
  if [ "\$state" = closed ]; then
    echo "! Pull request #\$3 is already closed" >&2
    exit 0
  fi
  jq --argjson number "\$3" \
    'map(if .number == \$number then .state = "closed" | .closedBy = "close" else . end)' \
    "\$prs" >"\$prs.new"
  mv "\$prs.new" "\$prs"
  ;;
merge)
  [ "\$#" = 8 ] && [ "\$4 \$5 \$7" = "--merge --match-head-commit --body" ] ||
    { echo "gh stand-in: merged by \$*" >&2; exit 1; }
  # A merge is refused once while its flag stands, as GitHub's can be.
  if [ -e $here/merge-fails ]; then
    rm $here/merge-fails
    echo "gh stand-in: couldn't merge the pull request" >&2
    exit 1
  fi
  branch=\$(jq -r --arg url "\$3" '.[]
    | select(.url == \$url and .state == "open" and (.draft | not)) | .headRefName' "\$prs")
  [ -n "\$branch" ] || { echo "gh stand-in: \$3 isn't open ready" >&2; exit 1; }
  at=\$(git -C $here/origin.git rev-parse "refs/heads/\$branch")
  [ "\$at" = "\$6" ] || { echo "gh stand-in: \$branch is at \$at, not \$6" >&2; exit 1; }
  work=$here/merge-work
  rm -rf "\$work"
  git clone --quiet $here/origin.git "\$work"
  git -C "\$work" merge --quiet --no-ff "origin/\$branch" --message "Merge \$branch"
  git -C "\$work" push --quiet origin HEAD:main
  jq --arg url "\$3" 'map(if .url == \$url then .state = "merged" else . end)' \
    "\$prs" >"\$prs.new"
  mv "\$prs.new" "\$prs"
  ;;
*)
  echo "gh stand-in: asked \$*" >&2
  exit 1
  ;;
esac
EOF
# merge-net's ready passes at a head whose gate passed, once every VM
# test the needs stand-in named ran there; its needs keeps a line naming
# what needs-names holds, as merge-net's keeps one in needs.jsonl. It
# stands aside until the merge cases put it on PATH.
cat >"$here/merge-net" <<EOF
#!$BASH
set -euo pipefail
head=\$(git rev-parse HEAD)
echo "merge-net \$* on \$(git rev-parse --abbrev-ref HEAD) at \$head" >>$here/net-said
case \$1 in
ready)
  # Asked with no word to leave a draft one, the real one would mark
  # a pull request someone turned to a draft ready again.
  if [ -z "\${MERGE_NET_LEAVES_DRAFTS-}" ]; then
    echo "not ready: asked with no word to leave a draft one"
    exit 1
  fi
  owed=\$(jq -r '.tests[]' $here/needs-names)
  passed=true
  [ ! -e $here/ready-refuses ] || passed=false
  [ -e "$here/gate-passed/\$2" ] || passed=false
  for test in \$owed; do
    [ -e "$here/vm-ran/\$test-\$2" ] || passed=false
  done
  if [ "\$passed" = true ]; then
    echo "ready: every check the change touched passed at \$2"
    exit 0
  fi
  echo "merge-net stand-in: asked ready at \$2"
  # While its flag stands, what keeps the head is nothing a gate cures.
  if [ -e $here/ready-refuses ]; then
    echo "not ready: its pull request is a draft"
    exit 1
  fi
  echo "not ready: no gate passed at \$2"
  exit 1
  ;;
needs)
  mkdir -p $here/net-state
  jq -c --arg head "\$head" '{asked: "gate", head: \$head} + .' $here/needs-names \
    >>$here/net-state/needs.jsonl
  # While its flag stands, another head's line follows its own, and
  # after that a line a crash cut short.
  if [ -e $here/needs-cut-short ]; then
    echo '{"asked": "gate", "head": "another", "tests": ["vm-of-another-head"], "subtests": []}' \
      >>$here/net-state/needs.jsonl
    echo '{"asked": "gate", "head": "cut sho' >>$here/net-state/needs.jsonl
  fi
  ;;
*)
  echo "merge-net stand-in: asked \$*" >&2
  exit 1
  ;;
esac
EOF
# nix-offload runs the gate, which fails while its flag stands, finds
# nowhere to run, ending 75, while that flag does, ends 69, no builder
# answering, while that one does, ends the lander that asked with a
# TERM, as the unit's stop ends both, while gate-killed stands, and ends
# as the code in gate-ends says while that stands; and a VM test by the
# name merge-net's ready holds a pass of, reading its stdin through as a
# command that reaches a builder does, and ending as the code in vm-ends
# says while that stands, or the code in vm-ends-NAME for the test NAME
# alone, each at the head the clone is on.
cat >"$bin/nix-offload" <<EOF
#!$BASH
set -euo pipefail
head=\$(git rev-parse HEAD)
echo "nix-offload \$* waits=\${NIX_OFFLOAD_WAITS_HERE:-} at \$head" >>$here/offload-said
if [ "\$*" = "there --lent-only --changed" ]; then
  if [ -e $here/gate-away ]; then
    echo "nix-offload stand-in: nowhere takes the run" >&2
    exit 75
  fi
  if [ -e $here/gate-unanswered ]; then
    echo "nix-offload stand-in: no builder answered" >&2
    exit 69
  fi
  if [ -e $here/gate-fails ]; then
    echo "nix-offload stand-in: a check the change touched failed" >&2
    exit 1
  fi
  if [ -e $here/gate-killed ]; then
    echo "nix-offload stand-in: the lander is ended with its gate" >&2
    kill -TERM "\$PPID"
    exit 1
  fi
  if [ -e $here/gate-ends ]; then
    echo "nix-offload stand-in: the gate ended as its flag says" >&2
    exit "\$(<$here/gate-ends)"
  fi
  mkdir -p $here/gate-passed
  : >"$here/gate-passed/\$head"
  exit 0
fi
if [ "\$#" = 3 ] && [ "\$1 \$2" = "there ." ] && [[ \$3 == checks.x86_64-linux.* ]]; then
  cat >/dev/null
  if [ -e $here/vm-ends ]; then
    echo "nix-offload stand-in: the VM test ended as its flag says" >&2
    exit "\$(<$here/vm-ends)"
  fi
  if [ -e "$here/vm-ends-\${3##*.}" ]; then
    echo "nix-offload stand-in: this VM test ended as its own flag says" >&2
    exit "\$(<"$here/vm-ends-\${3##*.}")"
  fi
  mkdir -p $here/vm-ran
  : >"$here/vm-ran/\${3##*.}-\$head"
  exit 0
fi
echo "nix-offload stand-in: asked \$*" >&2
exit 1
EOF
chmod +x "$here/merge-net" "$bin/nix-offload"
cat >"$bin/nix" <<EOF
#!$BASH
set -euo pipefail
# \`flake lock --override-input mycelium github:Jitsusama/mycelium/REV\`,
# REV in full, locks mycelium at REV, touching nothing else; any other
# reference is refused. While its flag stands, it writes the override
# into the input's original as well, as a nix might.
if [ "\$#" = 5 ] && [ "\$1 \$2 \$3" = "flake lock --override-input" ]; then
  [ "\$4" = mycelium ] && [[ \$5 =~ ^github:Jitsusama/mycelium/[0-9a-f]{40}\$ ]] ||
    { echo "nix stand-in: overridden by \$*" >&2; exit 1; }
  node=\$(jq -r --arg input "\$4" '.nodes.root.inputs[\$input]' flake.lock)
  # While its flag stands it leaves the lock as it was, saying nothing.
  if [ -e $here/rev-stays ]; then
    exit 0
  fi
  if [ -e $here/original-moves ]; then
    jq --arg node "\$node" --arg rev "\${5##*/}" '.nodes[\$node].original.rev = \$rev' \\
      flake.lock >flake.lock.new
    mv flake.lock.new flake.lock
  fi
  jq --arg node "\$node" --arg rev "\${5##*/}" '.nodes[\$node].locked.rev = \$rev' \\
    flake.lock >flake.lock.new
  mv flake.lock.new flake.lock
  exit 0
fi
[ "\$#" = 3 ] && [ "\$1 \$2" = "flake update" ] ||
  { echo "nix stand-in: asked \$*" >&2; exit 1; }
node=\$(jq -r --arg input "\$3" '.nodes.root.inputs[\$input]' flake.lock)
original=\$(jq -r --arg node "\$node" \\
  '.nodes[\$node].original | "https://github.com/\(.owner)/\(.repo)"' flake.lock)
rev=\$(git ls-remote "\$original" HEAD | cut -f1)
jq --arg node "\$node" --arg rev "\$rev" '.nodes[\$node].locked.rev = \$rev' \\
  flake.lock >flake.lock.new
mv flake.lock.new flake.lock
EOF
chmod +x "$bin/gh" "$bin/nix"
export PATH=$bin:$PATH

# Upstream, with a first commit main locks.
upstream=$here/github/Jitsusama/mycelium
git init --quiet "$upstream"
git -C "$upstream" commit --quiet --allow-empty --message "the first"
first=$(git -C "$upstream" rev-parse HEAD)

# Origin, whose main locks upstream's first commit.
seed=$here/seed
git init --quiet "$seed"
jq -n --arg rev "$first" '{
  nodes: {
    mycelium: {
      locked: {owner: "Jitsusama", repo: "mycelium", rev: $rev, type: "github"},
      original: {owner: "Jitsusama", repo: "mycelium", type: "github"}
    },
    nixpkgs: {
      locked: {
        owner: "NixOS", repo: "nixpkgs", type: "github",
        rev: "0000000000000000000000000000000000000001"
      },
      original: {owner: "NixOS", ref: "nixos-unstable", repo: "nixpkgs", type: "github"}
    },
    root: {inputs: {mycelium: "mycelium", nixpkgs: "nixpkgs"}}
  },
  root: "root",
  version: 7
}' >"$seed/flake.lock"
git -C "$seed" add flake.lock
git -C "$seed" commit --quiet --message "the lock"
git clone --quiet --bare "$seed" "$here/origin.git"
main=$(git -C "$here/origin.git" rev-parse main)
# Deleting a branch closes the open pull requests from it, as GitHub does.
cat >"$here/origin.git/hooks/post-receive" <<EOF
#!$BASH
set -euo pipefail
while read -r _ new ref; do
  if [ -z "\${new//0/}" ] && [ -e $prs ]; then
    jq --arg head "\${ref#refs/heads/}" 'map(if .state == "open" and .headRefName == \$head
        and ((.isCrossRepository // false) | not)
      then .state = "closed" | .closedBy = "its branch deleted" else . end)' \
      $prs >$prs.new
    mv $prs.new $prs
  fi
done
EOF
chmod +x "$here/origin.git/hooks/post-receive"

failures=0
fail() {
  echo "FAIL $1" >&2
  failures=$((failures + 1))
}

# Each check below reads what it checks into a variable first, so a
# failing git or jq ends the test rather than passing unseen.

# Runs lock-follows once for mycelium, and checks it ended as wanted and
# its run added one line, which it printed, saying what it did.
# Each run takes the flags in flags, none until the green cases.
flags=()
run() {
  local case=$1 want=$2 did=$3 ended=0 before=0 after=0 told said
  if [ -e "$record" ]; then
    before=$(wc -l <"$record")
  fi
  "$program" --checkout "$checkout" --repository "$here/origin.git" \
    --prefix lock-follows --record "$record" "${flags[@]}" mycelium >"$here/said" 2>"$here/told" || ended=$?
  told=$(<"$here/told")
  if [ "$ended" != "$want" ]; then
    fail "$case: ended $ended, wanted $want: $told"
  fi
  if [ -e "$record" ]; then
    after=$(wc -l <"$record")
  fi
  if [ "$after" != "$((before + 1))" ]; then
    fail "$case: the run added $((after - before)) lines to its record, not one"
    return 0
  fi
  line=$(tail -n 1 "$record")
  shape=$(jq -r '"\(.did) \(.input) \(.when | type)"' <<<"$line")
  if [ "$shape" != "$did mycelium string" ]; then
    fail "$case: its line said $line, not that it did $did for mycelium, and when"
  fi
  said=$(<"$here/said")
  if [ "$said" != "$line" ]; then
    fail "$case: it printed $said rather than its line"
  fi
}

# How many pull requests there are, and how many are open, as "ALL OPEN".
counted() {
  if [ -e "$prs" ]; then
    count=$(jq -r '"\(length) \(map(select(.state == "open")) | length)"' "$prs")
  else
    count="0 0"
  fi
}

# The branches lock-follows pushed to origin.
pushed() {
  branches=$(git -C "$here/origin.git" branch --list 'lock-follows/*')
}

# Where origin's BRANCH points, or nothing once it's gone.
head_of() {
  at=$(git -C "$here/origin.git" rev-parse --verify --quiet "refs/heads/$1" || true)
}

# Says what the run's line says it closed, kept the branch of, and left
# open, as "CLOSED KEPT LEFT".
outcome() {
  done_with=$(jq -c '"\(.closed) \(.closedBranchKept) \(.leftOpen)"' <<<"$line")
}

run "up to date" 0 up-to-date
counted
pushed
if [ "$count" != "0 0" ] || [ -n "$branches" ]; then
  fail "up to date: it opened a pull request or pushed a branch"
fi
revs=$(jq -r '"\(.locked) \(.upstream)"' <<<"$line")
if [ "$revs" != "$first $first" ]; then
  fail "up to date: its line doesn't say both revs are upstream's first: $line"
fi

# Upstream takes a commit whose subject would close an issue, and merges
# a change.
git -C "$upstream" commit --quiet --allow-empty --message "Fixes #12 in \`x\`"
fixes=$(git -C "$upstream" rev-parse HEAD)
git -C "$upstream" checkout --quiet -b change
git -C "$upstream" commit --quiet --allow-empty --message "a change"
git -C "$upstream" checkout --quiet main
git -C "$upstream" merge --quiet --no-ff change \
  --message "Merge pull request #7 from someone/change"
second=$(git -C "$upstream" rev-parse HEAD)
branch=lock-follows/mycelium-${second:0:8}

run "behind" 0 opened
counted
pr=$(jq -c '.[0] // {}' "$prs")
shape=$(jq -r '"\(.headRefName) \(.draft) \(.title)"' <<<"$pr")
if [ "$count" != "1 1" ] || [ "$shape" != "$branch true Lock Mycelium ${second:0:8}" ]; then
  fail "behind: it didn't open one draft pull request, titled for the rev, from $branch: $pr"
fi
body=$(jq -r .body <<<"$pr")
if [[ $body != *"- ${second:0:7} \`Merge pull request Jitsusama/mycelium#7 from someone/change\`"* ]]; then
  fail "behind: its body doesn't list upstream's merge, naming #7 as upstream's, in a code span: $body"
fi
if [[ $body != *"- ${fixes:0:7} \`Fixes Jitsusama/mycelium#12 in 'x'\`"* ]]; then
  fail "behind: its body doesn't hold the subject saying Fixes in a code span it can't end: $body"
fi
if [[ $body == *"the first"* ]]; then
  fail "behind: its body lists the commit main already locked: $body"
fi
subject=$(git -C "$here/origin.git" log --format=%s -1 "$branch")
parent=$(git -C "$here/origin.git" rev-parse "$branch^")
if [ "$subject" != "build(mycelium): lock mycelium ${second:0:8}" ] ||
  [ "$parent" != "$main" ]; then
  fail "behind: the branch's commit is '$subject' on $parent, not a lock commit on main"
fi
locked=$(git -C "$here/origin.git" show "$branch:flake.lock")
rev=$(jq -r .nodes.mycelium.locked.rev <<<"$locked")
nixpkgs=$(jq -c .nodes.nixpkgs <<<"$locked")
was=$(jq -c .nodes.nixpkgs "$seed/flake.lock")
changed=$(git -C "$here/origin.git" diff --name-only main "$branch")
if [ "$rev" != "$second" ] || [ "$nixpkgs" != "$was" ] || [ "$changed" != flake.lock ]; then
  fail "behind: the branch doesn't lock mycelium alone at upstream's newest"
fi
now=$(git -C "$here/origin.git" rev-parse main)
if [ "$now" != "$main" ]; then
  fail "behind: origin's main moved"
fi

run "behind with one open" 0 open-already
counted
if [ "$count" != "1 1" ]; then
  fail "behind with one open: it opened or closed one"
fi
said=$(jq -r .pr <<<"$line")
if [ "$said" != https://example.com/pull/1 ]; then
  fail "behind with one open: its line doesn't name the one open: $line"
fi

# Origin's main moves on, and upstream merges a newer change.
echo "what core is" >"$seed/README.md"
git -C "$seed" add README.md
git -C "$seed" commit --quiet --message "a readme"
git -C "$seed" push --quiet "$here/origin.git" HEAD:main
git -C "$upstream" commit --quiet --allow-empty --message "a newer change"
third=$(git -C "$upstream" rev-parse HEAD)

run "newer" 0 opened
counted
older=$(jq -c '.[0] // {}' "$prs")
newer=$(jq -c '.[1] // {}' "$prs")
state=$(jq -r '"\(.state) \(.closedBy)"' <<<"$older")
head=$(jq -r .headRefName <<<"$newer")
if [ "$count" != "2 1" ] || [ "$state" != "closed close" ] ||
  [ "$head" != "lock-follows/mycelium-${third:0:8}" ]; then
  fail "newer: it didn't open one for the newer rev and close the older itself: $state"
fi
comment=$(jq -r '.comments // [] | join(" ")' <<<"$older")
if [[ $comment != "Replaced by https://example.com/pull/2, which locks mycelium at ${third:0:8}." ]]; then
  fail "newer: the older's one comment doesn't name the newer: $comment"
fi
body=$(jq -r .body <<<"$newer")
if [[ $body != *"Replaces #1"* ]]; then
  fail "newer: the newer's body doesn't name the older it replaces: $body"
fi
outcome
if [ "$done_with" != '"[1] [] []"' ]; then
  fail "newer: its line doesn't name the one it closed alone: $line"
fi
head_of "$branch"
if [ -n "$at" ]; then
  fail "newer: the older's branch is still on origin"
fi

# Pushes BRANCH to origin holding what lock-follows would for REV: one
# commit on main locking mycelium alone, with the tool's two lines, and
# MORE after them.
work=$here/work
git clone --quiet "$here/origin.git" "$work"
lock_commit() {
  local branch=$1 rev=$2 more=${3:-}
  git -C "$work" fetch --quiet origin
  git -C "$work" checkout --quiet -B made origin/main
  jq --arg rev "$rev" '.nodes.mycelium.locked.rev = $rev' "$work/flake.lock" >"$work/flake.lock.new"
  mv "$work/flake.lock.new" "$work/flake.lock"
  git -C "$work" commit --quiet --message "build(mycelium): lock mycelium ${rev:0:8}

Moves mycelium from ${first:0:8} to ${rev:0:8}, its upstream's newest.$more" -- flake.lock
  git -C "$work" push --quiet origin "HEAD:refs/heads/$branch"
}

# Someone amends the newer's lock commit to lock another nixpkgs too,
# keeping its message. Another input whose name extends mycelium's has a
# draft open; a fork has one on a branch named as origin's holding the
# tool's commit for that rev, an earlier run's that never opened; one
# holds the tool's commit with a line added to its message; and one
# holding the tool's commit was marked ready. Upstream merges again.
newer_branch=lock-follows/mycelium-${third:0:8}
git -C "$work" fetch --quiet origin
git -C "$work" checkout --quiet -B newer "origin/$newer_branch"
jq '.nodes.nixpkgs.locked.rev = "0000000000000000000000000000000000000002"' \
  "$work/flake.lock" >"$work/flake.lock.new"
mv "$work/flake.lock.new" "$work/flake.lock"
git -C "$work" commit --quiet --amend --no-edit -- flake.lock
git -C "$work" push --quiet --force origin "HEAD:refs/heads/$newer_branch"
amended=$(git -C "$work" rev-parse HEAD)
forked=bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
reworded=cccccccccccccccccccccccccccccccccccccccc
ready=dddddddddddddddddddddddddddddddddddddddd
lock_commit "lock-follows/mycelium-${forked:0:8}" "$forked"
lock_commit "lock-follows/mycelium-${reworded:0:8}" "$reworded" "

Also pins it for the release."
lock_commit "lock-follows/mycelium-${ready:0:8}" "$ready"
jq --arg forked "lock-follows/mycelium-${forked:0:8}" \
  --arg reworded "lock-follows/mycelium-${reworded:0:8}" \
  --arg ready "lock-follows/mycelium-${ready:0:8}" '. + [
  {number: 3, headRefName: "lock-follows/mycelium-relay-abcdef12", state: "open",
    draft: true, url: "https://example.com/pull/3"},
  {number: 4, headRefName: $forked, state: "open", draft: true,
    isCrossRepository: true, url: "https://example.com/pull/4"},
  {number: 5, headRefName: $reworded, state: "open", draft: true,
    url: "https://example.com/pull/5"},
  {number: 6, headRefName: $ready, state: "open", draft: false,
    url: "https://example.com/pull/6"}
]' "$prs" >"$prs.new"
mv "$prs.new" "$prs"
standing=$(git -C "$here/origin.git" for-each-ref --format='%(refname) %(objectname)' 'refs/heads/lock-follows/')
git -C "$upstream" commit --quiet --allow-empty --message "the newest change"
newest=$(git -C "$upstream" rev-parse HEAD)

run "newest" 0 opened
states=$(jq -r 'map(.state) | join(" ")' "$prs")
if [ "$states" != "closed open open open open open open" ]; then
  fail "newest: it closed an amended one, another input's, a fork's or a ready one: $states"
fi
outcome
if [ "$done_with" != '"[] [] []"' ]; then
  fail "newest: its line names one closed or left: $line"
fi
body=$(jq -r '.[6].body // ""' "$prs")
if [[ $body == *Replaces* ]]; then
  fail "newest: its body names one it doesn't replace: $body"
fi
now=$(git -C "$here/origin.git" for-each-ref --format='%(refname) %(objectname)' 'refs/heads/lock-follows/' |
  grep -v "mycelium-${newest:0:8}" || true)
if [ "$now" != "$standing" ]; then
  fail "newest: it deleted or moved a branch it doesn't replace: $now"
fi
head_of "$newer_branch"
if [ "$at" != "$amended" ]; then
  fail "newest: it deleted or moved the branch whose lock someone amended: $at"
fi

# The newest's draft is closed by hand, to decline that rev; its branch
# stays on origin, as GitHub leaves it.
newest_branch=$(jq -r '.[6].headRefName' "$prs")
jq '.[6].state = "closed"' "$prs" >"$prs.new"
mv "$prs.new" "$prs"
head_of "$newest_branch"
before=$at

run "declined" 0 declined
counted
if [ "$count" != "7 5" ]; then
  fail "declined: it opened one again: $count"
fi
head_of "$newest_branch"
if [ "$at" != "$before" ]; then
  fail "declined: it pushed over the declined rev's branch"
fi
said=$(jq -r '"\(.branch) \(.number)"' <<<"$line")
if [ "$said" != "$newest_branch 7" ]; then
  fail "declined: its line doesn't name the branch and the closed one: $line"
fi

# The declined draft's branch is deleted, as GitHub's button does.
git -C "$here/origin.git" branch --quiet --delete --force "$newest_branch"

run "declined, its branch deleted" 0 declined
counted
if [ "$count" != "7 5" ]; then
  fail "declined, its branch deleted: it opened one again: $count"
fi
head_of "$newest_branch"
if [ -n "$at" ]; then
  fail "declined, its branch deleted: it pushed the declined rev's branch again"
fi
said=$(jq -r '"\(.branch) \(.number)"' <<<"$line")
if [ "$said" != "$newest_branch 7" ]; then
  fail "declined, its branch deleted: its line doesn't name the branch and the closed one: $line"
fi

# Upstream merges again, and someone pushes to the branch that rev's
# would have, with no pull request, the tool's commit with a file of
# their own amended in.
git -C "$upstream" commit --quiet --allow-empty --message "a taken change"
taken=$(git -C "$upstream" rev-parse HEAD)
taken_branch=lock-follows/mycelium-${taken:0:8}
lock_commit "$taken_branch" "$taken"
echo "someone's work" >"$work/work.txt"
git -C "$work" add work.txt
git -C "$work" commit --quiet --amend --no-edit
git -C "$work" push --quiet --force origin "HEAD:refs/heads/$taken_branch"
head_of "$taken_branch"
before=$at

run "taken" 0 taken
counted
if [ "$count" != "7 5" ]; then
  fail "taken: it opened or closed one: $count"
fi
head_of "$taken_branch"
if [ "$at" != "$before" ]; then
  fail "taken: it moved or deleted someone else's branch: $at"
fi
said=$(jq -r .branch <<<"$line")
if [ "$said" != "$taken_branch" ]; then
  fail "taken: its line doesn't name the branch: $line"
fi

# Upstream merges again; a fork's closed draft has a branch named like
# that rev's, and opening the tool's own fails once.
git -C "$upstream" commit --quiet --allow-empty --message "a change whose opening fails"
retried=$(git -C "$upstream" rev-parse HEAD)
retried_branch=lock-follows/mycelium-${retried:0:8}
jq --arg head "$retried_branch" '. + [
  {number: 8, headRefName: $head, state: "closed", isCrossRepository: true,
    draft: true, url: "https://example.com/pull/8"}
]' "$prs" >"$prs.new"
mv "$prs.new" "$prs"
touch "$here/create-fails"

run "a failed create" 1 failed
step=$(jq -r .step <<<"$line")
if [ "$step" != "opening the pull request" ]; then
  fail "a failed create: its line doesn't say it failed opening: $line"
fi
counted
if [ "$count" != "8 5" ]; then
  fail "a failed create: it opened or closed one: $count"
fi
head_of "$retried_branch"
pushed_head=$at
if [ -z "$pushed_head" ]; then
  fail "a failed create: it didn't push its branch before opening"
fi

run "a failed create, run again" 0 opened
counted
shape=$(jq -r '.[8] // {} | "\(.headRefName) \(.state)"' "$prs")
if [ "$count" != "9 6" ] || [ "$shape" != "$retried_branch open" ]; then
  fail "a failed create, run again: it didn't open one on the branch pushed: $count $shape"
fi
head_of "$retried_branch"
ahead=$(git -C "$here/origin.git" rev-list --count "main..$retried_branch")
if [ "$at" != "$pushed_head" ] || [ "$ahead" != 1 ]; then
  fail "a failed create, run again: it pushed the branch again, $ahead ahead of main"
fi
said=$(jq -r .pr <<<"$line")
if [ "$said" != https://example.com/pull/9 ]; then
  fail "a failed create, run again: its line doesn't name the one opened: $line"
fi

# Upstream merges again, and closing the older fails once.
git -C "$upstream" commit --quiet --allow-empty --message "a change whose older won't close"
unclosed=$(git -C "$upstream" rev-parse HEAD)
unclosed_branch=lock-follows/mycelium-${unclosed:0:8}
touch "$here/close-fails"

run "a failed close" 0 opened
state=$(jq -r '.[8].state' "$prs")
if [ "$state" != open ]; then
  fail "a failed close: the older it couldn't close isn't open: $state"
fi
outcome
if [ "$done_with" != '"[] [] [9]"' ]; then
  fail "a failed close: its line doesn't say it left the older open: $line"
fi
head_of "$retried_branch"
if [ "$at" != "$pushed_head" ]; then
  fail "a failed close: the older's branch moved or went: $at"
fi

# Upstream merges again, and origin refuses every delete, as a rule or a
# lost connection can.
git -C "$upstream" commit --quiet --allow-empty --message "a change whose older's branch stays"
cat >"$here/origin.git/hooks/pre-receive" <<EOF
#!$BASH
while read -r _ new _; do
  if [ -z "\${new//0/}" ]; then
    echo "origin refuses deletes" >&2
    exit 1
  fi
done
EOF
chmod +x "$here/origin.git/hooks/pre-receive"
head_of "$unclosed_branch"
unclosed_head=$at

run "a refused delete" 0 opened
states=$(jq -r '.[8:] | map("\(.state) \(.closedBy)") | join(", ")' "$prs")
if [ "$states" != "closed close, closed close, open null" ]; then
  fail "a refused delete: it didn't close the olders whose branches it couldn't delete: $states"
fi
outcome
if [ "$done_with" != '"[9,10] [9,10] []"' ]; then
  fail "a refused delete: its line doesn't say it closed them with their branches kept: $line"
fi
head_of "$retried_branch"
kept=$at
head_of "$unclosed_branch"
if [ "$kept" != "$pushed_head" ] || [ "$at" != "$unclosed_head" ]; then
  fail "a refused delete: an older's branch moved or went"
fi
rm "$here/origin.git/hooks/pre-receive"

# Listing the pull requests fails.
git -C "$upstream" commit --quiet --allow-empty --message "a change listed later"
touch "$here/list-fails"
run "a failed listing" 75 failed
step=$(jq -r .step <<<"$line")
if [ "$step" != "listing pull requests" ]; then
  fail "a failed listing: its line doesn't say it failed listing: $line"
fi

# Origin can't be reached.
mv "$here/origin.git" "$here/gone.git"
run "a failed fetch" 75 failed
step=$(jq -r .step <<<"$line")
if [ "$step" != "fetching origin" ]; then
  fail "a failed fetch: its line doesn't say it failed fetching: $line"
fi
mv "$here/gone.git" "$here/origin.git"

# From here each run follows upstream's green ref and opens ready.
flags=(--green refs/heads/green --ready)

run "no green ref" 0 no-green
counted
if [ "$count" != "11 6" ]; then
  fail "no green ref: it opened or closed one: $count"
fi

# Green names a commit off the branch flake.lock follows.
git -C "$upstream" checkout --quiet -b side
git -C "$upstream" commit --quiet --allow-empty --message "a change off main"
git -C "$upstream" branch --quiet green
git -C "$upstream" checkout --quiet main

run "green off the branch" 0 off-the-branch
counted
if [ "$count" != "11 6" ]; then
  fail "green off the branch: it opened or closed one: $count"
fi

# Green names a commit merged into main from the side, never a main.
git -C "$upstream" branch --quiet --force green change

run "green merged from the side" 0 off-the-branch
counted
if [ "$count" != "11 6" ]; then
  fail "green merged from the side: it opened or closed one: $count"
fi

# Moves origin's main to lock mycelium at REV.
main_locks() {
  local work=$here/main-work
  rm -rf "$work"
  git clone --quiet "$here/origin.git" "$work"
  jq --arg rev "$1" '.nodes.mycelium.locked.rev = $rev' "$work/flake.lock" >"$work/flake.lock.new"
  mv "$work/flake.lock.new" "$work/flake.lock"
  git -C "$work" commit --quiet --message "lock mycelium at ${1:0:8}" -- flake.lock
  git -C "$work" push --quiet origin HEAD:main
}

# Green names what main locks.
git -C "$upstream" branch --quiet --force green "$first"

run "green at main's lock" 0 up-to-date
counted
if [ "$count" != "11 6" ]; then
  fail "green at main's lock: it opened or closed one: $count"
fi

# Main's lock moves past green: green is behind it.
main_locks "$second"
git -C "$upstream" branch --quiet --force green "$fixes"

run "green behind main's lock" 0 up-to-date
counted
pushed
if [ "$count" != "11 6" ] || [[ $branches == *"${fixes:0:8}"* ]]; then
  fail "green behind main's lock: it opened or pushed one: $count $branches"
fi

# Green moves to a newer main, with main past it, while main's lock is
# a commit off upstream's main, which no move from it reaches.
git -C "$upstream" commit --quiet --allow-empty --message "a green change"
greened=$(git -C "$upstream" rev-parse HEAD)
git -C "$upstream" commit --quiet --allow-empty --message "a change past green"
past=$(git -C "$upstream" rev-parse HEAD)
git -C "$upstream" branch --quiet --force green "$greened"
aside=$(git -C "$upstream" rev-parse side)
main_locks "$aside"
green_branch="lock-follows/mycelium-${greened:0:8}"

run "green, main's lock off the branch" 0 not-after-the-lock
counted
head_of "$green_branch"
if [ "$count" != "11 6" ] || [ -n "$at" ]; then
  fail "green, main's lock off the branch: it opened or pushed one: $count $at"
fi

# Main's lock is back on upstream's main, behind green. #6, one of its
# own marked ready, moves the lock from upstream's first, which main no
# longer locks, so it can't land.
main_locks "$second"

run "green" 0 opened
pr=$(jq -c '.[11] // {}' "$prs")
shape=$(jq -r '"\(.headRefName) \(.draft) \(.state)"' <<<"$pr")
if [ "$shape" != "$green_branch false open" ]; then
  fail "green: it didn't open one ready from $green_branch: $pr"
fi
locked=$(git -C "$here/origin.git" show "$green_branch:flake.lock")
rev=$(jq -r .nodes.mycelium.locked.rev <<<"$locked")
if [ "$rev" != "$greened" ]; then
  fail "green: it locked $rev, not green's $greened"
fi
body=$(jq -r .body <<<"$pr")
if [[ $body != *$'\n'"mycelium: $second..$greened"$'\n'* ]] || [[ $body != *"its upstream's newest green."* ]]; then
  fail "green: its body doesn't say the move in full on a line of its own, as green: $body"
fi
if [[ $body != *"Opened ready by lock-follows for whoever lands it"*"itself never merges"* ]]; then
  fail "green: its body doesn't say it's opened ready for another to land: $body"
fi
mains=$(git -C "$here/origin.git" show main:flake.lock)
kept=$(jq -n --argjson was "$mains" --argjson now "$locked" \
  '$was.nodes.mycelium.original == $now.nodes.mycelium.original')
if [ "$kept" != true ]; then
  fail "green: its lock's original isn't main's: $locked"
fi
words=$(git -C "$here/origin.git" log --format=%B -1 "$green_branch")
if [[ $words != *"to ${greened:0:8}, its upstream's newest green."* ]]; then
  fail "green: its commit doesn't say it locks the newest green: $words"
fi
outcome
counted
if [ "$count" != "12 5" ] || [ "$done_with" != '"[6,11] [] []"' ]; then
  fail "green: it didn't replace its own older draft and the one that can't land: $count $line"
fi

run "green, its one open" 0 open-already
counted
if [ "$count" != "12 5" ]; then
  fail "green, its one open: it opened or closed one: $count"
fi

# Says GitHub opened pull request NUMBER SECONDS ago.
opened_ago() {
  local now when
  now=$(date +%s)
  when=$(date -u -d "@$((now - $2))" +%Y-%m-%dT%H:%M:%SZ)
  jq --argjson number "$1" --arg when "$when" \
    'map(if .number == $number then .created = $when else . end)' "$prs" >"$prs.new"
  mv "$prs.new" "$prs"
}

# #12 was opened over two hours ago, its gate gone red most likely, and
# green stands still at its rev.
opened_ago 12 7500

run "green, its one open too long" 1 stuck
counted
said=$(jq -r '"\(.pr) \(.why)"' <<<"$line")
told=$(<"$here/told")
if [ "$count" != "12 5" ] || [ "$said" != "https://example.com/pull/12 it was opened over two hours ago" ] ||
  [[ $told != *"pull/12, open ready since"*"No other opens for mycelium"* ]]; then
  fail "green, its one open too long: it didn't say #12 is stuck, here and on stderr: $count $line $told"
fi

# Main's lock moves under #12, behind it, so #12 can't land; its branch
# is green's rev's and can't be cut again, so it's said stuck.
opened_ago 12 60
main_locks "$fixes"
head_of "$green_branch"
was_at=$at

run "green, its one open under a hand's lock" 1 stuck
counted
said=$(jq -r '"\(.pr) \(.why)"' <<<"$line")
head_of "$green_branch"
if [ "$count" != "12 5" ] || [ "$at" != "$was_at" ] ||
  [ "$said" != "https://example.com/pull/12 main's lock moved under it, so it can't land" ]; then
  fail "green, its one open under a hand's lock: it didn't say #12 is stuck, alone: $count $at $line"
fi

# Main's lock names no rev for mycelium: nothing is moved from nothing.
work=$here/main-work
rm -rf "$work"
git clone --quiet "$here/origin.git" "$work"
jq 'del(.nodes.mycelium.locked.rev)' "$work/flake.lock" >"$work/flake.lock.new"
mv "$work/flake.lock.new" "$work/flake.lock"
git -C "$work" commit --quiet --message "lock mycelium at no rev" -- flake.lock
git -C "$work" push --quiet origin HEAD:main

run "green, main's lock with no rev" 0 not-after-the-lock
counted
if [ "$count" != "12 5" ]; then
  fail "green, main's lock with no rev: it opened or closed one: $count"
fi
main_locks "$second"

# Green moves on while its own ready one, #12, is open.
git -C "$upstream" branch --quiet --force green "$past"
past_branch="lock-follows/mycelium-${past:0:8}"

opened_ago 12 6900

run "green moved, its own ready open" 0 waiting
counted
said=$(jq -r .pr <<<"$line")
if [ "$count" != "12 5" ] || [ "$said" != https://example.com/pull/12 ]; then
  fail "green moved, its own ready open: it didn't wait on #12 alone: $count $line"
fi

# #12 has stood three hours, as one whose gate went red and nobody
# closed: its commit is made again, the same but for its time.
riding=$(git -C "$here/origin.git" rev-parse "$green_branch")
riding_tree=$(git -C "$here/origin.git" rev-parse "$riding^{tree}")
riding_parent=$(git -C "$here/origin.git" rev-parse "$riding^")
riding_words=$(git -C "$here/origin.git" log --format=%B -1 "$riding")
then="@$(($(date +%s) - 10800)) +0000"
aged=$(GIT_COMMITTER_DATE=$then git -C "$here/origin.git" commit-tree "$riding_tree" \
  -p "$riding_parent" -m "$riding_words")
git -C "$here/origin.git" update-ref "refs/heads/$green_branch" "$aged"

# Its wait counts from its opening, under two hours ago, not its commit.
run "green moved, its own ready on an old commit" 0 waiting
counted
if [ "$count" != "12 5" ]; then
  fail "green moved, its own ready on an old commit: it opened or closed one: $count $line"
fi

# #12 was opened over two hours ago. Following nixpkgs too, whose
# upstream has no green ref, the run ends 1 only after nixpkgs has had
# its turn.
opened_ago 12 7500
opened=$(jq -r '.[11].created' "$prs")
nixpkgs=$here/github/NixOS/nixpkgs
git init --quiet "$nixpkgs"
git -C "$nixpkgs" commit --quiet --allow-empty --message "a nixpkgs"
git -C "$nixpkgs" branch --quiet nixos-unstable
before=$(wc -l <"$record")
ended=0
"$program" --checkout "$checkout" --repository "$here/origin.git" \
  --prefix lock-follows --record "$record" "${flags[@]}" mycelium nixpkgs \
  >"$here/said" 2>"$here/told" || ended=$?
after=$(wc -l <"$record")
lines=$(tail -n "$((after - before))" "$record" | jq -cs .)
dids=$(jq -r 'map("\(.input) \(.did)") | join(" ")' <<<"$lines")
said=$(jq -r '.[0] | "\(.pr) \(.since)"' <<<"$lines")
since=$(date -u -d "$opened" +%s)
counted
if [ "$ended" != 1 ] || [ "$dids" != "mycelium stuck nixpkgs no-green" ] ||
  [ "$said" != "https://example.com/pull/12 $since" ] || [ "$count" != "12 5" ]; then
  fail "green moved, its own ready stuck: it didn't say #12 alone is stuck, then follow nixpkgs, and end 1: ended $ended $count $lines"
fi

# A hand moves main's lock to #12's rev, so #12 can't land.
main_locks "$greened"

run "green, its own ready under a hand's lock" 0 opened
outcome
counted
head_of "$past_branch"
if [ "$count" != "13 5" ] || [ -z "$at" ] || [ "$done_with" != '"[12] [] []"' ]; then
  fail "green, its own ready under a hand's lock: it didn't replace #12 from $past_branch: $count $line"
fi

# #13 is closed by hand, green moves on, and nix writes more than the rev.
git -C "$upstream" commit --quiet --allow-empty --message "a change past that"
beyond=$(git -C "$upstream" rev-parse HEAD)
git -C "$upstream" branch --quiet --force green "$beyond"
beyond_branch="lock-follows/mycelium-${beyond:0:8}"
jq 'map(if .number == 13 then .state = "closed" | .closedBy = "hand" else . end)' \
  "$prs" >"$prs.new"
mv "$prs.new" "$prs"

# Nix leaves the lock where it was.
touch "$here/rev-stays"

run "nix didn't take the rev" 1 failed
step=$(jq -r .step <<<"$line")
counted
head_of "$beyond_branch"
told=$(<"$here/told")
if [ "$step" != "updating the lock" ] || [ "$count" != "13 4" ] || [ -n "$at" ] ||
  [[ $told != *"nix didn't take the rev"* ]]; then
  fail "nix didn't take the rev: it didn't stop before pushing, naming the step: $count $at $line $told"
fi
rm "$here/rev-stays"
touch "$here/original-moves"

run "nix moved more than the rev" 1 failed
step=$(jq -r .step <<<"$line")
counted
head_of "$beyond_branch"
if [ "$step" != "checking the lock" ] || [ "$count" != "13 4" ] || [ -n "$at" ]; then
  fail "nix moved more than the rev: it didn't stop before pushing, naming the step: $count $at $line"
fi
rm "$here/original-moves"

run "green, after nix moved more" 0 opened
counted
head_of "$beyond_branch"
if [ "$count" != "14 5" ] || [ -z "$at" ]; then
  fail "green, after nix moved more: it didn't open one from $beyond_branch: $count $line"
fi
asked=$(grep -cv '^gh pr \(list\|create\|comment\|close\) ' "$here/gh-said" || true)
if [ "$asked" != 0 ]; then
  fail "without --merge it asked gh for more than listing, opening, commenting on and closing pull requests"
fi

# Given --merge too, it is the writer of #14, its own open ready at
# green's rev, and lands it as a writer does.
flags=(--green refs/heads/green --ready --merge)
export MERGE_NET_STATE=$here/net-state
echo '{"tests": [], "subtests": []}' >"$here/needs-names"
landing=$at
pull=https://example.com/pull/14

# How many times the gate was run at HEAD, waiting its turn.
gated_at() {
  gates=0
  if [ -e "$here/offload-said" ]; then
    gates=$(grep -cxF "nix-offload there --lent-only --changed waits=1 at $1" "$here/offload-said" || true)
  fi
}

# What the run's line says of the pull request it waits on, as "PR HELD".
waits_on() {
  said=$(jq -r '"\(.pr) \(.held)"' <<<"$line")
}

# Where origin's main locks mycelium.
mains_lock() {
  mains=$(git -C "$here/origin.git" show main:flake.lock)
  rev=$(jq -r .nodes.mycelium.locked.rev <<<"$mains")
}

run "merge, no merge-net" 0 open-already
counted
waits_on
gated_at "$landing"
if [ "$count" != "14 5" ] || [ "$gates" != 0 ] ||
  [ "$said" != "$pull merge-net isn't on its PATH, so it merges nothing" ]; then
  fail "merge, no merge-net: it didn't wait on #14, saying why, with no gate run: $count $gates $line"
fi
cp "$here/merge-net" "$bin/merge-net"

# Its gate finds nowhere to run at #14's head, which fails nothing: the
# head keeps no mark, and the next run gates it again.
touch "$here/gate-away"

run "merge, its gate turned away" 0 open-already
counted
waits_on
gated_at "$landing"
if [ "$count" != "14 5" ] || [ "$gates" != 1 ] || [ -e "$here/state/gated/$landing" ] ||
  [ "$said" != "$pull its gate found nowhere to run at ${landing:0:8}, so it's tried next run" ]; then
  fail "merge, its gate turned away: it didn't wait on #14 unmarked, to try next run: $count $gates $line"
fi
rm "$here/gate-away"

# No builder answers its gate, ending 69, which judged nothing either:
# marked as failed, the head was never gated again.
touch "$here/gate-unanswered"

run "merge, no builder answered" 0 open-already
counted
waits_on
gated_at "$landing"
if [ "$count" != "14 5" ] || [ "$gates" != 2 ] || [ -e "$here/state/gated/$landing" ] ||
  [ "$said" != "$pull its gate ended 69 at ${landing:0:8}, judging nothing, so it's tried next run" ]; then
  fail "merge, no builder answered: it didn't wait on #14 unmarked, to try next run: $count $gates $line"
fi
rm "$here/gate-unanswered"

# Its gate's command isn't found, ending 127, which judged nothing, and
# which no next run cures by itself: tried again each run with no bound,
# the head was gated every quarter hour for good. It is tried four
# times, counted beside the mark, and then marked as failed, naming the
# mark to remove.
echo 127 >"$here/gate-ends"
for try in 1 2 3; do
  run "merge, its gate's command not found, try $try" 0 open-already
  counted
  waits_on
  gated_at "$landing"
  if [ "$count" != "14 5" ] || [ "$gates" != "$((2 + try))" ] || [ -e "$here/state/gated/$landing" ] ||
    [ "$said" != "$pull its gate ended 127 at ${landing:0:8}, judging nothing (try $try of 4), so it's tried next run" ]; then
    fail "merge, its gate's command not found, try $try: it didn't wait on #14 unmarked, counting the try: $count $gates $line"
  fi
done

run "merge, its gate judged nothing four times" 0 open-already
counted
waits_on
gated_at "$landing"
mark=$(cat "$here/state/gated/$landing" || true)
if [ "$count" != "14 5" ] || [ "$gates" != 6 ] || [ -e "$here/state/gated/$landing.unjudged" ] ||
  [ "$mark" != "failed its gate (ended 127, judging nothing, 4 times)" ] ||
  [ "$said" != "$pull its gate ended 127 at ${landing:0:8}, judging nothing, 4 times, and runs again once $here/state/gated/$landing is removed" ]; then
  fail "merge, its gate judged nothing four times: it didn't mark #14's head as failed, naming the mark: $count $gates $mark $line"
fi
rm -f "$here/state/gated/$landing"

# A signal ends its gate, 143, which judged nothing either: the count
# starts again, since the mark was removed, and a gate that then judges
# the head ends it. A count that isn't a number, as one cut short,
# counts none.
echo x >"$here/state/gated/$landing.unjudged"
echo 143 >"$here/gate-ends"

run "merge, a signal ended its gate" 0 open-already
counted
waits_on
gated_at "$landing"
if [ "$count" != "14 5" ] || [ "$gates" != 7 ] || [ -e "$here/state/gated/$landing" ] ||
  [ "$said" != "$pull its gate ended 143 at ${landing:0:8}, judging nothing (try 1 of 4), so it's tried next run" ]; then
  fail "merge, a signal ended its gate: it didn't wait on #14 unmarked, counting anew: $count $gates $line"
fi
rm "$here/gate-ends"

# The gates the cases from here to the one of a failing gate ask for
# are counted apart, so the counts after them read as they did.
cp "$here/offload-said" "$here/offload-said.before"
rm -f "$here/state/gated/$landing".unjudged*

# Each other code nix-offload ends with for a run that judged nothing is
# counted as one: asked wrongly, 64, its configuration, 78, and a
# command that can't be run, 126.
for code in 64 78 126; do
  echo "$code" >"$here/gate-ends"

  run "merge, its gate ended $code" 0 open-already
  counted
  waits_on
  if [ "$count" != "14 5" ] || [ -e "$here/state/gated/$landing" ] ||
    [ "$said" != "$pull its gate ended $code at ${landing:0:8}, judging nothing (try 1 of 4), so it's tried next run" ]; then
    fail "merge, its gate ended $code: it wasn't counted as a run that judged nothing: $count $line"
  fi
  rm -f "$here/state/gated/$landing".unjudged*
done

# Nix ends 100 where a build failed, which nix-offload passes on: a
# verdict, marked as one.
echo 100 >"$here/gate-ends"

run "merge, its gate ended as a failed build does" 0 open-already
counted
waits_on
mark=$(cat "$here/state/gated/$landing" || true)
if [ "$count" != "14 5" ] || [ "$mark" != "failed its gate (ended 100)" ] ||
  [ "$said" != "$pull its gate failed at ${landing:0:8}, ending 100" ]; then
  fail "merge, its gate ended as a failed build does: it wasn't marked as failed: $count $mark $line"
fi
rm -f "$here/state/gated/$landing"

# A run that found nowhere to run is counted no more, and leaves the
# tries counted before it as they were.
echo 127 >"$here/gate-ends"
for try in 1 2; do
  run "merge, its gate's command not found before nowhere takes it, try $try" 0 open-already
done
touch "$here/gate-away"

run "merge, nowhere takes its gate after two tries" 0 open-already
counted
waits_on
tried=$(cat "$here/state/gated/$landing.unjudged" || true)
if [ "$count" != "14 5" ] || [ "$tried" != 2 ] ||
  [ "$said" != "$pull its gate found nowhere to run at ${landing:0:8}, so it's tried next run" ]; then
  fail "merge, nowhere takes its gate after two tries: the tries before it weren't left as counted: $count $tried $line"
fi
rm -f "$here/gate-away" "$here/state/gated/$landing".unjudged*

# A count a hand or a crash left reading 08 is eight, past the bound.
# Read as a number in base eight it broke the sum that counts the try,
# and the run went on to the merge, ready having refused the head.
echo 08 >"$here/state/gated/$landing.unjudged"
echo 127 >"$here/gate-ends"
: >"$here/offload-said"

run "merge, a count written 08" 0 open-already
counted
waits_on
gated_at "$landing"
mark=$(cat "$here/state/gated/$landing" || true)
if [ "$count" != "14 5" ] || [ "$gates" != 0 ] ||
  [ "$mark" != "failed its gate (began 8 times, none judging it)" ] ||
  [ "$said" != "$pull its gate began 8 times at ${landing:0:8}, none judging it, and runs again once $here/state/gated/$landing is removed" ]; then
  fail "merge, a count written 08: it wasn't read as eight, past the bound, and its head marked as failed with no gate run: $count $gates $mark $line"
fi
rm -f "$here/state/gated/$landing" "$here/gate-ends"

# The unit's stop, or its three hours running out, ends the lander with
# its gate. Counted only once its gate had ended, such a run was counted
# by nothing, and the head was gated again each run for good, a whole
# gate each. A run is counted as it begins, so the fourth that ends so
# is the last: the fifth run begins no gate.
touch "$here/gate-killed"
for try in 1 2 3 4; do
  run "merge, its lander ended with its gate, try $try" 0 open-already
  counted
  waits_on
  gated_at "$landing"
  tried=$(cat "$here/state/gated/$landing.unjudged" || true)
  if [ "$count" != "14 5" ] || [ "$gates" != "$try" ] || [ "$tried" != "$try" ] ||
    [ -e "$here/state/gated/$landing" ] ||
    [ "$said" != "$pull its landing ended 143, saying nothing" ]; then
    fail "merge, its lander ended with its gate, try $try: the run wasn't counted as it began: $count $gates $tried $line"
  fi
done

run "merge, its lander ended with its gate four times" 0 open-already
counted
waits_on
gated_at "$landing"
mark=$(cat "$here/state/gated/$landing" || true)
if [ "$count" != "14 5" ] || [ "$gates" != 4 ] || [ -e "$here/state/gated/$landing.unjudged" ] ||
  [ "$mark" != "failed its gate (began 4 times, none judging it)" ] ||
  [ "$said" != "$pull its gate began 4 times at ${landing:0:8}, none judging it, and runs again once $here/state/gated/$landing is removed" ]; then
  fail "merge, its lander ended with its gate four times: its head wasn't marked as failed with no fifth gate: $count $gates $mark $line"
fi
rm -f "$here/state/gated/$landing" "$here/state/gated/$landing".unjudged* "$here/gate-killed"
mv "$here/offload-said.before" "$here/offload-said"

# Its gate fails at #14's head, which is marked with what failed and how
# it ended.
touch "$here/gate-fails"

run "merge, its gate fails" 0 open-already
counted
waits_on
gated_at "$landing"
mark=$(cat "$here/state/gated/$landing" || true)
if [ "$count" != "14 5" ] || [ "$gates" != 8 ] || [ "$mark" != "failed its gate (ended 1)" ] ||
  [ -e "$here/state/gated/$landing.unjudged" ] ||
  [ "$said" != "$pull its gate failed at ${landing:0:8}, ending 1" ]; then
  fail "merge, its gate fails: it didn't wait on #14, saying its gate failed and how, run once more, its count gone: $count $gates $mark $line"
fi
rm "$here/gate-fails"

run "merge, its gate failed before" 0 open-already
counted
waits_on
gated_at "$landing"
if [ "$count" != "14 5" ] || [ "$gates" != 8 ] ||
  [ "$said" != "$pull its gate (ended 1) failed at ${landing:0:8} before, and runs again once $here/state/gated/$landing is removed" ]; then
  fail "merge, its gate failed before: it didn't wait on #14, naming the mark to remove, no gate run again: $count $gates $line"
fi

# The head's mark removed, its gate runs again, and needs names subtests
# to run first, which it can't run by a name.
rm -f "$here/state/gated/$landing"
echo '{"tests": ["vm-desktop-moves-keep-their-window"], "subtests": ["vm-desktop-looks"]}' \
  >"$here/needs-names"

run "merge, needs names subtests" 0 open-already
counted
waits_on
gated_at "$landing"
mark=$(cat "$here/state/gated/$landing" || true)
if [ "$count" != "14 5" ] || [ "$gates" != 9 ] || [ "$mark" != "passed" ] ||
  [ "$said" != "$pull merge-net needs names subtests to run first at ${landing:0:8}, which a hand runs" ]; then
  fail "merge, needs names subtests: it didn't wait on #14 for a hand: $count $gates $line"
fi

# The line needs keeps for the head names no tests at all, as one cut
# short might: read as naming none, the head went on to ready unrun.
echo '{}' >"$here/needs-names"

run "merge, needs names nothing" 0 open-already
counted
waits_on
gated_at "$landing"
if [ "$count" != "14 5" ] || [ "$gates" != 9 ] ||
  [ "$said" != "$pull merge-net needs kept no line naming its tests for ${landing:0:8} in $here/net-state/needs.jsonl" ]; then
  fail "merge, needs names nothing: it didn't wait on #14, saying no line names its tests: $count $gates $line"
fi

# Needs names one VM test to run whole first, another head's line and
# one that isn't JSON end what needs kept from here on, and ready refuses
# for what no gate cures:
# its gate, passed already, isn't run again, the VM test is, and
# nothing is merged.
echo '{"tests": ["vm-desktop-moves-keep-their-window"], "subtests": []}' >"$here/needs-names"
touch "$here/needs-cut-short" "$here/ready-refuses"
: >"$here/net-said"

# How many times the VM tests needs named were run at HEAD, each as the
# check ready holds a pass of.
vm_ran_at() {
  ran=$(grep -c "^nix-offload there \. checks\.x86_64-linux\.vm-[a-z-]* waits= at $1\$" "$here/offload-said" || true)
}

run "merge, ready refuses a gated head" 0 open-already
counted
waits_on
gated_at "$landing"
vm_ran_at "$landing"
if [ "$count" != "14 5" ] || [ "$gates" != 9 ] || [ "$ran" != 1 ] ||
  [ "$said" != "$pull merge-net ready refused ${landing:0:8}: not ready: its pull request is a draft; its gate passed there before, and runs again only once $here/state/gated/$landing is removed" ]; then
  fail "merge, ready refuses a gated head: it didn't run the VM test and wait on #14 unmerged, no gate run again: $count $gates $ran $line"
fi

# The next run asks needs and ready again, as a newer merge-net would
# need, and still gates nothing.
run "merge, ready still refuses" 0 open-already
counted
gated_at "$landing"
asked=$(grep -c "^merge-net needs " "$here/net-said" || true)
if [ "$count" != "14 5" ] || [ "$gates" != 9 ] || [ "$asked" != 2 ]; then
  fail "merge, ready still refuses: it didn't ask needs again with no gate run: $count $gates $asked $line"
fi
rm "$here/ready-refuses"

# A fault of nix-offload's own ends the VM test, 70, which judged
# nothing, though marked as the test's failure: the gate's pass stays
# marked, and the next run tries the test again. Its earlier pass is
# taken away, so ready waits on it.
named=vm-desktop-moves-keep-their-window
rm -r "$here/vm-ran"
echo 70 >"$here/vm-ends"

run "merge, a VM test that judged nothing" 0 open-already
counted
waits_on
gated_at "$landing"
mark=$(cat "$here/state/gated/$landing" || true)
if [ "$count" != "14 5" ] || [ "$gates" != 9 ] || [ "$mark" != "passed" ] ||
  [ "$said" != "$pull $named ended 70 at ${landing:0:8}, judging nothing (try 1 of 4), so it's tried next run" ]; then
  fail "merge, a VM test that judged nothing: it didn't wait on #14, its gate's pass kept, to try the test next run: $count $gates $mark $line"
fi

# The VM test fails: the head is marked with the test and how it ended,
# and nothing runs there again until the mark is removed.
echo 1 >"$here/vm-ends"

run "merge, a VM test fails" 0 open-already
counted
waits_on
mark=$(cat "$here/state/gated/$landing" || true)
counts=$(find "$here/state/gated" -name "$landing.unjudged*" | wc -l)
if [ "$count" != "14 5" ] || [ "$mark" != "failed $named (ended 1)" ] || [ "$counts" != 0 ] ||
  [ "$said" != "$pull $named failed at ${landing:0:8}, ending 1" ]; then
  fail "merge, a VM test fails: it didn't mark #14's head with the test that failed and how, its count gone: $count $mark $counts $line"
fi
vm_ran_at "$landing"
before=$ran

run "merge, a VM test failed before" 0 open-already
counted
waits_on
gated_at "$landing"
vm_ran_at "$landing"
if [ "$count" != "14 5" ] || [ "$gates" != 9 ] || [ "$ran" != "$before" ] ||
  [ "$said" != "$pull $named (ended 1) failed at ${landing:0:8} before, and runs again once $here/state/gated/$landing is removed" ]; then
  fail "merge, a VM test failed before: it ran the gate or the test again, or didn't name the mark: $count $gates $ran $line"
fi
rm "$here/vm-ends"

# Each VM test's runs that judged nothing are counted apart, and its
# pass ends its count. Counted as one, a first test whose command wasn't
# found three times and then passed left a second, a fault of
# nix-offload's ending it once, marked as having judged nothing four
# times. What these cases ask for is counted apart, as above.
cp "$here/offload-said" "$here/offload-said.before"
cp "$here/needs-names" "$here/needs-names.before"
other=vm-desktop-looks-whole
echo passed >"$here/state/gated/$landing"
echo "{\"tests\": [\"$named\", \"$other\"], \"subtests\": []}" >"$here/needs-names"
echo 127 >"$here/vm-ends-$named"
for try in 1 2 3; do
  run "merge, a first VM test judged nothing, try $try" 0 open-already
  counted
  waits_on
  if [ "$count" != "14 5" ] ||
    [ "$said" != "$pull $named ended 127 at ${landing:0:8}, judging nothing (try $try of 4), so it's tried next run" ]; then
    fail "merge, a first VM test judged nothing, try $try: its try wasn't counted: $count $line"
  fi
done

# One that found nowhere to run is counted no more, and leaves its
# three tries as counted.
echo 75 >"$here/vm-ends-$named"

run "merge, nowhere takes a VM test after three tries" 0 open-already
counted
waits_on
tried=$(cat "$here/state/gated/$landing.unjudged.$named" || true)
if [ "$count" != "14 5" ] || [ "$tried" != 3 ] ||
  [ "$said" != "$pull $named found nowhere to run at ${landing:0:8}, so it's tried next run" ]; then
  fail "merge, nowhere takes a VM test after three tries: its tries before weren't left as counted: $count $tried $line"
fi
rm "$here/vm-ends-$named"
echo 70 >"$here/vm-ends-$other"

run "merge, a second VM test judged nothing once" 0 open-already
counted
waits_on
mark=$(cat "$here/state/gated/$landing" || true)
if [ "$count" != "14 5" ] || [ "$mark" != "passed" ] ||
  [ -e "$here/state/gated/$landing.unjudged.$named" ] ||
  [ "$said" != "$pull $other ended 70 at ${landing:0:8}, judging nothing (try 1 of 4), so it's tried next run" ]; then
  fail "merge, a second VM test judged nothing once: the first's tries were counted as its own, or the first's pass left its count: $count $mark $line"
fi

# The fourth of its own marks the head with the test, over the gate's
# pass, and leaves no count behind.
for try in 2 3; do
  run "merge, a second VM test judged nothing, try $try" 0 open-already
  counted
  waits_on
  if [ "$count" != "14 5" ] ||
    [ "$said" != "$pull $other ended 70 at ${landing:0:8}, judging nothing (try $try of 4), so it's tried next run" ]; then
    fail "merge, a second VM test judged nothing, try $try: its try wasn't counted: $count $line"
  fi
done

run "merge, a VM test judged nothing four times" 0 open-already
counted
waits_on
mark=$(cat "$here/state/gated/$landing" || true)
counts=$(find "$here/state/gated" -name "$landing.unjudged*" | wc -l)
if [ "$count" != "14 5" ] || [ "$counts" != 0 ] ||
  [ "$mark" != "failed $other (ended 70, judging nothing, 4 times)" ] ||
  [ "$said" != "$pull $other ended 70 at ${landing:0:8}, judging nothing, 4 times, and runs again once $here/state/gated/$landing is removed" ]; then
  fail "merge, a VM test judged nothing four times: its head wasn't marked with the test, its counts gone: $count $counts $mark $line"
fi
rm -r "$here/vm-ends-$other" "$here/vm-ran"
mv "$here/offload-said.before" "$here/offload-said"
mv "$here/needs-names.before" "$here/needs-names"

# A mark with no words is one an older lock-follows wrote as its gate
# began. It says nothing of how that gate ended, so the gate runs, and
# its pass is marked; ready, refusing, is told of no earlier pass.
: >"$here/state/gated/$landing"
touch "$here/ready-refuses"

run "merge, a mark from before" 0 open-already
counted
waits_on
gated_at "$landing"
mark=$(cat "$here/state/gated/$landing" || true)
if [ "$count" != "14 5" ] || [ "$gates" != 10 ] || [ "$mark" != "passed" ] ||
  [ "$said" != "$pull merge-net ready refused ${landing:0:8}: not ready: its pull request is a draft" ]; then
  fail "merge, a mark from before: it didn't gate #14's head again and mark its pass: $count $gates $mark $line"
fi
rm "$here/ready-refuses"

# Needs names two VM tests to run whole first: each runs, though the
# first reads its stdin through, on #14's branch at its head, ready is
# asked again, and #14 is merged there, its gate run no more.
echo '{"tests": ["vm-desktop-moves-keep-their-window", "vm-desktop-looks-whole"], "subtests": []}' \
  >"$here/needs-names"
: >"$here/net-said"
: >"$here/offload-said"

run "merge, its gate passes" 0 merged
counted
said=$(jq -r '"\(.pr) \(.head) \(.from) \(.to)"' <<<"$line")
person=$(jq -r .person <<<"$line")
told=$(<"$here/told")
mains_lock
asked=$(<"$here/net-said")
wanted="merge-net ready $landing on $beyond_branch at $landing
merge-net needs on $beyond_branch at $landing
merge-net ready $landing on $beyond_branch at $landing"
vm_ran_at "$landing"
gated_at "$landing"
words="Moves mycelium from $greened to $beyond, merged by lock-follows, its writer. For the person: $person."
merges=$(grep -cxF "gh pr merge $pull --merge --match-head-commit $landing --body $words" "$here/gh-said" || true)
if [ "$count" != "14 4" ] || [ "$said" != "$pull $landing $greened $beyond" ] || [ "$rev" != "$beyond" ] ||
  [ "$asked" != "$wanted" ] || [ "$ran" != 2 ] || [ "$gates" != 0 ] || [ "$merges" != 1 ]; then
  fail "merge, its gate passes: it didn't run each VM test, ask ready again and merge #14 at its head, gated once: $count $rev $ran $gates $merges $line $asked"
fi
if [ "$person" != "mycelium ${greened:0:8}..${beyond:0:8} is in the lock; what it brings is listed in $pull" ] ||
  [[ $told != *"lock-follows merged $pull: mycelium $greened..$beyond"* ]]; then
  fail "merge, its gate passes: it didn't say the merge, both revs and a line for the person: $line $told"
fi

run "merged, up to date" 0 up-to-date
counted
if [ "$count" != "14 4" ]; then
  fail "merged, up to date: it opened or closed one: $count"
fi

# Green moves on, and the one opened says who merges it.
echo '{"tests": [], "subtests": []}' >"$here/needs-names"
git -C "$upstream" commit --quiet --allow-empty --message "a further change"
further=$(git -C "$upstream" rev-parse HEAD)
git -C "$upstream" branch --quiet --force green "$further"
further_branch="lock-follows/mycelium-${further:0:8}"

run "merge, a newer green" 0 opened
counted
body=$(jq -r '.[14].body // ""' "$prs")
if [ "$count" != "15 5" ] || [[ $body != *"which gates it and merges it itself once"* ]]; then
  fail "merge, a newer green: it didn't open one saying it merges it itself: $count $body"
fi

# Green moves on again while #15 is open ready: rather than wait on it,
# it gates it and lands it.
git -C "$upstream" commit --quiet --allow-empty --message "the furthest change"
furthest=$(git -C "$upstream" rev-parse HEAD)
git -C "$upstream" branch --quiet --force green "$furthest"
head_of "$further_branch"
landing=$at

run "merge, green moved on" 0 merged
counted
said=$(jq -r '"\(.pr) \(.head)"' <<<"$line")
mains_lock
gated_at "$landing"
if [ "$count" != "15 4" ] || [ "$said" != "https://example.com/pull/15 $landing" ] ||
  [ "$rev" != "$further" ] || [ "$gates" != 1 ]; then
  fail "merge, green moved on: it didn't gate and merge #15, the one it waited on: $count $rev $gates $line"
fi

run "merge, the newest green" 0 opened
counted
head_of "lock-follows/mycelium-${furthest:0:8}"
landing=$at
if [ "$count" != "16 5" ] || [ -z "$at" ]; then
  fail "merge, the newest green: it didn't open one for green's rev: $count $line"
fi

# Without --merge it lands nothing of its own, and asks merge-net nothing.
flags=(--green refs/heads/green --ready)
asked=$(wc -l <"$here/net-said")

run "no merge asked" 0 open-already
counted
waits_on
after=$(wc -l <"$here/net-said")
if [ "$count" != "16 5" ] || [ "$after" != "$asked" ] || [ "$said" != "https://example.com/pull/16 null" ]; then
  fail "no merge asked: it didn't leave #16 open, asking merge-net nothing: $count $line"
fi
flags=(--green refs/heads/green --ready --merge)

# GitHub refuses the merge once: it's said, and the next run merges with
# no gate run again, as ready passes at that head.
touch "$here/merge-fails"

run "merge, refused" 0 open-already
counted
waits_on
if [ "$count" != "16 5" ] ||
  [ "$said" != "https://example.com/pull/16 merge-net ready passed at ${landing:0:8}, and the merge was refused" ]; then
  fail "merge, refused: it didn't wait on #16, saying the merge was refused: $count $line"
fi

# Its clone is left off #16's branch, as a run that failed midway
# leaves it: ready is asked on the branch all the same.
git -C "$checkout" checkout --quiet --detach origin/main

run "merge, after a refusal" 0 merged
counted
mains_lock
gated_at "$landing"
asked=$(tail -n 1 "$here/net-said")
if [ "$count" != "16 4" ] || [ "$rev" != "$furthest" ] || [ "$gates" != 1 ] ||
  [ "$asked" != "merge-net ready $landing on lock-follows/mycelium-${furthest:0:8} at $landing" ]; then
  fail "merge, after a refusal: it didn't merge #16 on its branch with no gate run again: $count $rev $gates $line $asked"
fi

# Opens a ready pull request from origin's BRANCH, as a hand would.
hand_opens() {
  local number created
  number=$(($(jq length "$prs") + 1))
  created=$(date -u +%Y-%m-%dT%H:%M:%SZ)
  jq --argjson number "$number" --arg head "$1" --arg created "$created" \
    '. + [{number: $number, headRefName: $head, title: "by hand", body: "", draft: false,
      state: "open", created: $created, url: "https://example.com/pull/\($number)"}]' \
    "$prs" >"$prs.new"
  mv "$prs.new" "$prs"
}

# Pushes to origin's BRANCH, over what it holds, a commit with the
# tool's own words locking mycelium at REV, its node changed by FILTER too.
hand_locks() {
  local work=$here/hand-work from
  rm -rf "$work"
  git clone --quiet "$here/origin.git" "$work"
  from=$(jq -r .nodes.mycelium.locked.rev "$work/flake.lock")
  jq --arg rev "$2" ".nodes.mycelium.locked.rev = \$rev | $3" "$work/flake.lock" >"$work/flake.lock.new"
  mv "$work/flake.lock.new" "$work/flake.lock"
  git -C "$work" commit --quiet --message "build(mycelium): lock mycelium ${2:0:8}

Moves mycelium from ${from:0:8} to ${2:0:8}, its upstream's newest green." -- flake.lock
  git -C "$work" push --quiet --force origin "HEAD:refs/heads/$1"
}

# Green moves on, and a branch of the tool's name for its rev holds the
# tool's own words on a lock that writes a revCount too, as nix does
# for an input git fetched: it reads as the tool's commit, and moves
# more than was passed to merge unread, so it's waited on, unmerged.
git -C "$upstream" commit --quiet --allow-empty --message "a change by hand"
handed=$(git -C "$upstream" rev-parse HEAD)
git -C "$upstream" commit --quiet --allow-empty --message "a change past the proved"
unproved=$(git -C "$upstream" rev-parse HEAD)
git -C "$upstream" commit --quiet --allow-empty --message "a proved change"
proved=$(git -C "$upstream" rev-parse HEAD)
git -C "$upstream" branch --quiet --force green "$handed"
handed_branch="lock-follows/mycelium-${handed:0:8}"
hand_locks "$handed_branch" "$handed" '.nodes.mycelium.locked.revCount = 7'
hand_opens "$handed_branch"
asked=$(wc -l <"$here/net-said")

run "merge, a lock that moves more" 0 open-already
counted
waits_on
after=$(wc -l <"$here/net-said")
if [ "$count" != "17 5" ] || [ "$after" != "$asked" ] ||
  [ "$said" != "https://example.com/pull/17 its lock moves more of mycelium than its rev, narHash and lastModified" ]; then
  fail "merge, a lock that moves more: it didn't wait on #17 unmerged, asking merge-net nothing: $count $line"
fi

# The same branch moving the node's repo is no commit of the tool's: it
# is open already, and nothing of it is read, gated or merged.
hand_locks "$handed_branch" "$handed" '.nodes.mycelium.locked.repo = "another"'

run "merge, a node not its own" 0 open-already
counted
waits_on
after=$(wc -l <"$here/net-said")
if [ "$count" != "17 5" ] || [ "$after" != "$asked" ] || [ "$said" != "https://example.com/pull/17 null" ]; then
  fail "merge, a node not its own: it didn't leave #17 alone, asking merge-net nothing: $count $line"
fi
jq 'map(if .number == 17 then .state = "closed" | .closedBy = "hand" else . end)' \
  "$prs" >"$prs.new"
mv "$prs.new" "$prs"

# Green names the newest, and its ready one opens; then the ref it
# follows is moved back behind that rev, as one that names what was
# proved may be: the one open is past it, so it's waited on, unmerged.
git -C "$upstream" branch --quiet --force green "$proved"

run "merge, green at the newest" 0 opened
counted
if [ "$count" != "18 5" ]; then
  fail "merge, green at the newest: it didn't open one for green's rev: $count $line"
fi
git -C "$upstream" branch --quiet --force green "$unproved"
asked=$(wc -l <"$here/net-said")

run "merge, a rev past the line" 0 waiting
counted
waits_on
after=$(wc -l <"$here/net-said")
if [ "$count" != "18 5" ] || [ "$after" != "$asked" ] ||
  [ "$said" != "https://example.com/pull/18 its rev, ${proved:0:8}, isn't on the line mycelium is released by up to ${unproved:0:8}" ]; then
  fail "merge, a rev past the line: it didn't wait on #18 unmerged, asking merge-net nothing: $count $line"
fi

# It merges no draft, so --merge without --ready is asked wrongly.
before=$(wc -l <"$record")
ended=0
"$program" --checkout "$checkout" --repository "$here/origin.git" \
  --prefix lock-follows --record "$record" --merge mycelium >"$here/said" 2>"$here/told" || ended=$?
after=$(wc -l <"$record")
told=$(<"$here/told")
if [ "$ended" != 64 ] || [ "$after" != "$before" ] || [[ $told != *"--merge only with --ready"* ]]; then
  fail "merge without ready: it wasn't refused as asked wrongly, with no line: ended $ended $told"
fi
flags=()

asked=$(grep -cv '^gh pr \(list\|create\|comment\|close\|merge\) ' "$here/gh-said" || true)
if [ "$asked" != 0 ]; then
  fail "it asked gh for more than listing, opening, commenting on, closing and merging pull requests"
fi

if [ "$failures" != 0 ]; then
  echo "$failures failed" >&2
  exit 1
fi
echo "every case held"
