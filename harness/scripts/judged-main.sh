#!/usr/bin/env bash
# The one place that names the newest main a merge gate or a net judged
# whole, and the only program that moves it: the ref refs/judged/main on
# the repository's origin. A machine that follows the harness reads that
# ref rather than main's tip, so it never takes a main whose tree no
# gate ran, and nobody names one by hand (the node's lead's ruling of
# 13 December 2026: a person had been naming each main to each machine).
#
#   bash scripts/judged-main.sh record TREE [SINCE]
#   bash scripts/judged-main.sh move
#   bash scripts/judged-main.sh read [REMOTE]
#
# `record` is what a gate's or a net's run calls when it ends passing,
# with the tree it judged: a head's merge with the main of then, or a
# main's own. It writes the tree into a list on the machine the run
# was on, once, and says where. The run's word is taken as it is:
# whoever can run this can write the list, so the list proves no more
# than the run's account does. A net that judged a main against the
# main the ref named as it began, many landings behind it, says that
# main after the tree (SINCE_JUDGED in hgate-run.sh), and the two are
# written as one line, `TREE SINCE`: no line of a tree alone, so a
# main before this one's judged-main.sh reads it as nothing.
#
# `move` reads origin's main along first parents, the landings alone,
# on from the main the ref names, a main at a time, for as long as each
# one's TREE is in the list, and pushes the ref to the last it reached.
# A run judges what a landing brought against the main before it, so a
# tree it recorded is proven only where that main was too: the ref
# steps over no main no run judged, and waits there until one has.
# At a main whose tree is not in the list it looks for the newest main
# ahead whose tree was recorded with a SINCE that is among main's
# first parents at or behind where the ref has reached, steps to it
# over the mains between, and walks on. That tree was judged whole
# against a main the ref named, a judged one, so it answers for every
# landing between the two: one net moves the ref over many landings,
# and over a main no run will ever pass, such as a red one fixed by
# the landing after it. A SINCE ahead of the reach, as after a person
# took the ref away, or off main's landings steps nothing, and nothing
# but the run writes one, from the ref alone, so no main stepped over
# is ever a base. Where no net judges so, such a red main holds the
# ref until a person who has read why takes the ref away, which the
# next `move` then names anew. While
# the ref names nothing there is no main to read on from, so the first
# naming is the newest main whose tree is listed alone, with no SINCE
# there being no reach to hold one to, read back from the
# tip, and holds for no main behind it. A landing whose tree is the
# one a gate judged is so named with no net, at the next `move`; a
# main merged past its gate's tree waits for its net's `record`. It is
# called at each run's start and after each `record`. Runs end out of
# order, so a main behind the ref is nothing to do, never an error, and
# the ref is never moved back: the push is a plain one, which git takes
# only as a move forward from what origin held when it was read.
#
# `read` says the commit the ref names, or fails where it names none.
# A follower should hold what it reads to main's first parents itself,
# since a ref on origin is moved by whoever may push there. That keeps
# it from a commit that never landed, not from a landing no gate ran.
#
# Main and the ref are each read by their whole name, in one asking, so
# a tag named main or a branch whose name ends as the ref's does is
# never taken for either, and the ref is never read later than the main
# it is held to. Git sends a push of the ref to such a branch where it
# finds one, so `move` refuses while one is there. The clone's replaced
# objects and its hooks are passed over: a clone a session can write
# must not choose what is named.
#
# Where the gates read the package from a folder of the repository
# (GATE_FOLDER in gate-objects.sh, the gates' own word, read from the
# file beside this one), a run judges that folder and records its tree,
# so `move` knows each main by the tree of the folder in it. A main
# that moved nothing under the folder holds the tree the main before it
# left there, and is named by it. A main that holds no such folder, or
# holds a submodule, a link or a file by its name, is never named, and
# none is from it back: at main's tip that is a fault and fails, and
# further back it is where the package came into the repository.
# Known wrong: a main is known by the folder's tree alone, so a landing
# that changes what lies beside the folder and reaches into it on a
# checkout (beside_folder in gate-objects.sh) is named as the main
# before it was. That is the repository's own gate's to refuse.
# `move` alone reads the gates' file, so it alone needs it beside this
# one; `read` and `record` run where this file lies by itself.
#
# Where they are kept: JUDGED_MAIN_TREES names the list, by default
# pi/agentic-harness.pi/judged-trees in the account's state folder, so
# a run whose state folder doesn't outlast it must name one that does;
# JUDGED_MAIN_REMOTE names the remote, a name or an address, by default
# origin.
set -euo pipefail
export GIT_NO_REPLACE_OBJECTS=1 GIT_TERMINAL_PROMPT=0

