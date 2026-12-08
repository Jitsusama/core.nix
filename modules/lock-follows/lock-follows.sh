# shellcheck shell=bash
# Follows each flake input named to its upstream's newest commit, through
# a pull request on the repository whose lock holds it, so a change
# merged upstream reaches the lock without waiting on a hand bump. It reads
# the rev origin's main locks the input at, and upstream's newest with git
# ls-remote, from the source flake.lock says the input came from. When they
# differ and no pull request has the branch for that rev, it cuts
# PREFIX/INPUT-REV8 from origin's main, runs `nix flake update INPUT`, and
# commits the lock alone, as the account's git config signs. It pushes that
# branch, never main, and opens a draft (or, given --ready, one ready, as
# below) whose body lists upstream's merges
# between the two revs, each subject in a code span, so no closing word in
# one closes anything. A newer rev opens a new pull request and replaces
# each older draft whose branch still holds the tool's own commit, exactly
# as the tool would write it: the new one names it, and it is commented
# on, closed, and its branch deleted. An older marked ready, or one whose
# branch someone pushed or amended anything onto, is left open, its
# branch kept. A rev whose branch a closed pull request names was
# declined, and isn't opened again, whether its branch stands or was
# deleted. A branch standing with no pull request is opened on when it
# holds the tool's own commit, an earlier run having failed before
# opening it, and is left as taken when it holds anything else. It never
# pushes over a branch, and merges only given --merge, as below.
#
# Given --green REF, a branch's full ref, it follows the commit upstream's
# REF names rather than its newest: a branch its owner moves forward to
# each main whose checks all passed. That commit is locked only while it's
# on the first-parent line of the branch flake.lock follows, and after
# what main locks; one main's lock can't be found behind is never locked,
# so the lock moves neither back nor sideways. It is locked by `nix flake
# lock --override-input`, and the new lock must differ from main's only in
# that input's rev and what nix reads from it, as the tool's own commit
# must, or the run ends before it pushes. Given --ready, its pull request
# opens ready rather than as a draft, for whoever lands it with no person
# reading it. While one of its own for the input is open ready, of any
# rev, it opens no other and says it waits: that one is its lander's
# until it merges or is closed, as replacing it would throw away the
# gate run on it. One moving the lock from a rev other than main's now can't
# land: an older rev's is replaced as its own drafts are, and the one
# for green's own rev, whose branch can't be cut again, is said stuck.
# One GitHub says it opened over two hours ago, of green's rev or an
# older, is said stuck too. A stuck one says so on stderr as well, with
# what ends it, and fails the run once every input has had its turn.
# Each body says the move on a line of its own, INPUT: FROM..TO, both
# in full.
#
# Given --merge beside --ready, it is its own pull request's writer, and
# lands it as a writer does: a merge train landed these until 7 December,
# and with none, one opened ready stood until a hand merged it. Each run
# that finds one of its own open ready, on the tool's own commit and
# moving the lock from the rev main locks, hands it to lock-follows-lands
# (lands.sh), which merges it through GitHub, at that head alone, once
# `merge-net ready` passes there, after the gate it runs once for a head
# ready refuses; a head is marked with how its gate ended (gated/HEAD
# beside the record), and one that failed, or judged nothing four times
# over, each run counted as it began, runs again once its mark is
# removed. It lands one only while its lock moves the input's rev,
# narHash and lastModified and nothing else, to a rev on the line the
# input's owner releases by: the green ref's commit or one behind it on
# the first-parent line of the branch followed, given --green, and that
# branch's first-parent line without. A merge is said in the run's line,
# with the two revs and a line for the person, on stderr, and in the
# merge's own words; what kept it from merging is said in the line as
# `held`, and the two hours a stuck one is given count as before. It
# merges nothing else: not a draft, not another's branch, not one whose
# commit someone amended.
#
# Each input's run adds one JSON line to the record, and prints it: when,
# the input, the rev locked, upstream's, and what it did. A failure writes
# its line too, naming the step it failed at, and ends the run, so the
# inputs after it wait for the next.
#
# The pull request command and nix are the account's, from the PATH, and
# git reads the account's config, so its commits are signed and its pull
# requests opened as the account's own are. Its help takes the shape
# every command of ours does (docs/commands.md), by hand.