# GATE_FOLDER, for the one word that reads it, before anything here is
# named, so nothing the gates' file names stands in for a function of
# this one.
GATE_FOLDER=
if [[ ${1:-} == move ]]; then
  here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
  # shellcheck source=gate-objects.sh
  source "$here/gate-objects.sh"
fi

REF=refs/judged/main
# The most trees the list keeps, the newest: about a season's runs.
MOST_TREES=2000
# The most landings read back from main's tip for one whose tree is listed.
MOST_BACK=500

remote=${JUDGED_MAIN_REMOTE:-origin}
list=${JUDGED_MAIN_TREES:-${XDG_STATE_HOME:-$HOME/.local/state}/pi/agentic-harness.pi/judged-trees}

say() { echo "judged-main: $*"; }
fail() {
  echo "judged-main: $*" >&2
  exit 1
}

# Git as this script runs it: none of the clone's hooks. The words
# themselves are for an asking whose end a condition reads, where a
# function would run with `set -e` off.
GIT=(command git -c core.hooksPath=/dev/null)
git() { "${GIT[@]}" "$@"; }

# What was read on stdin as one line a terminal can show: no control
# character, and no sign-in an address carried.
shown() {
  tr '\n\t' '  ' | tr -d '\000-\037\177' | sed -E 's#://[^/@[:space:]]*@#://#g; s/ +$//'
}

# Refuses a remote git would read as an option.
plain() {
  [[ $1 != -* ]] || fail "the remote $(shown <<< "$1") opens with a dash, which git would read as an option"
}

# The commit the lines on stdin give for the ref `$1`, by its whole name.
names() { awk -v ref="$1" '$2 == ref { print $1 }'; }

# Whether `$1` is a whole object id, as git writes one.
is_id() { [[ $1 =~ ^[0-9a-f]{40}$ ]]; }

# Whether the list holds the line `$1`: a tree alone, or a tree and
# the main it was judged since.
listed() { [[ -f $list ]] && grep -qxF -- "$1" "$list"; }

# Writes the line `$1` into the list and keeps the list to its newest.
write_tree() {
  local kept
  echo "$1" >> "$list"
  if (($(wc -l < "$list") > MOST_TREES)); then
    kept=$(mktemp "$list.XXXXXX")
    tail -n "$MOST_TREES" "$list" > "$kept"
    mv "$kept" "$list"
  fi
}

record() {
  local tree=${1:-} since=${2:-} how=""
  is_id "$tree" || fail "name the tree a gate or a net judged, whole: judged-main.sh record TREE [SINCE]"
  [[ -z $since ]] || is_id "$since" ||
    fail "name the main the tree was judged since, whole, or none: judged-main.sh record TREE [SINCE]"
  [[ -z $since ]] || how=" since $since"
  mkdir -p "$(dirname "$list")"
  # Two runs end at once on one machine, so the list is written by one
  # at a time where the machine has flock; where it has none a line is
  # still written whole, and only the trim could lose one.
  if command -v flock > /dev/null 2>&1; then
    exec 9> "$list.lock"
    flock -w 30 9 || fail "the list $list is held by another run, so tree $tree was not recorded; run it again"
  fi
  if listed "$tree${since:+ $since}"; then
    say "tree $tree was recorded as judged$how already"
    return 0
  fi
  write_tree "$tree${since:+ $since}"
  say "recorded tree $tree as judged$how in $list"
}

# The tree GATE_FOLDER names in the commit `$1`, or nothing where the
# commit holds no such folder. The entry's own kind is read, never the
# kind of the object its id names, as the gates read it (folder_of in
# gate-objects.sh, which reads the gates' store, where this reads the
# clone): a submodule's entry at a recorded tree's id is no folder.
folder_tree() {
  local entry
  # From the commit's top wherever this is run.
  entry=$(git ls-tree --full-tree "$1" -- "$GATE_FOLDER" 2> /dev/null) ||
    return 1
  [[ $entry =~ $FOLDER_ENTRY ]] || return 1
  echo "${BASH_REMATCH[1]}"
}
# A folder's entry, in the words every git says an entry in: MODE KIND
# ID, a tab, the path.
FOLDER_ENTRY=$'^040000 tree ([0-9a-f]+)\t'

# The commit the ref names on `$1`, or nothing where it names none.
named() {
  local said
  said=$(git ls-remote "$1" "$REF" 2> /dev/null) || return 1
  names "$REF" <<< "$said"
}

# Brings `$2`, which `$1` names by the whole name `$3`, into the clone,
# writing no ref and no FETCH_HEAD another run could read.
bring() {
  git cat-file -e "$2^{commit}" 2> /dev/null && return 0
  git fetch -q --no-tags --no-write-fetch-head "$1" "$3" 2> /dev/null \
    && git cat-file -e "$2^{commit}" 2> /dev/null
}

# What `move` walks by, said here since the two below read and write
# them as it does: the mains ahead of the ref, oldest first, and the
# tree each is known by; main's tip and where the ref has reached; the
# list's lines of a tree and the main it was judged since, and main's
# landings once one is asked after; and the main a step ends at.
mains=() trees=() tip="" reach="" since_judged="" landings="" to=""

# Reads the tree the `$1`th of `mains` is known by into `trees` where
# none was read yet: the folder's in that main, as folder_tree reads
# it, or `none` where it holds no such folder.
known() {
  local entry
  [[ -z ${trees[$1]} ]] || return 0
  trees[$1]=none
  entry=$("${GIT[@]}" ls-tree --full-tree "${mains[$1]}" -- "$GATE_FOLDER" 2> /dev/null) ||
    return 0
  [[ ! $entry =~ $FOLDER_ENTRY ]] || trees[$1]=${BASH_REMATCH[1]}
}