case ${1:-} in
-h | --help)
  cat <<'EOF'
lock-follows  flake inputs moved to upstream's newest by PR

EXAMPLES
  lock-follows --checkout ~/.local/state/lock-follows/core \
      --repository https://github.com/Jitsusama/core.nix \
      --prefix lock-follows \
      --record ~/.local/state/lock-follows/runs.jsonl \
      mycelium
      open a draft PR locking mycelium at its upstream's
      newest, unless main locks it there or one is open

FLAGS
  --checkout DIR     the clone it works in, made if missing
  --repository URL   where the clone comes from
  --prefix WORD      the start of each branch it pushes
  --record FILE      where each run's JSON line is added
  --pr COMMAND       the command PRs are listed, opened,
                     commented on and closed with, taking
                     gh's words (gh)
  --green REF        follow the commit the branch REF
                     names upstream, while it's on the
                     followed branch's first-parent line
                     and after main's lock
  --ready            open each PR ready, not a draft, and
                     none while one of its own is open
                     ready
  --merge            with --ready, gate and merge its own
                     open ready PR once merge-net ready
                     passes at its head

EXIT
  0   each input locked at upstream's newest, a PR open,
      its rev declined, or its branch taken by others;
      with --green, also REF missing, off the followed
      branch's line, or not after main's lock; with
      --ready, also one of its own open ready, opened
      under two hours ago; with --merge, also that one
      merged
  1   a step failed, named in its line; the lock nix
      wrote moved more than the input's rev, or not
      to it; or one of its own open ready was opened
      over two hours ago, or moves the lock from a rev
      main no longer locks and can't be replaced
  64  asked wrongly
  75  origin, its PRs or upstream couldn't be read, or
      upstream moved; tried next run
  78  an input can't be followed: it isn't in origin's
      flake.lock, comes from neither GitHub nor git, or
      upstream has no such branch
EOF
  exit 0
  ;;
*) ;;
esac

set -euo pipefail

asked_wrongly() {
  echo "✕ lock-follows $1" >&2
  echo "  try  lock-follows --help" >&2
  exit 64
}

checkout=''
repository=''
prefix=''
record=''
pr=gh
green=''
ready=false
merge=false
while [ "$#" -gt 0 ]; do
  case $1 in
  --checkout | --repository | --prefix | --record | --pr | --green)
    [ "$#" -ge 2 ] || asked_wrongly "needs a value after $1"
    case $1 in
    --checkout) checkout=$2 ;;
    --repository) repository=$2 ;;
    --prefix) prefix=$2 ;;
    --record) record=$2 ;;
    --green) green=$2 ;;
    *) pr=$2 ;;
    esac
    shift 2
    ;;
  --ready)
    ready=true
    shift
    ;;
  --merge)
    merge=true
    shift
    ;;
  --)
    shift
    break
    ;;
  -*) asked_wrongly "takes no flag $1" ;;
  *) break ;;
  esac
done
[ -n "$checkout" ] || asked_wrongly "needs --checkout"
[ -n "$repository" ] || asked_wrongly "needs --repository"
[ -n "$prefix" ] || asked_wrongly "needs --prefix"
[ -n "$record" ] || asked_wrongly "needs --record"
[ "$#" -gt 0 ] || asked_wrongly "needs an input to follow"
if [ "$merge" = true ] && [ "$ready" = false ]; then
  asked_wrongly "takes --merge only with --ready, as it merges no draft"
fi
case $green in
'' | refs/heads/?*) ;;
*) asked_wrongly "takes a branch's full ref after --green, as refs/heads/green" ;;
esac
# What the lock commit says the rev is: upstream's newest, or the newest
# its green ref names.
newest=newest
if [ -n "$green" ]; then
  newest='newest green'
fi