# Sets `to` to the newest of `mains` from the `$1`th on, short of one
# that holds no folder, whose tree the list holds as judged since one
# of main's landings at or behind `reach`, or to nothing where there
# is none: the run of that main answers for each main between the two.
step_ahead() {
  local ahead=$1 tree since
  to=""
  [[ -n $since_judged ]] || return 0
  while ((++ahead < ${#mains[@]})); do
    known "$ahead"
    [[ ${trees[ahead]} != none ]] || break
  done
  while ((--ahead >= $1)); do
    [[ $since_judged == *"${trees[ahead]} "* ]] || continue
    [[ -n $landings ]] || landings=$("${GIT[@]}" rev-list --first-parent "$tip") || return 0
    while read -r tree since; do
      [[ $tree == "${trees[ahead]}" && $since =~ ^[0-9a-f]{40}$ ]] || continue
      [[ $'\n'$landings$'\n' == *$'\n'"$since"$'\n'* ]] || continue
      [[ $since == "$reach" ]] ||
        "${GIT[@]}" merge-base --is-ancestor "$since" "$reach" 2> /dev/null || continue
      to=$ahead
      return 0
    done <<< "$since_judged"
  done
}

move() {
  git rev-parse --git-dir > /dev/null 2>&1 \
    || fail "run it in a clone of the repository whose main it names"
  plain "$remote"
  if [[ ! -s $list ]]; then
    say "no tree is recorded as judged on this machine ($list), so $REF stays where it is"
    return 0
  fi
  local from said at taken found="" bare="" gap="" held="" commit tree
  local at_main=0 over=0
  from=$(shown <<< "$remote")
  said=$(git ls-remote "$remote" "$REF" refs/heads/main "*/$REF" "*/$REF/HEAD" 2> /dev/null) \
    || fail "main couldn't be read from $from, so $REF was not moved"
  tip=$(names refs/heads/main <<< "$said")
  at=$(names "$REF" <<< "$said")
  is_id "$tip" || fail "$from has no branch main, so $REF was not moved"
  # Git sends a push of the ref to another ref of origin's whose name
  # ends as its does, so with one there nothing is pushed.
  taken=$(awk -v ref="$REF" '
    $2 != ref && ($2 ~ ("/" ref "$") || $2 ~ ("/" ref "/HEAD$")) { print $2 }
  ' <<< "$said" | shown)
  [[ -z $taken ]] \
    || fail "$from holds $taken, whose name ends as $REF does, so git would send the ref's push there and nothing was moved. Take it away (\`git push $from :NAME\`) and move again"
  bring "$remote" "$tip" refs/heads/main \
    || fail "main ($tip) couldn't be fetched from $from, so $REF was not moved"
  if [[ -n $at ]]; then
    bring "$remote" "$at" "$REF" \
      || fail "$REF names $at, which couldn't be fetched from $from, so it was not moved"
    git merge-base --is-ancestor "$at" "$tip" \
      || fail "$REF names $at, which main ($tip) doesn't hold, so nothing moves it until a person has read why. Once one has, \`git push $from :$REF\` takes it away and the next move names it anew"
  fi
  if [[ -z $at ]]; then
    while read -r commit tree; do
      # A main with no such folder holds no package a run could have
      # judged, and neither does any main before it.
      if [[ -n $GATE_FOLDER ]] && ! tree=$(folder_tree "$commit"); then
        bare=$commit
        break
      fi
      if listed "$tree"; then
        found=$commit
        break
      fi
    done < <(git log --first-parent --max-count="$MOST_BACK" --format='%H %T' "$tip")
  else
    # The mains ahead, oldest first. With a folder, the tree each is
    # known by is read as the walk comes to it.
    while read -r commit tree; do
      mains+=("$commit")
      [[ -z $GATE_FOLDER ]] || tree=""
      trees+=("$tree")
    done < <(git log --first-parent --reverse --format='%H %T' "$at..$tip")
    since_judged=$(awk 'NF == 2' "$list")
    reach=$at
    while ((at_main < ${#mains[@]})); do
      known "$at_main"
      if [[ ${trees[at_main]} == none ]]; then
        bare=${mains[at_main]}
        break
      fi
      to=$at_main
      if ! listed "${trees[at_main]}"; then
        step_ahead "$at_main"
        if [[ -z $to ]]; then
          gap=${mains[at_main]}
          break
        fi
      fi
      # A ref that sits off main's first parents is ahead of each
      # landing older than the one that brought it in: those are
      # held to the list as any main is, and are nothing to move to.
      if [[ -z $held ]] && ! "${GIT[@]}" merge-base --is-ancestor "$at" "${mains[to]}"; then
        at_main=$((to + 1))
        continue
      fi
      held=1
      over=$((over + to - at_main))
      found=${mains[to]}
      reach=$found
      at_main=$((to + 1))
    done
  fi
  # What a ref held at a main no run judged is told, for one no run will.
  local out="if no run ever will judge it, a person who has read why takes the ref away (git push $from :$REF) and the next move names it anew"
  if [[ -z $found ]]; then
    [[ $bare != "$tip" ]] ||
      fail "main ($tip) holds no folder $GATE_FOLDER, where the gates read the package from (GATE_FOLDER in gate-objects.sh), so $REF was not moved"
    if [[ -z $at ]]; then
      say "$REF stays at nothing: no main has a tree recorded as judged here${bare:+, back to $bare, which holds no folder $GATE_FOLDER}"
    elif [[ -n $bare ]]; then
      say "$REF stays at $at: $bare, the main next ahead of it, holds no folder $GATE_FOLDER, so no run can judge it: $out"
    elif [[ -n $gap ]]; then
      say "$REF stays at $at: $gap, the main next ahead of it, has no tree recorded as judged here, nor has a main past it one recorded as judged since a main the ref has reached, and the ref steps over no main no run judged: $out"
    elif [[ $at == "$tip" ]]; then
      say "$REF stays at $at: main has not moved past it"
    else
      fail "the landings from $at on to main ($tip) couldn't be read, so $REF was not moved"
    fi
    return 0
  fi
  local refused now stepped=""
  ((over == 0)) ||
    stepped=", stepping over $over main(s) that the run of a main past them answers for, which judged it since a main the ref had reached"
  if refused=$(git push -q "$remote" "$found:$REF" 2>&1); then
    say "$REF moved from ${at:-nothing} to $found$stepped"
    return 0
  fi
  # Another run may have moved it first, to this main or one ahead of it.
  now=$(named "$remote") || now=""
  if [[ -n $now && $now != "$at" ]] && bring "$remote" "$now" "$REF" \
    && git merge-base --is-ancestor "$found" "$now"; then
    say "$REF was moved to $now by another run, which holds $found, so there is nothing to move"
    return 0
  fi
  fail "$from refused the push of $REF to $found, so it stays at ${now:-nothing}: $(shown <<< "$refused")"
}

read_ref() {
  local from=${1:-$remote} at
  plain "$from"
  at=$(named "$from") || fail "$(shown <<< "$from") didn't say what $REF names"
  is_id "$at" || fail "$REF names no main on $(shown <<< "$from") yet"
  echo "$at"
}

case ${1:-} in
  record) record "${2:-}" "${3:-}" ;;
  move) move ;;
  read) read_ref "${2:-}" ;;
  *) fail "say what to do: record TREE, move, or read [REMOTE]; record takes the main a tree was judged since after it" ;;
esac