# Adds the input's line to the record and prints it: what it did, and an
# object of anything more to say.
said() {
  local when line
  when=$(date -u +%Y-%m-%dT%H:%M:%SZ)
  line=$(jq -cn --arg when "$when" --arg input "$input" --arg locked "$locked" \
    --arg upstream "$upstream" --arg did "$1" --argjson more "$2" \
    '{when: $when, input: $input,
      locked: (if $locked == "" then null else $locked end),
      upstream: (if $upstream == "" then null else $upstream end),
      did: $did} + $more')
  echo "$line" >>"$record"
  echo "$line"
  written=1
}

# A run ending on a failure writes the input's line, naming the step it
# failed at, and ends with a code from the table: a git or gh failure's
# own code means nothing to a reader of this one.
ended() {
  local status=$? where
  rm -f -- "$body"
  if [ "$status" = 0 ]; then
    return
  fi
  if [ "$written" = 0 ] && [ -n "$input" ]; then
    where=$(jq -cn --arg step "$step" '{step: $step}')
    said failed "$where"
  fi
  case $status in
  64 | 75 | 78) exit "$status" ;;
  *) exit 1 ;;
  esac
}

# The epoch GitHub's time OPENED names, or 0 for one it didn't give or
# date can't read, so an unknown wait counts as a long one.
opened_at() {
  if [[ $1 =~ ^[0-9]{4}-[0-9]{2}-[0-9]{2}T ]] && date -u -d "$1" +%s 2>/dev/null; then
    return
  fi
  echo 0
}

# Says true when a pull request opened at OPENED, an epoch, has waited
# over two hours, and false when not. One opened over five minutes ahead of this clock counts as
# over, as a clock run ahead could otherwise keep it waiting for ever.
# Its wait counts from its opening, not from its commit, which a run that
# failed to open it may have pushed hours before; one opened as a draft
# and marked ready later counts from its opening too.
waited_long() {
  local now
  now=$(date +%s)
  if ((now - $1 > 7200 || $1 - now > 300)); then
    echo true
  else
    echo false
  fi
}

# Says PR, one of its own open ready since SINCE, an epoch, is stuck for
# WHY, on stderr as well with what ends it, and marks the run to end 1
# once every input has had its turn.
stuck_on() {
  local more when
  more=$(jq -cn --arg pr "$1" --argjson since "$2" --arg why "$3" --arg held "$held" \
    '{pr: $pr, since: $since, why: $why} + (if $held == "" then {} else {held: $held} end)')
  said stuck "$more"
  when=$(date -u -d "@$2" +%Y-%m-%dT%H:%M:%SZ)
  echo "✕ lock-follows: $1, open ready since $when, is stuck: $3." >&2
  echo "  No other opens for $input until it lands or is closed; closing it declines its rev." >&2
  stuck=1
}

# The message of the tool's lock commit moving INPUT from FROM to REV,
# each said by its first eight hex digits, REV upstream's NEWEST: newest,
# or newest green.
message() {
  printf 'build(%s): lock %s %s\n\nMoves %s from %s to %s, its upstream'"'"'s %s.\n' \
    "$1" "$1" "${3:0:8}" "$1" "${2:0:8}" "${3:0:8}" "$4"
}

# Says true when the lock NOW is the lock WAS with only NODE's moved, to
# a rev starting REV: nix moves the rev and what it reads from it, and
# nothing else, its original among them. Anything else, false. What it
# reads from the rev is its narHash, lastModified and revCount, or, given
# KEYS, a JSON list, only those named there beside the rev.
moved_only() {
  local keys=${5:-'["narHash", "lastModified", "revCount"]'}
  printf '%s\n%s\n' "$1" "$2" | jq -s --arg node "$3" --arg rev "$4" --argjson keys "$keys" '
    .[0] as $was | .[1] as $now
    | ($now.nodes[$node].locked // {}) as $locked
    | ($locked.rev // "" | strings) as $moved
    | ($moved | test("^[0-9a-f]{40}$")) and ($moved | startswith($rev))
      and ($was | .nodes[$node].locked += ($locked | with_entries(select(.key
        | IN("rev", $keys[]))))) == $now'
}

# Whether origin's BRANCH holds the tool's own lock commit for INPUT at
# the rev starting REV, printing its head when it does and nothing when
# it holds anything else, and failing when origin can't be read. What
# the tool would have written is rebuilt from the commit's parent, as
# main may have moved on since: one commit, on one of main's, its tree
# the parent's but for flake.lock, that lock the parent's with only
# INPUT's node moved to a rev starting REV, as the branch's name and
# subject say, and its message the tool's two lines, from a run with
# --green or without. Anything else is
# someone's work, an amend of the lock, the tree or the message too, and
# is never closed, deleted or pushed over.
ours() {
  local branch=$1 input=$2 rev=$3
  local theirs parents changed was now node from words plain as_green moved
  git fetch --quiet origin "refs/heads/$branch" || return 75
  theirs=$(git rev-parse FETCH_HEAD) || return 75
  parents=$(git show --no-patch --format=%P "$theirs") || return 0
  if ! [[ $parents =~ ^[0-9a-f]+$ ]] ||
    ! git merge-base --is-ancestor "$parents" origin/main; then
    return 0
  fi
  changed=$(git diff --name-only "$parents" "$theirs") || return 0
  [ "$changed" = flake.lock ] || return 0
  was=$(git show "$parents:flake.lock") || return 0
  now=$(git show "$theirs:flake.lock") || return 0
  node=$(jq -r --arg input "$input" '.nodes[.root].inputs[$input] // empty | strings' <<<"$was") ||
    return 0
  [ -n "$node" ] || return 0
  from=$(jq -r --arg node "$node" '.nodes[$node].locked.rev // empty' <<<"$was") || return 0
  # A lock jq can't read leaves moved empty, which isn't true either.
  moved=$(moved_only "$was" "$now" "$node" "$rev")
  [ "$moved" = true ] || return 0
  words=$(git show --no-patch --format=%B "$theirs") || return 0
  plain=$(message "$input" "$from" "$rev" newest)
  as_green=$(message "$input" "$from" "$rev" 'newest green')
  if [ "$words" = "$plain" ] || [ "$words" = "$as_green" ]; then
    echo "$theirs"
  fi
}

# Lands its own open ready pull request URL, whose BRANCH holds the
# tool's own commit HEAD, given --merge, through lock-follows-lands
# (lands.sh), which merges it once merge-net's ready passes at that
# head. Two things are read of the commit first, and either keeps it
# from merging. Its lock moves the input's rev, narHash and lastModified
# alone: a revCount, which nix writes for an input git fetched, is more
# than was passed to merge unread. And its rev is on the line the
# input's owner releases by, at or behind what this run follows: the
# rev itself, or one before it on its first-parent line, so a rev above
# green, or off the branch, that an earlier run opened isn't merged.
# Says in landed whether it merged, having written the run's line where
# it did, and in held what kept it where something did; without --merge
# it does nothing, held empty.
land() {
  local url=$1 head=$2 ended=0 merged below above to only line person words
  landed=false
  held=''
  if [ "$merge" != true ]; then
    return 0
  fi
  below=$(git show "$head^:flake.lock")
  above=$(git show "$head:flake.lock")
  to=$(jq -r --arg node "$node" '.nodes[$node].locked.rev // empty' <<<"$above")
  only=$(moved_only "$below" "$above" "$node" "$to" '["narHash", "lastModified"]')
  if [ "$only" != true ]; then
    held="its lock moves more of $input than its rev, narHash and lastModified"
    return 0
  fi
  if [ "$to" != "$upstream" ]; then
    # A line git can't list here is one the rev isn't known to be on.
    line=$(git rev-list --first-parent "$upstream" 2>/dev/null) || line=''
    if ! grep -qxF -- "$to" <<<"$line"; then
      held="its rev, ${to:0:8}, isn't on the line $input is released by up to ${upstream:0:8}"
      return 0
    fi
  fi
  person="$input ${locked:0:8}..${to:0:8} is in the lock; what it brings is listed in $url"
  words="Moves $input from $locked to $to, merged by lock-follows, its writer. For the person: $person."
  held=$(lock-follows-lands "$pr" "$record_folder/gated" "$url" "$head" "$3" "$words") || ended=$?
  if [ "$ended" = 0 ]; then
    held=''
    landed=true
    merged=$(jq -cn --arg pr "$url" --arg head "$head" --arg from "$locked" --arg to "$to" \
      --arg person "$person" '{pr: $pr, head: $head, from: $from, to: $to, person: $person}')
    said merged "$merged"
    echo "lock-follows merged $url: $input $locked..$to" >&2
  elif [ -z "$held" ]; then
    held="its landing ended $ended, saying nothing"
  fi
}

# The line of one of its own waited on, URL, with what held it from
# merging where something did.
waited_on() {
  jq -cn --arg pr "$1" --arg held "$held" \
    '{pr: $pr} + (if $held == "" then {} else {held: $held} end)'
}

# Appends NUMBER to the JSON list LIST names.
listed_with() {
  local -n list=$1
  list=$(jq -c --argjson number "$2" '. + [$number]' <<<"$list")
}

record_folder=$(dirname -- "$record")
mkdir -p -- "$record_folder"
body=$(mktemp)
input=''
locked=''
upstream=''
step=''
held=''
landed=false
written=0
stuck=0
trap ended EXIT

for input in "$@"; do
  locked=''
  upstream=''
  held=''
  written=0

  step='cloning the repository'
  if [ ! -d "$checkout/.git" ]; then
    git clone --quiet -- "$repository" "$checkout" || exit 75
  fi
  cd -- "$checkout"
  step='fetching origin'
  git fetch --quiet origin main || exit 75

  step='reading the lock'
  lock=$(git show origin/main:flake.lock)
  node=$(jq -r --arg input "$input" '.nodes[.root].inputs[$input] // empty | strings' <<<"$lock")
  if [ -z "$node" ]; then
    echo "✕ lock-follows can't follow $input: origin's flake.lock has no input so named" >&2
    exit 78
  fi
  locked=$(jq -r --arg node "$node" '.nodes[$node].locked.rev // empty' <<<"$lock")
  # Where the input came from and which of its branches, as flake.lock
  # keeps them, so the rev is the one `nix flake update` would lock.
  source=$(jq -r --arg node "$node" '.nodes[$node].original
    | if .type == "github" then "https://github.com/\(.owner)/\(.repo)"
      elif .type == "git" then .url
      else empty end' <<<"$lock")
  ref=$(jq -r --arg node "$node" \
    '.nodes[$node].original.ref // empty | "refs/heads/" + .' <<<"$lock")
  ref=${ref:-HEAD}
  if [ -z "$source" ]; then
    echo "✕ lock-follows can't follow $input: it comes from neither GitHub nor git" >&2
    exit 78
  fi

  step='reading upstream'
  heads=$(git ls-remote -- "$source" "$ref") || exit 75
  upstream=$(awk -v ref="$ref" '$2 == ref { print $1 }' <<<"$heads")
  if [ -z "$upstream" ]; then
    echo "✕ lock-follows can't follow $input: $source has no $ref" >&2
    exit 78
  fi

  if [ -n "$green" ]; then
    step='reading the green ref'
    heads=$(git ls-remote -- "$source" "$green") || exit 75
    greened=$(awk -v ref="$green" '$2 == ref { print $1 }' <<<"$heads")
    if [ -z "$greened" ]; then
      missing=$(jq -cn --arg green "$green" '{green: $green}')
      said no-green "$missing"
      continue
    fi
    step='fetching upstream'
    git fetch --quiet -- "$source" "+$ref:refs/lock-follows/$input" \
      "+$green:refs/lock-follows/$input-green" || exit 75
    # Its owner's word that it passed is about a main: a commit on the
    # first-parent line of the branch followed. A commit merged in from
    # the side was never one, and isn't followed.
    step='reading the branch followed'
    mains=$(git rev-list --first-parent "refs/lock-follows/$input") || exit 75
    if ! grep -qxF -- "$greened" <<<"$mains"; then
      off=$(jq -cn --arg green "$green" --arg rev "$greened" '{green: $green, rev: $rev}')
      said off-the-branch "$off"
      continue
    fi
    upstream=$greened
    # Only a move forward from main's lock is opened: green at or behind
    # it is up to date, and a lock git can't find behind green, being off
    # that line or unknown here, is left as it is, saying so, rather than
    # moved sideways.
    if [ -z "$locked" ] || ! git merge-base --is-ancestor "$locked" "$upstream"; then
      if [ -n "$locked" ] && git merge-base --is-ancestor "$upstream" "$locked"; then
        said up-to-date '{}'
      else
        apart=$(jq -cn --arg green "$green" --arg rev "$upstream" '{green: $green, rev: $rev}')
        said not-after-the-lock "$apart"
      fi
      continue
    fi
  fi

  if [ "$upstream" = "$locked" ]; then
    said up-to-date '{}'
    continue
  fi

  short=${upstream:0:8}
  branch=$prefix/$input-$short
  step='listing pull requests'
  listed=$("$pr" pr list --state open --limit 100 \
    --json number,headRefName,url,isCrossRepository,isDraft,createdAt) || exit 75
  # Only branches on this repository are the tool's: a fork's pull
  # request may carry the same branch name.
  open=$(jq -c 'map(select(.isCrossRepository | not))' <<<"$listed")
  already=$(jq -r --arg branch "$branch" \
    'map(select(.headRefName == $branch)) | first // empty
      | "\(.url) \(.isDraft) \(.createdAt // "-")"' <<<"$open")
  if [ -n "$already" ]; then
    read -r url draft opened <<<"$already"
    # One of its own open ready for this very rev is landed where it
    # can be, given --merge, and otherwise timed and checked as an
    # older one waited on is, or a red gate while green stands still,
    # or main's lock moved under it, would wait unsaid until green
    # next moved. Its branch is this rev's and can't be cut again, so one
    # that can't land is said stuck rather than replaced.
    if [ "$ready" = true ] && [ "$draft" != true ]; then
      step='reading the open pull request'
      # A failed read ends the run with ours' 75, as origin couldn't be read.
      theirs=$(ours "$branch" "$input" "$short")
      if [ -n "$theirs" ]; then
        since=$(opened_at "$opened")
        below=$(git show "$theirs^:flake.lock")
        from=$(jq -r --arg node "$node" '.nodes[$node].locked.rev // empty' <<<"$below")
        if [ "$from" != "$locked" ]; then
          stuck_on "$url" "$since" "main's lock moved under it, so it can't land"
          continue
        fi
        step='landing the open pull request'
        land "$url" "$theirs" "$branch"
        if [ "$landed" = true ]; then
          continue
        fi
        long=$(waited_long "$since")
        if [ "$long" = true ]; then
          stuck_on "$url" "$since" "it was opened over two hours ago"
          continue
        fi
      fi
    fi
    already=$(waited_on "$url")
    said open-already "$already"
    continue
  fi
  # A closed pull request naming its branch means this rev was declined,
  # by hand or merged and reverted, whether its branch stands or was
  # deleted with it, so it isn't opened again; a newer rev opens anew.
  step='listing closed pull requests'
  listed=$("$pr" pr list --state closed --head "$branch" \
    --json number,isCrossRepository) || exit 75
  declined=$(jq -r 'map(select(.isCrossRepository | not) | .number) | first // empty' <<<"$listed")
  if [ -n "$declined" ]; then
    declined=$(jq -cn --arg branch "$branch" --argjson number "$declined" \
      '{branch: $branch, number: $number}')
    said declined "$declined"
    continue
  fi
  # Its branch standing with no pull request is an earlier run's that
  # failed before opening one, when it holds the tool's own commit, and
  # is opened on rather than pushed again; holding anything else, it is
  # someone's work, and is left as taken.
  step='reading the branch'
  standing=$(git ls-remote --quiet origin "refs/heads/$branch") || exit 75
  pushed=''
  if [ -n "$standing" ]; then
    # A failed read ends the run with ours' 75, as origin couldn't be read.
    pushed=$(ours "$branch" "$input" "$upstream")
    if [ -z "$pushed" ]; then
      taken=$(jq -cn --arg branch "$branch" '{branch: $branch}')
      said taken "$taken"
      continue
    fi
  fi
  # Any other open draft for this input locks another rev, upstream's
  # newest or green's being this one. Its branch is the stem and eight
  # hex digits, so an input whose name extends this one with a dash isn't
  # caught. One marked ready is someone's word that it's to land, and is
  # left open. Given --ready, one of its own open ready is its
  # lander's, and while one is, no other opens, unless it moves the lock
  # from a rev other than main's now: main's lock moved under it, so it
  # can't land, and is replaced as a draft is. Each is replaced, or
  # waited on, only while its branch holds the tool's own commit, read
  # here, before the body names it.
  step='reading the older branches'
  olders=$(jq -r --arg stem "$prefix/$input-" --arg branch "$branch" --argjson ready "$ready" \
    '.[] | select((.isDraft or $ready)
        and (.headRefName | startswith($stem))
        and (.headRefName | ltrimstr($stem) | test("^[0-9a-f]{8}$"))
        and .headRefName != $branch)
      | "\(.number) \(.headRefName) \(.isDraft) \(.createdAt // "-") \(.url)"' <<<"$open")
  replaced=''
  riding=''
  riding_since=''
  riding_at=''
  riding_branch=''
  while read -r number older_branch draft opened url; do
    if [ -n "$number" ]; then
      theirs=$(ours "$older_branch" "$input" "${older_branch#"$prefix/$input-"}")
      if [ -z "$theirs" ]; then
        continue
      fi
      from=''
      if [ "$draft" != true ]; then
        below=$(git show "$theirs^:flake.lock")
        from=$(jq -r --arg node "$node" '.nodes[$node].locked.rev // empty' <<<"$below")
      fi
      if [ "$draft" = true ] || [ "$from" != "$locked" ]; then
        replaced+="$number $older_branch $theirs"$'\n'
      elif [ -z "$riding" ]; then
        riding=$url
        riding_since=$(opened_at "$opened")
        riding_at=$theirs
        riding_branch=$older_branch
      fi
    fi
  done <<<"$olders"
  # The one waited on is landed where it can be, given --merge. A wait
  # past two hours is one nothing is going to end: its gate went
  # red, most likely, and nobody closed it. It still opens no other, but
  # says it's stuck, and the run ends 1 once every input has had its
  # turn, so the unit fails where someone looks.
  if [ -n "$riding" ]; then
    step='landing the open pull request'
    land "$riding" "$riding_at" "$riding_branch"
    if [ "$landed" = true ]; then
      continue
    fi
    long=$(waited_long "$riding_since")
    if [ "$long" = true ]; then
      stuck_on "$riding" "$riding_since" "it was opened over two hours ago"
    else
      riding=$(waited_on "$riding")
      said waiting "$riding"
    fi
    continue
  fi

  if [ -z "$pushed" ]; then
    step='updating the lock'
    git checkout --quiet --force -B "$branch" origin/main
    if [ -n "$green" ]; then
      pinned=$(jq -r --arg node "$node" --arg rev "$upstream" '.nodes[$node].original
        | if .type == "github" then "github:\(.owner)/\(.repo)/\($rev)"
          else "git+\(.url)?rev=\($rev)" end' <<<"$lock")
      nix flake lock --override-input "$input" "$pinned"
    else
      nix flake update "$input"
    fi
    now=$(jq -r --arg node "$node" '.nodes[$node].locked.rev // empty' flake.lock)
    if [ "$now" != "$upstream" ]; then
      if [ -n "$green" ]; then
        echo "✕ lock-follows locked $input at ${now:-nothing}, not $upstream:" \
          "nix didn't take the rev" >&2
        exit 1
      else
        echo "✕ lock-follows locked $input at ${now:-nothing}, not $upstream: upstream moved" >&2
      fi
      exit 75
    fi
    # Its commit must be one it knows for its own on later runs, so the
    # lock nix wrote moves the input's rev and nothing else.
    step='checking the lock'
    wrote=$(<flake.lock)
    moved=$(moved_only "$lock" "$wrote" "$node" "$upstream")
    if [ "$moved" != true ]; then
      echo "✕ lock-follows: nix moved more of flake.lock than $input's rev" >&2
      exit 1
    fi

    step='committing'
    words=$(message "$input" "$locked" "$upstream" "$newest")
    git commit --quiet --message "$words" -- flake.lock
    step='pushing'
    # Only where origin has no such branch, leased so, as one standing is
    # never pushed over.
    git push --quiet --force-with-lease="refs/heads/$branch:" origin "HEAD:refs/heads/$branch"
  fi

  step='listing upstream merges'
  git fetch --quiet -- "$source" "+$ref:refs/lock-follows/$input" || exit 75
  # On GitHub a merge's #N is upstream's, not this repository's. Each
  # subject goes in a code span, its backticks made quotes so none ends
  # it early, as the body is posted as the account and a closing word in
  # it, as in "Fixes #12", would close what it names once merged.
  slug=''
  if [[ $source == https://github.com/* ]]; then
    slug=${source#https://github.com/}
  fi
  if [ -n "$locked" ] &&
    merges=$(git log --first-parent --format='%h %s' "$locked..$upstream"); then
    merges=$(head -n 100 <<<"$merges" | sed -E \
      -e "s/\`/'/g" \
      -e "s@(^|[^[:alnum:]/])#([0-9]+)@\\1$slug#\\2@g" \
      -e "s/^([^ ]+) (.*)$/- \\1 \`\\2\`/")
  else
    merges="- none listed: $short isn't after ${locked:0:8} in upstream's history"
  fi
  {
    echo "Moves \`$input\` from \`${locked:0:8}\` to \`$short\`, its upstream's $newest."
    echo
    echo "$input: $locked..$upstream"
    echo
    echo "Upstream's merges between them, newest first:"
    echo
    echo "$merges"
    while read -r number _ _; do
      if [ -n "$number" ]; then
        echo
        echo "Replaces #$number, which locks an older $input."
      fi
    done <<<"$replaced"
    echo
    if [ "$merge" = true ]; then
      echo "Opened ready by lock-follows, which gates it and merges it itself once"
      echo "merge-net ready passes at its head, with no person reading it."
    elif [ "$ready" = true ]; then
      echo "Opened ready by lock-follows for whoever lands it once its checks pass;"
      echo "lock-follows itself never merges."
    else
      echo "Opened by lock-follows, which never merges."
    fi
  } >"$body"

  step='opening the pull request'
  opening=(pr create)
  if [ "$ready" = false ]; then
    opening+=(--draft)
  fi
  created=$("$pr" "${opening[@]}" --base main --head "$branch" \
    --title "Lock ${input^} $short" --body-file "$body")
  opened=${created##*$'\n'}

  step='closing the older pull requests'
  closed='[]'
  kept='[]'
  left='[]'
  while read -r number older_branch theirs; do
    if [ -z "$number" ]; then
      continue
    fi
    # Commented on first, then closed, then its branch deleted, leased at
    # the head read: deleting it first would let GitHub close it with no
    # word of what replaced it. One whose branch moved since stays open,
    # as does one whose comment or close fails, its branch kept; one
    # whose delete fails is closed with its branch kept.
    again=$(git ls-remote --quiet origin "refs/heads/$older_branch") || again=''
    if [ "${again%%[[:space:]]*}" = "$theirs" ] &&
      "$pr" pr comment "$number" --body "Replaced by $opened, which locks $input at $short." &&
      "$pr" pr close "$number"; then
      listed_with closed "$number"
      if ! git push --quiet --force-with-lease="refs/heads/$older_branch:$theirs" \
        origin --delete "$older_branch"; then
        listed_with kept "$number"
      fi
    else
      listed_with left "$number"
    fi
  done <<<"$replaced"

  outcome=$(jq -cn --arg pr "$opened" --argjson closed "$closed" --argjson kept "$kept" \
    --argjson left "$left" '{pr: $pr, closed: $closed, closedBranchKept: $kept, leftOpen: $left}')
  said opened "$outcome"
done

# A stuck wait fails the run, once every input has had its turn.
if [ "$stuck" != 0 ]; then
  exit 1
fi
