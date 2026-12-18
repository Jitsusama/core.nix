#!/usr/bin/env bash
# The harness's whole gate at one head, on a machine kept for it, with
# what it found said in a file for whoever asked: the check (Biome and
# the counts, the type check, knip, the tests the change reaches, the
# load check), then test:host where the gate ran it. Long because it
# is laid alone as a run folder's run.sh and reads nothing beside it,
# so no part of it can lie in a file of its own.
#
#   HEAD_SHA=SHA BRANCH=NAME [NET=1 [SINCE_JUDGED=1]|MERGED=1] \
#     [MAIN_SHA=SHA] HGATE_FOLDER=FOLDER bash hgate-run.sh
#
# gate-there-run.sh answers a merge that is being asked, with a word
# and an exit. This answers a writer before any merge is asked: each
# head is judged on main alone the minute it is named, several at
# once, and it lands by what this leaves in ./out/result.txt, whose
# last line is `ended TIME rc=N`. It is laid on the kept machine as a
# run folder's run.sh, its settings said before its text, and run
# there with no words.
#
# With NET=1 the commit is a main already made, judged against the
# main before it. A head lands on the main of that minute where git
# merges it clean, so the tree that landed may be one no gate judged,
# and this is the net under it. The gate asks origin for main and
# judges a head against its merge-base with that, so origin becomes a
# bare copy of the clone whose main is the commit's first parent: what
# the landing brought is what is judged, on the main it made. A commit
# origin's main doesn't hold is no landing, and ends 96.
#
# With SINCE_JUDGED=1 beside it, the net judges the commit against
# the main the judged ref names as the run begins, in place of its
# first parent, so one net answers for every landing between the two.
# Main gains landings faster than a net each can end, and the ref,
# stepped a landing at a time, fell 110 landings behind on 17
# December. The run reads the ref itself, by the commit's own
# judged-main.sh as the clone's objects hold it, `read`, before the
# install: nobody names a base, so the base is a main the ref named,
# which is a judged one. It ends 96 where the commit holds no such
# script, where the ref names nothing or couldn't be read, where it
# names a commit that isn't among origin's main's first parents, and
# where the commit doesn't hold the main it names; and 0, with nothing
# judged, where the ref names this commit or a main that holds it. At
# an end of 0 it tells judged-main.sh the base after the tree, `record
# TREE SINCE`, by which `move` steps the ref over the landings
# between; another run that moved the ref past the base meanwhile
# changes nothing, the base being behind the ref still. Where the
# package's folder is in the commit as the base left it, nothing is
# installed or judged, and the tree is recorded since the base all the
# same: what the base holds there is what a run passed. It is refused
# without NET=1.
#
# With MERGED=1 what is weighed is the tree git makes of origin's
# main and the head, for a head whose own run passed on a main that
# has since moved the package. Where the two moved no path of the
# package both, every file of that tree is one a gate judged, on one
# side or the other, and what no gate judged is what reads them
# together. So the run checks that tree out, installs there, and runs
# main's copy of scripts/merged-rules.sh in the package: the rules
# that read it whole. It runs no gate, tells judged-main.sh nothing
# and leaves no pass. At an end of 0 it leaves out/merged-HEAD8.log,
# `head SHA main SHA merged TREE`, `rules ID` and then `rc=0`, the
# tree being the package's in what git made and the id the one git
# gives main's copy of the rules: a line of its own shape, which no
# reader of a gate's pass takes for one. It ends 96, weighing
# nothing, where the two both moved a path of the package that
# neither of two lists of main's speaks for, where git makes no one
# tree of them or one holding any other path of the package as
# neither left it, where main holds the package as the head left it
# (the head's own run speaks for that), and where main holds no such
# rules. The lists: scripts/both-moved-by-rules.txt gives a path to
# the rules alone (a README.md, a list under tests/package: the
# result names each one passed so, `by-rules PATH`), and
# scripts/both-moved-by-tests.txt gives one to the tests that reach
# it (a file a test imports: `by-tests PATH`). Over the paths the
# second names, once the rules have passed, the run runs every test
# that reaches one, as said where it does, below; where it names
# none of them, the result says on a line opening `related: ` that
# no test was owed a run. It ends as they
# did where one failed, 90 where they judged less than they were
# given, and its line is left only where
# they passed, holding then a line before its last, `tests N rc=0`,
# N being the test files that passed: the line's reader asks it
# wherever a path both moved is the tests', so a run that ran none
# lets no such head by. It doesn't
# weigh the tests a change on one side reaches through a file of the
# source the other moved. Like every run it empties ./out first, so
# it is laid in a folder apart from the head's pass.
#
# With MAIN_SHA naming a main, the whole gate runs at what git makes
# of that main and the head, the join, so a head main has moved past
# goes back to its writer only where git can't join the two. On
# 16 December about 22 heads ready to land were spent in one hour by
# landings on paths they shared, each made again on main by its
# writer for a join git makes with no conflict. The main is one of
# origin's main's first parents that doesn't hold the head, or the
# run ends 96. It ends 96 too where the head holds a main past the
# one named, whose gate would judge main's own landings as the
# head's, and where origin's main has since moved a file that decides
# what a lane runs (its scripts/lanes-decided-by-main.txt, which it
# must keep), so whoever lays a run picks no main whose gate runs
# less than main's own; where it has moved another of its judges
# (its scripts/judged-by-main.txt) the run goes on, and its result
# says `judge moved since:` and the main named. The head
# is asked of origin by its id where no branch the clone brought
# holds it, as after a push that made its branch again, which the
# result says: whoever names a head answers for it being a writer's.
# No other run asks so. The tree is the first thing git says to
#
#   env GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1 \
#     GIT_NO_REPLACE_OBJECTS=1 GIT_ATTR_NOSYSTEM=1 \
#     GIT_ATTR_SOURCE=4b825dc642cb6eb9a060e54bf8d69288fbee4904 \
#     git -c core.attributesFile=/dev/null \
#     merge-tree --write-tree MAIN HEAD
#
# in the run's clone (`bare`, below, which is asked for the paths of
# a conflict besides), with no GIT_ variable of whoever started the
# run: no config of the account's, no attributes and no replaced
# object shape it, and the clone is made from no template, so a git
# that merges as this one does makes the same tree of the two. The
# result names the git, and one under 2.42, which can't keep
# attributes out, ends the run 96. Where the two conflict the run
# ends 94, a number no other end has, having run no gate:
# out/conflict.txt names the first 200 paths, a line each, then
# `more N` for the rest. Otherwise the run makes a commit of that
# tree in its clone, on no branch of the writer's and pushed
# nowhere, since a gate judges a commit:
#
#   git commit-tree --no-gpg-sign TREE -p MAIN -p HEAD \
#     -m "what git makes of main and the head"
#
# by the same git, its author and committer both
# `hgate-run <hgate-run@localhost>` at `@0 +0000`, so the commit has
# the same id wherever it is made of the same three. Origin becomes a
# bare copy of the clone whose main is the main named, as for a net,
# and that main's gate judges the commit against it, whole: the
# gate's pass in ./out is the commit's, `head COMMIT base MAIN tip
# none`. Where the run ends 0 and the pass ends rc=0, out/join.txt is
# left beside it, three lines: `main MAIN`, `head HEAD`, `tree TREE`,
# each id whole. The repository's own gate makes the tree and the
# commit again from those and reads the pass as that commit's. No
# other end leaves a join.txt, whatever the head's own code wrote
# there. A run told MERGED=1 beside it makes the same commit and
# weighs what git makes of origin's main and that, as it weighs a
# head: its line is the commit's, out/merged-COMMIT8.log, and it
# leaves no join.txt.
#
# The gate that runs is main's, laid out apart from the checkout once
# the install is done, never the head's own: a head that rewrote the
# gate would otherwise pass itself (gate-there-run.sh). A net's main is
# the commit it judges. Whether main holds a gate, and the folder its
# word names, are read from the clone's objects before the install, so
# a run that could judge nothing pays for none. Main is read from origin's branch by its whole
# name, and no tag is brought, since a tag named origin/main would
# answer for it. The install runs none of the head's own scripts,
# loads no pnpmfile, which pnpm reads at an install whatever it is
# told of scripts, from the folder or from a workspace above it, and
# takes no pnpm but the machine's, where a head's pin would have pnpm
# fetch and run another. That is as far as it holds: a head's tests
# run as this account, beside ./gate and ./out, and may write what
# the account may. A sum of ./gate is said before the check and taken
# again after it, and a run whose gate differs then ends 97; a write
# put back before the check ended is not caught, nor is a write to
# ./out or to the account's state folder.
#
# Where main holds scripts/judged-main.sh, it is told: `move` once
# main's gate is laid, and at an end of 0 `record TREE`, the tree
# judged, with the main it was judged since after it for a net told
# SINCE_JUDGED, then `move` again. Main's copy is run, in the clone, with
# JUDGED_MAIN_REMOTE naming the origin the clone was taken from, since
# a net's own origin is the bare copy. What it says goes to
# ./out/judged.log and how it ended is said, and neither changes how
# this ends: a run judges a commit, and a record that failed is said,
# not counted.
#
# HGATE_PACKAGE names the folder of the repository that holds the
# package, as a plain path down from its top: `harness` where the run
# is told none, as the core repository holds it, and the repository's
# top where it is told an empty word. In a folder the install runs in
# that folder of the clone, main's gate is laid from the folder's own
# scripts, as ./gate/scripts all the same, and the tree said and
# recorded as judged is the folder's, which is what judged-main.sh
# knows a main by there. The check starts at the clone's top as ever:
# main's gate reads the folder by its own word. The folder is the
# run's own word, not read from the gates', since this file
# is laid alone and reads no word of the gates' beside it (GATE_FOLDER
# in gate-objects.sh), so the gate laid is held to it: where main's
# gate-objects.sh says another folder than the run's, or main's gate
# holds no such file where the run has a folder, the run ends 96.
# The folder is one only where the commit's own entry says so: a
# submodule, a link or a file there is none, whatever its id names.
#
# A net of a landing that moved nothing under the folder has no
# package of its own to judge, and installs nothing. It ends 0, with
# nothing judged or recorded, only where the judged ref, once main's
# judged-main.sh was told to move it, names a main on main's first
# parents that holds the same tree in the folder: the package this
# main holds is then one a run passed. Otherwise it ends 96 naming the
# main whose net is the one to ask, or to wait for where it is running
# still: the first main ahead of the ref that moved the folder where
# the ref is on main's first parents behind this main, since the ref
# steps over no main no run judged and a main that moved nothing there
# has nothing of its own to judge, and the main that last moved the
# folder otherwise.
#
# Known wrongs in a folder. The install runs in a folder of the
# head's whole checkout, where pnpm reads upward for a workspace file
# or an .npmrc: what a head keeps above the folder is in no tree
# recorded here, and main's gate refuses only what its gate-objects.sh
# names as reaching in. And a landing of the repository's own that
# changes what lies beside the folder moves no tree this run reads.
#
# Settings beside those, each a machine's or a test's to say:
# HGATE_FOLDER, where ./out is written and the clone made (this file's
# own folder otherwise, as a run folder's run.sh); HGATE_ORIGIN, the
# repository (the core repository otherwise); HGATE_RUNTIME, the store path
# of the runtime pi's hosts are proven on, brought where the machine's
# own link names none and the machine doesn't hold it; HGATE_PAUSE,
# the seconds before a read of origin that failed is tried again, and
# as many more before each try after it, 5 where unsaid.
#
# It ends as the check did; 94 where git can't join the main named
# and the head; 90 where the check passed and either left
# no log of what it ran, or neither ran test:host nor said none was
# owed, so the run doesn't stand for the whole gate; 95 where the
# dependencies didn't install; 96 where the commit or main's gate
# couldn't be had; 97 where main's gate was written to while it ran;
# 99 where it couldn't start, with no earlier run's result or
# join.txt left. A
# run that names a folder for a pass, as one of a head in a folder
# does, also ends 1 where every check passed and origin's main moved
# the package while the gates ran and gate_passed in gate-objects.sh
# writes no pass for it, no one main being what it passed against:
# the head is made again on that main and run again.
set -u
unset GIT_DIR GIT_WORK_TREE
HEAD_SHA=${HEAD_SHA:-}
BRANCH=${BRANCH:-}
NET=${NET:-}
SINCE_JUDGED=${SINCE_JUDGED:-}
MERGED=${MERGED:-}
MAIN_SHA=${MAIN_SHA:-}
ORIGIN=${HGATE_ORIGIN:-https://github.com/Jitsusama/core.nix.git}
RUNTIME=${HGATE_RUNTIME:-}
PAUSE=${HGATE_PAUSE:-5}
[[ -n $PAUSE && $PAUSE != *[!0123456789]* ]] || PAUSE=5
PACKAGE=${HGATE_PACKAGE-harness}
# How the run came by its folder, for a line that names it, so whoever
# reads a 96 looks for the word where it is: told, or the run's own
# where it was told none.
if [[ -n ${HGATE_PACKAGE+said} ]]; then
  WHERE="where the run was told the package is"
  TOLD="the run was told"
  TOLD_BY="(HGATE_PACKAGE)"
else
  WHERE="where the package is for a run told no HGATE_PACKAGE (an empty one names the top)"
  TOLD="the run was told no HGATE_PACKAGE, which means"
  TOLD_BY="(an empty one names the top)"
fi
here=${HGATE_FOLDER:-$(dirname "$(readlink -f "$0")")}
# Run by its path in a checkout with no folder named, it would clone
# into the repository's scripts and remove folders there.
if [[ -e $here/merge-gate.sh ]]; then
  echo "hgate-run: $here is the repository's own scripts folder, where a run would clone and remove folders, so nothing was judged. Name a run folder in HGATE_FOLDER." >&2
  exit 99
fi
# Ends 99 saying `$*`, with no earlier run's result left to be read as
# this one's, nor its join.txt.
refused() {
  rm -f "$here/out/result.txt"
  rm -rf "$here/out/join.txt"
  echo "hgate-run: $*" >&2
  exit 99
}
# Each digit named: a range takes capitals too in some locales.
[[ ${#HEAD_SHA} == 40 && $HEAD_SHA != *[!0123456789abcdef]* ]] ||
  refused "HEAD_SHA is '$HEAD_SHA', no full commit id, so nothing was judged."
# Plain names only: it is written into a refspec, and read as no option.
[[ $BRANCH =~ ^[A-Za-z0-9_][A-Za-z0-9._/-]*$ ]] ||
  refused "BRANCH is '$BRANCH', no branch's name, so nothing judged $HEAD_SHA."
# A net takes the commit's own gate, so a word that might have meant
# no net is never read as one.
[[ -z $NET || $NET == 1 ]] ||
  refused "NET is '$NET', neither 1 nor nothing, so nothing judged $HEAD_SHA, as a head or as a net."
# A base no run named is a net's alone, and a word that might have
# meant the main before it is never read as the judged one.
[[ -z $SINCE_JUDGED || $SINCE_JUDGED == 1 ]] ||
  refused "SINCE_JUDGED is '$SINCE_JUDGED', neither 1 nor nothing, so nothing judged $HEAD_SHA, since the judged main or the main before it."
[[ -z $SINCE_JUDGED || -n $NET ]] ||
  refused "SINCE_JUDGED is 1 without NET=1, and only a net, of a main already made, is judged since the main the judged ref names, so nothing judged $HEAD_SHA."
# A run is of one thing, and a word that might have meant no merged
# tree is never read as one.
[[ -z $MERGED || $MERGED == 1 ]] ||
  refused "MERGED is '$MERGED', neither 1 nor nothing, so nothing judged $HEAD_SHA."
[[ -z $MERGED || -z $NET ]] ||
  refused "MERGED and NET are both 1, and a run is of a main already made or of what git makes of main and a head, never both, so nothing judged $HEAD_SHA."
[[ -z $MAIN_SHA || (${#MAIN_SHA} == 40 && $MAIN_SHA != *[!0123456789abcdef]*) ]] ||
  refused "MAIN_SHA is '$MAIN_SHA', no full commit id, so nothing judged $HEAD_SHA."
[[ -z $MAIN_SHA || -z $NET ]] ||
  refused "MAIN_SHA names a main to join the head with, and a net is of a main already made, so nothing judged $HEAD_SHA."
# A join's word is read beside the pass of the commit made of it, and
# only a package in a folder leaves a pass. A merged run leaves a
# line of its own and no such word.
[[ -z $MAIN_SHA || -n $MERGED || -n $PACKAGE ]] ||
  refused "MAIN_SHA names a main to join the head with, and a package at its repository's top leaves no pass for a join's word to lie beside, so nothing judged $HEAD_SHA."
[[ -z $RUNTIME || $RUNTIME == /* ]] ||
  refused "HGATE_RUNTIME is '$RUNTIME', no path, so nothing judged $HEAD_SHA."
# Plain names down from the top: it is gone to and written into a
# pathspec, and read as no option and no way up.
[[ -z $PACKAGE || $PACKAGE =~ ^[A-Za-z0-9_][A-Za-z0-9._-]*(/[A-Za-z0-9_][A-Za-z0-9._-]*)*$ ]] ||
  refused "HGATE_PACKAGE is '$PACKAGE', no folder's path down from a repository's top, so nothing judged $HEAD_SHA."
cd "$here" || exit 99
here=$(pwd)
# The clone, and everything an earlier run said here.
rm -rf out work before.git gate
mkdir -p out
# Short, and under /tmp: the hosts' sockets lie under it, and a
# socket's path is bounded.
T=$(mktemp -d /tmp/gr.XXXXXX) || exit 99
R=$here/out/result.txt
export TMPDIR=$T
say() { echo "$*" >> "$R"; }
clock() { date -u +%FT%TZ; }
# What the logs hold is the head's to print, so each read is bounded,
# and no return or escape of its own reaches whoever reads the result.
plain() { tr -d '\000-\010\013-\037\177'; }
# Git as the gates ask it (`clean` in gate-objects.sh): no GIT_
# variable of whoever started the run, no config of the account's, no
# attributes of the head's and no replaced object shape what is read
# or made, so the tree is the one the repository's gate makes of the
# same two. Who makes a commit and when are fixed here, after the
# variables are taken out, so a join's commit has one id.
clean=(env)
for name in "${!GIT_@}"; do clean+=(-u "$name"); done
bare() {
  "${clean[@]}" GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1 GIT_NO_REPLACE_OBJECTS=1 \
    GIT_ATTR_SOURCE=4b825dc642cb6eb9a060e54bf8d69288fbee4904 GIT_ATTR_NOSYSTEM=1 \
    GIT_AUTHOR_NAME=hgate-run GIT_AUTHOR_EMAIL=hgate-run@localhost \
    GIT_AUTHOR_DATE='@0 +0000' GIT_COMMITTER_NAME=hgate-run \
    GIT_COMMITTER_EMAIL=hgate-run@localhost GIT_COMMITTER_DATE='@0 +0000' \
    git -c core.attributesFile=/dev/null "$@"
}
# Git's read of origin, `$@` after the word git, tried again where it
# fails: on 18 December 2026 the host refused four connections in
# ten, a clone made once ended the run 96, and the next connection
# was mostly taken. Four tries, the pause a step longer before each,
# every failed try a note; one that outlasts them ends as its one try
# did. Where git says origin holds nothing by the name asked, no
# connection was refused, and it is asked once.
from_origin() {
  local try rc last
  for try in 1 2 3 4; do
    git "$@" && return
    rc=$?
    [[ $try != 4 ]] || break
    last=$(tail -n 3 "$here/out/clone.log" 2> /dev/null) || last=
    [[ $last != *"couldn't find remote ref"* && $last != *"not our ref"* ]] || break
    say "note: git's $1 of origin ended $rc, try $try of 4, and is tried again in $((try * PAUSE)) s"
    sleep "$((try * PAUSE))"
  done
  return "$rc"
}
# Ends the run as `$1`, said last, with nothing of the clone left.
ended() {
  cd "$here" && rm -rf work before.git gate
  # A join.txt is a passed join's alone: one at any other end is the
  # head's own code's.
  [[ -n $MAIN_SHA && -z $MERGED && $1 == 0 ]] || rm -rf "$here/out/join.txt"
  say "ended $(clock) rc=$1"
  rm -rf "$T"
  exit "$1"
}
: > "$R"
say "head $HEAD_SHA"
say "branch $BRANCH"
say "began $(clock) host $(hostname 2> /dev/null) cores $(nproc 2> /dev/null)"
for tool in git node pnpm mycelium nix-store; do
  say "tool $tool $(command -v "$tool" || echo MISSING)"
done
# Which git, since what it makes of two commits is its own to say.
version=$(git --version 2> /dev/null) || version=
version=${version%%$'\n'*}
version=${version//[[:cntrl:]]/}
say "tool git is ${version:0:60}"

# The clone, whole, at exactly the head. No tag is brought: one named
# origin/main would answer for main where main is asked by that name.
# It is made from no template, so no attributes or config the account
# lays in every clone shape what git makes here.
from_origin clone --quiet --no-checkout --no-tags --template= -- "$ORIGIN" work > out/clone.log 2>&1
rc=$?
say "part clone rc=$rc"
[[ $rc == 0 ]] || {
  say "stopped: the clone failed, out/clone.log says why"
  ended 96
}
cd work || ended 96
from_origin fetch --quiet --no-tags origin "+refs/heads/$BRANCH:refs/remotes/origin/$BRANCH" >> ../out/clone.log 2>&1
# A head its branch has moved past is in no branch the clone brought.
# A join is of a head by its id, whatever its branch has done since,
# so for one origin is asked for it by that. What origin gives by an
# id may be on no branch of its own, so the result says it came so.
# Any other run is of a head a branch holds, and ends 96 below.
by_id=
if [[ -n $MAIN_SHA ]] && ! git cat-file -e "$HEAD_SHA^{commit}" 2> /dev/null; then
  from_origin fetch --quiet --no-tags origin "$HEAD_SHA" >> ../out/clone.log 2>&1 && by_id=1
fi
tip=$(git rev-parse --verify --quiet "refs/remotes/origin/$BRANCH")
main=$(git rev-parse --verify --quiet refs/remotes/origin/main)
say "branch-tip ${tip:-unread} main ${main:-unread}"
[[ $tip == "$HEAD_SHA" ]] || say "note: the branch isn't at the head asked, which is judged all the same"
[[ -z $by_id ]] || say "note: no branch the clone brought holds the head, which origin gave by its id: whoever named it answers for it being one a writer pushed"
git checkout -q -B gate-run "$HEAD_SHA" >> ../out/clone.log 2>&1 || {
  say "stopped: the head isn't in the clone"
  ended 96
}
say "checked-out $(git rev-parse HEAD) dirty $(git status --short | wc -l)"

# The package's tree in the commit `$1`: the commit's own, or the tree
# of the run's folder, and nothing where the commit holds no
# such folder. The entry's own kind is read, never the kind of the
# object its id names, as the gates read it (folder_of in
# gate-objects.sh): a submodule's entry gives whatever id its writer
# likes, a tree's among them.
package_tree() {
  local entry
  if [[ -z $PACKAGE ]]; then
    git rev-parse --verify --quiet "$1^{tree}"
    return
  fi
  # From the commit's top wherever the run stands, and in the words
  # every git says an entry in: MODE KIND ID, a tab, the path.
  entry=$(git ls-tree --full-tree "$1" -- "$PACKAGE" 2>> "$here/out/clone.log") ||
    return 1
  [[ $entry =~ ^040000\ tree\ ([0-9a-f]+)$'\t' ]] || return 1
  echo "${BASH_REMATCH[1]}"
}
judging=$(package_tree HEAD) || {
  if [[ -n $NET ]]; then
    say "stopped: main $HEAD_SHA holds no folder $PACKAGE, $WHERE, so there is no package of it to net. Where git couldn't read it, out/clone.log says why"
  else
    say "stopped: the head holds no folder $PACKAGE, $WHERE. A branch cut before the package came there is rebased on main. Where git couldn't read it, out/clone.log says why"
  fi
  ended 96
}

# Whether `$1` is among origin's main's first parents, the landings.
on_main() {
  git rev-list --first-parent refs/remotes/origin/main 2>> ../out/clone.log | grep -qxF -- "$1"
}
# The same of a commit the judged ref names, with main read again
# where it isn't: the ref may name a landing made since the clone.
named_on_main() {
  on_main "$1" && return
  from_origin fetch --quiet --no-tags origin '+refs/heads/main:refs/remotes/origin/main' >> ../out/clone.log 2>&1
  on_main "$1"
}

# A net is of a landing: a commit main holds, with a main before it.
before=
unmoved=
based="the main before it"
if [[ -n $NET ]]; then
  git merge-base --is-ancestor "$HEAD_SHA" refs/remotes/origin/main 2>> ../out/clone.log || {
    say "stopped: a net is of a commit main holds, and origin's main ${main:-unread} doesn't hold this one"
    ended 96
  }
  if [[ -n $SINCE_JUDGED ]]; then
    # The ref is read by the commit's own judged-main.sh, a net's main
    # being the commit, from the clone's objects: its gate isn't laid
    # until the install is done, and `read` runs where the file lies
    # alone.
    based="the main the judged ref names"
    git cat-file blob "$judging:scripts/judged-main.sh" > "$T/judged-main.sh" 2>> ../out/clone.log || {
      say "stopped: main $HEAD_SHA holds no scripts/judged-main.sh${PACKAGE:+ in its folder $PACKAGE}, so nothing reads the judged ref a net told SINCE_JUDGED is judged since"
      ended 96
    }
    before=$(JUDGED_MAIN_REMOTE=$ORIGIN bash "$T/judged-main.sh" read 2>> "$here/out/judged.log") || before=
    before=${before##*$'\n'}
    [[ $before =~ ^[0-9a-f]{40}$ ]] || {
      say "stopped: the judged ref names no main, or couldn't be read (out/judged.log says which), so there is no judged main to judge $HEAD_SHA since: a net told no SINCE_JUDGED judges it against the main before it"
      ended 96
    }
    named_on_main "$before" || {
      say "stopped: the judged ref names $before, which isn't among origin's main's first parents, so it is no main to judge $HEAD_SHA since"
      ended 96
    }
    reached=
    [[ $before != "$HEAD_SHA" ]] || reached="is this main"
    [[ -n $reached ]] || ! git merge-base --is-ancestor "$HEAD_SHA" "$before" 2>> ../out/clone.log ||
      reached="holds this main"
    [[ -z $reached ]] || {
      say "net: the judged ref names $before, which $reached, so nothing was judged"
      ended 0
    }
    git merge-base --is-ancestor "$before" "$HEAD_SHA" 2>> ../out/clone.log || {
      say "stopped: the judged ref names $before, which $HEAD_SHA doesn't hold: a commit that left main before that main and landed after it is no main to judge since it"
      ended 96
    }
  else
    before=$(git rev-parse --verify --quiet "$HEAD_SHA^1")
  fi
  [[ -n $before ]] || {
    say "stopped: the head has no first parent to be judged against"
    ended 96
  }
  was=$(package_tree "$before") || {
    say "stopped: $based, $before, holds no folder $PACKAGE, so what the landing brought there can be judged against nothing"
    ended 96
  }
  # Only a folder can stand unmoved: a commit's own tree is its change.
  [[ -z $PACKAGE || $was != "$judging" ]] || unmoved=1
fi

# A join is with a main of origin's own line that the head isn't in
# yet: a pull's own commit that main took in is no main, and a head
# that landed leaves nothing to join. For the gate that main stands
# where a net's main before it does, as what the commit is judged
# against; a merged run weighs the join against origin's main.
if [[ -n $MAIN_SHA ]]; then
  on_main "$MAIN_SHA" || {
    say "stopped: the main named, $MAIN_SHA, isn't among origin's main's first parents, so it is no main to join the head with"
    ended 96
  }
  parted=$(git merge-base "$MAIN_SHA" "$HEAD_SHA" 2>> ../out/clone.log) || {
    say "stopped: the main named, $MAIN_SHA, and the head share no commit, so git joins nothing of the two"
    ended 96
  }
  [[ $parted != "$HEAD_SHA" ]] || {
    say "stopped: the main named, $MAIN_SHA, holds the head already, so there is nothing to join"
    ended 96
  }
  # A main behind where the head left main: its gate would judge
  # every landing since as the head's own. The first main past the
  # one named says it, since a head that holds a later one holds it.
  past=$(git rev-list --first-parent --reverse "$MAIN_SHA..refs/remotes/origin/main" 2>> ../out/clone.log) || past=
  past=${past%%$'\n'*}
  [[ -z $past ]] || ! git merge-base --is-ancestor "$past" "$HEAD_SHA" 2>> ../out/clone.log || {
    say "stopped: the head holds $past, a main past the one named, $MAIN_SHA, whose gate would judge main's own landings since as the head's: the join is with a main the head isn't on yet, as origin's main is"
    ended 96
  }
  # The gate that judges a join is the main named's, so that main is
  # held to run the lanes origin's main does: between the two main
  # moved nothing its own list of the files that decide what a lane
  # runs names, nor the list, each line asked of git as the gates ask
  # it (lanes_unmoved in gate-lists.sh). Whoever lays a run then
  # picks no main whose gate runs less than main's. Another of main's
  # judges may have moved since, one its list of what its gate judges
  # by names and the first leaves off: what such a judge judges, a
  # merged run judges again by the newer main's copy, so the join is
  # judged by the main named's all the same, and the result says
  # since which main a judge moved. A main that keeps no list of its
  # judges, or whose judges couldn't be read, has none said of it.
  # A merged run's rules are origin's main's own.
  if [[ -z $MERGED && $MAIN_SHA != "$main" ]]; then
    # What origin's main moved since the main named of the paths its
    # list `$1` names, and of the list, into `moved`, with `such` the
    # first on one line. It ends 1 where main keeps no such list or
    # one that names no path, and 2 where git couldn't say.
    moved_of() {
      local text line named=()
      moved=()
      such=
      text=$(git cat-file blob "$main:$1" 2>> ../out/clone.log) || return 1
      while IFS= read -r line; do
        line=${line#"${line%%[![:space:]]*}"}
        line=${line%"${line##*[![:space:]]}"}
        [[ -z $line || $line == \#* ]] || named+=(":(top,glob)$line")
      done <<< "$text"
      [[ ${#named[@]} -gt 0 ]] || return 1
      bare diff --name-only -z --no-renames "$MAIN_SHA" "$main" -- ":(top,literal)$1" "${named[@]}" \
        > "$T/moved" 2>> ../out/clone.log || return 2
      mapfile -d '' -t moved < "$T/moved"
      such=${moved[0]-}
      such=${such//[$'\n\t']/ }
      such=${such//[[:cntrl:]]/}
    }
    list=$PACKAGE/scripts/lanes-decided-by-main.txt
    moved_of "$list"
    case $? in
      0) ;;
      1)
        say "stopped: origin's main $main keeps no list of what decides a lane's run, $list, or one that names no path, so nothing says the main named, $MAIN_SHA, runs the lanes main does: the join is laid with origin's main itself"
        ended 96
        ;;
      *)
        say "stopped: what origin's main $main moved of what decides a lane's run since the main named, $MAIN_SHA, couldn't be read, out/clone.log may say why: the join is laid with origin's main itself"
        ended 96
        ;;
    esac
    if [[ ${#moved[@]} -gt 0 ]]; then
      say "stopped: since the main named, $MAIN_SHA, origin's main $main moved ${#moved[@]} path(s) that decide what a lane runs, such as ${such:0:160} ($list names them), so the main named's gate runs what main's no longer does: the join is laid again with origin's main"
      ended 96
    fi
    judges=$PACKAGE/scripts/judged-by-main.txt
    if moved_of "$judges" && [[ ${#moved[@]} -gt 0 ]]; then
      say "note: judge moved since: $MAIN_SHA: origin's main $main moved ${#moved[@]} path(s) its gate judges by, such as ${such:0:160} ($judges names them), and none that decides what a lane runs ($list names those), so the join is judged by the main named's gate all the same"
    fi
  fi
  [[ -n $MERGED ]] || before=$MAIN_SHA
fi

# Main's gate, as the clone's objects hold it. A net's main is the
# commit, and a join's gate's the main named. From a folder it is the
# folder's own tree that is laid, so ./gate holds main's scripts and
# nothing else, as from a top.
from=$main
[[ -z $NET ]] || from=$HEAD_SHA
[[ -z $MAIN_SHA || -n $MERGED ]] || from=$MAIN_SHA
laying=$from
[[ -z $PACKAGE || -z $from ]] || laying=$(package_tree "$from") || laying=
has_gate=
[[ -z $laying ]] || ! git cat-file -e "$laying:scripts/lent-check.sh" 2>> ../out/clone.log || has_gate=1
[[ -n $has_gate ]] || {
  say "stopped: main's ${from:-unread} holds no gate to judge with${PACKAGE:+ in its folder $PACKAGE}"
  ended 96
}
# That gate reads the package where its own word says, so the run is
# held to that word: one told another folder would install in one
# package and record its tree while main's gate judged another. The
# word is read as the text of its one line, which is how the gates'
# own tests write it; a word bash would read otherwise ends the run
# here, judging nothing.
reads=
if word=$(git cat-file blob "$laying:scripts/gate-objects.sh" 2>> ../out/clone.log); then
  reads=$(sed -n 's/^GATE_FOLDER=//p' <<< "$word" | head -n 1)
elif [[ -n $PACKAGE ]]; then
  say "stopped: main's ${from} holds no gate-objects.sh among its gate's scripts, so its gate reads no folder, and $TOLD the package is in $PACKAGE $TOLD_BY"
  ended 96
fi
[[ $reads == "$PACKAGE" ]] || {
  say "stopped: main's gate reads the package from '$(tr -d '\000-\037\177' <<< "$reads" | cut -c1-80)' (GATE_FOLDER in its gate-objects.sh), and $TOLD '$PACKAGE' $TOLD_BY"
  ended 96
}

# What stands in the head's place once the run has made it: the head
# itself, the join of the main named and the head, or what git makes
# of main and either.
stands=$HEAD_SHA
standing="the head"
# What a merged run that weighed nothing says to ask in its place: of
# a head, and of a join.
own_run="the head's own run, told no MERGED,"
again="the head is made again on main and run whole"

# The join of the main named and the head, checked out in the head's
# place, for a run told MAIN_SHA: a merged run then weighs what git
# makes of main and the join, as it weighs a head. It comes before the
# install, so a join git can't make pays for none and runs nothing of
# the head's. What git says is read whole, each word ended by a NUL:
# the tree, then each path that conflicts, whatever its name holds.
JOIN_PATHS_NAMED=200
join_tree=
if [[ -n $MAIN_SHA ]]; then
  # GIT_ATTR_SOURCE came in git 2.42, and an older git ignores it
  # unsaid, as merge-gate.sh says of its own: the head's attributes
  # would then shape the join.
  if [[ ! $version =~ ^git\ version\ ([0-9]+)\.([0-9]+) ]] ||
    ((BASH_REMATCH[1] < 2 || (BASH_REMATCH[1] == 2 && BASH_REMATCH[2] < 42))); then
    say "stopped: this machine's git, '${version:0:60}', can't keep attributes out of what it joins, which needs git 2.42: that is the machine's and no fault of the head, so the run is laid where git is newer"
    ended 96
  fi
  bare merge-tree --write-tree --name-only -z --no-messages "$MAIN_SHA" "$HEAD_SHA" \
    > "$T/join" 2>> ../out/clone.log
  rc=$?
  mapfile -d '' -t joining < "$T/join"
  join_tree=${joining[0]-}
  if [[ $rc == 1 ]]; then
    # A path is said once however many of its stages conflict, on one
    # line whatever its name holds, with no control character, and
    # by no process of its own: the head sets how many there are.
    paths=()
    prior=
    for path in "${joining[@]:1}"; do
      [[ ${#paths[@]} == 0 || $path != "$prior" ]] || continue
      prior=$path
      path=${path//[$'\n\t']/ }
      paths+=("${path//[[:cntrl:]]/}")
    done
    {
      printf '%s\n' "${paths[@]:0:JOIN_PATHS_NAMED}"
      [[ ${#paths[@]} -le $JOIN_PATHS_NAMED ]] || echo "more $((${#paths[@]} - JOIN_PATHS_NAMED))"
    } > ../out/conflict.txt
    such=${paths[0]-}
    say "stopped: git makes no one tree of main $MAIN_SHA and the head $HEAD_SHA, where ${#paths[@]} path(s) conflict, such as ${such:0:160}: out/conflict.txt names each, a line a path, and the head goes back to its writer to be made again on main"
    ended 94
  fi
  [[ $rc == 0 && ${#join_tree} == 40 && $join_tree != *[!0123456789abcdef]* ]] || {
    say "stopped: git couldn't make a tree of main $MAIN_SHA and the head (merge-tree ended $rc, and out/clone.log holds what it said): that is this machine's git or disk and no fault of the head, so the run is laid again as it is"
    ended 96
  }
  # The commit a gate judges, the same wherever it is made of the
  # same tree and parents: who made it and when are fixed, and nothing
  # signs it. It is the run's own, on no branch but the clone's.
  stands=$(bare commit-tree --no-gpg-sign "$join_tree" -p "$MAIN_SHA" -p "$HEAD_SHA" \
    -m "what git makes of main and the head" 2>> ../out/clone.log) || stands=none
  git checkout -q -B gate-run "$stands" >> ../out/clone.log 2>&1 || {
    say "stopped: the tree git makes of the two, $join_tree, couldn't be checked out, out/clone.log says why"
    ended 96
  }
  judging=$(package_tree "$stands") || {
    say "stopped: the tree git makes of the two, $join_tree, holds no folder $PACKAGE"
    ended 96
  }
  standing="what git made of the main named and the head"
  own_run="the join's own run, told this MAIN_SHA and no MERGED,"
  again="the head is joined with origin's main as it now is and run whole, by a run told that main as MAIN_SHA, or made again on it"
  say "join: what git makes of main $MAIN_SHA and the head $HEAD_SHA is the tree $join_tree, which stands as the commit $stands"
fi

# What git makes of main and the head, checked out in the head's
# place, for a run told MERGED. Each refusal comes before the install,
# so a run that could weigh nothing pays for none. A path both moved
# is refused even where the two wrote it alike, since which gate
# judged the file that lands is then no longer said by its path. And
# what git made is held to the same: each path of the package in it
# is as main holds it or as the head does, so a file git carried over
# the package's edge, or wrote of both by a road the lists don't show,
# is refused too. A list that couldn't be made is no empty list: the
# run ends there. Told a main to join the head with, the head it
# weighs is that join, and its line names the join's commit.
weighed=$stands
# How many paths the tests speak for, and how many test files that
# failed, the result names, a line each.
BY_TESTS_NAMED=200
by_tests=()
if [[ -n $MERGED ]]; then
  ruled_by=$(git rev-parse --verify --quiet "$laying:scripts/merged-rules.sh" 2>> ../out/clone.log) || {
    say "stopped: main's ${from} holds no scripts/merged-rules.sh among its gate's scripts, so it has no rules to run over a merged tree: $again"
    ended 96
  }
  parted=$(bare merge-base "$main" HEAD 2>> ../out/clone.log) || {
    say "stopped: origin's main $main and the head share no commit, so the head left main nowhere and nothing was weighed"
    ended 96
  }
  was=$(package_tree "$parted") || was=
  theirs=$(package_tree "$main") || theirs=
  [[ $theirs != "$was" ]] || {
    say "stopped: origin's main $main holds the package as the head left it, so nothing was made of two: $own_run is the one to ask"
    ended 96
  }
  # Every path of the package that differs between `$1` and `$2`, into
  # `$3`, a move read as a path gone and a path come.
  differ() {
    bare diff --name-only -z --no-renames "$1" "$2" -- "${PACKAGE:-.}" > "$3.unsorted" 2>> ../out/clone.log &&
      LC_ALL=C sort -z "$3.unsorted" > "$3" 2>> ../out/clone.log
  }
  # The paths of list `$1`: `shared` counts them and `such` is the
  # first, on one line whatever its name holds.
  counted() {
    mapfile -d '' -t paths < "$1" || return
    shared=${#paths[@]}
    such=$(plain <<< "${paths[0]-}") || return
    such=${such//[$'\n\t']/ }
  }
  # The paths lists `$1` and `$2` share, into `$3`, and those of `$1`
  # that `$2` doesn't hold, each counted.
  alike() { LC_ALL=C comm -z -12 "$1" "$2" > "$3" 2>> ../out/clone.log && counted "$3"; }
  apart() { LC_ALL=C comm -z -23 "$1" "$2" > "$3" 2>> ../out/clone.log && counted "$3"; }
  # What main moved that a list of main's own names, into `$1`: the
  # list `$2` among its scripts, each line a path under the package
  # as git reads a glob pathspec, which gives what it names to `$3`,
  # the rules or the tests, and nothing under the folder `$4` of the
  # package where one is said. A line that could name a path outside
  # the package (one opening with `/`, `:`, `!` or `^`, or holding
  # `..` as a part) leaves the whole list unread, as
  # judged-by-main.txt is written. The list is main's copy, never the
  # head's, and a main that keeps none gives nothing by it.
  by_list() {
    local text line named=() list=scripts/$2
    : > "$1" || return
    text=$(git cat-file blob "$laying:$list" 2>> ../out/clone.log) || return 0
    while IFS= read -r line; do
      line=${line#"${line%%[![:space:]]*}"}
      line=${line%"${line##*[![:space:]]}"}
      [[ -n $line && $line != \#* ]] || continue
      if [[ $line == [/:!^]* || /$line/ == */../* ]]; then
        say "unlisted: main's $list holds the line ${line:0:160}, no path under the package since it opens with /, :, ! or ^ or holds .. as a part, so the list gives the $3 nothing"
        return 0
      fi
      named+=(":(top,glob)${PACKAGE:+$PACKAGE/}$line")
    done <<< "$text"
    # A pathspec that only leaves out names every other path, so the
    # folder is left out only of what a line names.
    [[ ${#named[@]} -gt 0 ]] || return 0
    [[ -z ${4-} ]] || named+=(":(top,exclude)${PACKAGE:+$PACKAGE/}$4")
    bare diff --name-only -z --no-renames "$parted" "$main" -- "${named[@]}" > "$1.unsorted" 2>> ../out/clone.log &&
      LC_ALL=C sort -z "$1.unsorted" > "$1" 2>> ../out/clone.log
  }
  unread() {
    say "stopped: what origin's main $main and the head each moved of the package couldn't be read, out/clone.log may say why, so nothing was weighed"
    ended 96
  }
  { differ "$parted" "$main" "$T/main" && differ "$parted" HEAD "$T/head" && alike "$T/main" "$T/head" "$T/both"; } || unread
  # A path both moved that main's list names is the rules' to speak
  # for, where git joins the two: a README.md and a list under
  # tests/package are read by the package's rules alone, which run
  # whole over the join.
  { by_list "$T/listed" both-moved-by-rules.txt rules && alike "$T/both" "$T/listed" "$T/by-rules"; } || unread
  by_rules=("${paths[@]}")
  # A path both moved that main's second list names is its tests' to
  # speak for: a file a test imports, judged by the tests that load
  # it (its header says what that gives up), each run over the join once the
  # rules have passed there. A path the rules' list names is the
  # rules' all the same, and tests/package is given to no test: a
  # rule both moved is a judge two changes wrote. Any other path
  # both moved ends the run.
  { by_list "$T/tested" both-moved-by-tests.txt tests tests/package && alike "$T/both" "$T/tested" "$T/named-tests" && apart "$T/named-tests" "$T/by-rules" "$T/by-tests"; } || unread
  by_tests=("${paths[@]}")
  { cat "$T/by-rules" "$T/by-tests" > "$T/spoken.unsorted" && LC_ALL=C sort -z "$T/spoken.unsorted" > "$T/spoken" && apart "$T/both" "$T/spoken" "$T/unspoken"; } 2>> ../out/clone.log || unread
  [[ $shared == 0 ]] || {
    say "stopped: origin's main $main and the head both moved $shared path(s) of the package since the head left main at $parted, such as ${such:0:160}, and the rules alone don't speak for a file two changes made: $again"
    ended 96
  }
  made=$(bare merge-tree --write-tree "$main" HEAD 2>> ../out/clone.log)
  rc=$?
  [[ $rc == 0 ]] || {
    echo "$made" >> ../out/clone.log
    if [[ $rc == 1 ]]; then
      say "stopped: git makes no one tree of origin's main $main and the head (merge-tree ended $rc, and out/clone.log holds what it said), so there is nothing to weigh: $again"
    else
      say "stopped: git couldn't make a tree of origin's main $main and the head (merge-tree ended $rc, and out/clone.log holds what it said): that is this machine's git or disk and no fault of the head, so the run is laid again as it is"
    fi
    ended 96
  }
  made=${made%%$'\n'*}
  # A path the rules or its tests speak for is as neither left it
  # wherever git joined what the two wrote, so those are passed over
  # here.
  { differ "$main" "$made" "$T/of-main" && differ "$weighed" "$made" "$T/of-head" && alike "$T/of-main" "$T/of-head" "$T/of-neither" && apart "$T/of-neither" "$T/spoken" "$T/neither"; } || unread
  [[ $shared == 0 ]] || {
    say "stopped: what git makes of origin's main $main and the head holds $shared path(s) of the package as neither left them, such as ${such:0:160}, as where one moved a file over the package's edge and the other wrote to it: $again"
    ended 96
  }
  # A commit of the run's own, signed by nobody and pushed nowhere:
  # the rules read the checkout's git, and a tree alone is no checkout.
  stands=$(GIT_AUTHOR_NAME=hgate-run GIT_AUTHOR_EMAIL=hgate-run@localhost \
    GIT_COMMITTER_NAME=hgate-run GIT_COMMITTER_EMAIL=hgate-run@localhost \
    git commit-tree --no-gpg-sign "$made" -p "$main" -p "$weighed" \
    -m "what git makes of main and the head" 2>> ../out/clone.log) || stands=none
  git checkout -q --detach "$stands" >> ../out/clone.log 2>&1 || {
    say "stopped: the tree git makes of the two, $made, couldn't be checked out, out/clone.log says why"
    ended 96
  }
  judging=$(package_tree "$stands") || {
    say "stopped: the tree git makes of the two, $made, holds no folder $PACKAGE"
    ended 96
  }
  standing="what git made of main and $standing"
  say "merged: what git makes of origin's main $main and the head, which left main at $parted, is the tree $made"
  # Which paths passed by the list, so the repository's gate can say it.
  if [[ ${#by_rules[@]} -gt 0 ]]; then
    say "merged: origin's main $main and the head both moved ${#by_rules[@]} path(s) that main's scripts/both-moved-by-rules.txt gives to the rules alone, each on a line below"
    for path in "${by_rules[@]:0:40}"; do
      path=$(plain <<< "$path")
      path=${path//[$'\n\t']/ }
      say "by-rules ${path:0:300}"
    done
    [[ ${#by_rules[@]} -le 40 ]] || say "by-rules and $((${#by_rules[@]} - 40)) more"
  fi
  if [[ ${#by_tests[@]} -gt 0 ]]; then
    say "merged: origin's main $main and the head both moved ${#by_tests[@]} path(s) that main's scripts/both-moved-by-tests.txt gives to the tests that reach them, each on a line below"
    for path in "${by_tests[@]:0:BY_TESTS_NAMED}"; do
      path=$(plain <<< "$path")
      path=${path//[$'\n\t']/ }
      say "by-tests ${path:0:300}"
    done
    [[ ${#by_tests[@]} -le $BY_TESTS_NAMED ]] || say "by-tests and $((${#by_tests[@]} - BY_TESTS_NAMED)) more"
  fi
fi

# None of the head's own scripts run here, and main's gate isn't laid
# yet for one to reach (gate-there-run.sh). Nor is its pnpmfile
# loaded, or a pnpm its pin names fetched: either is the head's code,
# run where a process it left could write the gate before its first
# sum. The cost: a head that needs a pnpmfile to install, or pins
# another pnpm than this machine's, ends 95 and can't be judged by a
# kept run, so a head that moves the pin waits on the machine's pnpm;
# the harness holds no pnpmfile. The install is the package's
# install, so it runs where the package is, and not at all for a
# landing that brought no package of its own.
if [[ -n $unmoved && -n $SINCE_JUDGED ]]; then
  say "part install skipped: $PACKAGE is as $based left it"
elif [[ -n $unmoved ]]; then
  say "part install skipped: the landing moved nothing under $PACKAGE"
else
  (cd "./$PACKAGE" && pnpm install --frozen-lockfile --ignore-scripts --ignore-pnpmfile --pm-on-fail=error) > ../out/install.log 2>&1
  rc=$?
  say "part install rc=$rc"
  [[ $rc == 0 ]] || {
    # A lockfile git joined of two sides is one neither wrote, and
    # only the head's writer mends it.
    joined_of=
    [[ -z $MAIN_SHA ]] || joined_of=". What was installed is what git made of the main named and the head: where the head's own run installs, a lockfile joined of the two is the likely cause, and the head is made again on main"
    say "stopped: the install failed, out/install.log's end says why. It loads no pnpmfile and takes no pnpm but this machine's, so a head that needs a pnpmfile or pins another pnpm can't install here$joined_of"
    ended 95
  }
fi
# The gate judges whatever the checkout stands at, so it is read again.
at=$(git rev-parse HEAD)
[[ $at == "$stands" ]] || {
  say "stopped: the install left the checkout at $at, which isn't $standing"
  ended 96
}

# Main's gate, laid apart from the checkout, where nothing lay: the
# run removed any gate at its start, so one here now is the install's
# doing, and what it held would be summed as main's.
mkdir ../gate 2>> ../out/clone.log || {
  if [[ -e ../gate || -L ../gate ]]; then
    say "stopped: a gate lay beside the clone before main's was laid, which only the install could have made, so main's wasn't laid over it and nothing was judged"
  else
    say "stopped: main's ${from}'s gate couldn't be laid, out/clone.log says why"
  fi
  ended 96
}
git archive "$laying" scripts 2>> ../out/clone.log | tar -x -C ../gate 2>> ../out/clone.log
gate=$here/gate/scripts
[[ -f $gate/lent-check.sh ]] || {
  say "stopped: main's ${from}'s gate couldn't be laid, out/clone.log says why"
  ended 96
}
# One sum over every file laid, by its name and what it holds.
gate_sum() {
  (cd "$here/gate" && find . -type f -print0 | sort -z | xargs -0 sha256sum | sha256sum | cut -c1-16)
}
laid=$(gate_sum)
say "gate ${from}'s own, laid apart from the checkout, sum $laid"
# The rules a merged run starts are the copy git names in its line,
# so one cut short as it was laid runs nothing.
[[ -z $MERGED ]] || laid_rules=$(git hash-object --no-filters "$gate/merged-rules.sh" 2>> ../out/clone.log) || laid_rules=
[[ -z $MERGED || ${laid_rules-} == "$ruled_by" ]] || {
  say "stopped: main's ${from}'s rules weren't laid as main holds them, which git names $ruled_by, out/clone.log may say why"
  ended 96
}

# Tells main's judged-main.sh `$@`, where main holds one, and says how
# that ended.
judged() {
  [[ -f $gate/judged-main.sh ]] || return 0
  JUDGED_MAIN_REMOTE=$ORIGIN bash "$gate/judged-main.sh" "$@" >> "$here/out/judged.log" 2>&1
  say "judged: $* rc=$?"
}
# A merged tree is no main, and no run of one moves or records any.
[[ -n $MERGED ]] || judged move

# A landing that moved nothing under the folder brought no package of
# its own. It is done with only where the judged ref, as it now
# stands, names a main that holds the same tree in the folder: the
# ref is moved only to a main whose tree a run recorded as passing,
# so the package this main holds is then a judged one, whichever main
# it was judged at. The ref is written by whoever may push to origin,
# so what it names is held to main's first parents, as a follower
# holds it, and main is read again where the ref names a landing made
# since the clone.
#
# A net told SINCE_JUDGED read the ref as it began and holds the
# folder as the main it named does: that tree is one a run passed, so
# it is recorded since that main, by which the ref steps to this one.
if [[ -n $unmoved && -n $SINCE_JUDGED ]]; then
  say "net: main $HEAD_SHA holds under $PACKAGE the tree $judging, as $before does, the main the judged ref named as the run began, so nothing new was judged"
  judged record "$judging" "$before"
  judged move
  ended 0
fi
if [[ -n $unmoved ]]; then
  names=
  [[ ! -f $gate/judged-main.sh ]] ||
    names=$(JUDGED_MAIN_REMOTE=$ORIGIN bash "$gate/judged-main.sh" read 2>> "$here/out/judged.log" | tail -n 1)
  [[ $names =~ ^[0-9a-f]{40}$ ]] || names=
  holds=
  among=
  if [[ -z $names ]]; then
    said="no main, or couldn't be read (out/judged.log says which)"
  else
    if named_on_main "$names"; then
      among=1
      holds=$(package_tree "$names")
      said="$names, which holds ${holds:-no folder} there, not this main's $judging"
    else
      said="$names, which isn't among main's first parents"
    fi
  fi
  if [[ -n $holds && $holds == "$judging" ]]; then
    say "net: main $HEAD_SHA moved nothing under $PACKAGE, and the judged ref names $names, which holds the same tree there, $judging, so nothing new was judged"
    ended 0
  fi
  # Whose net to ask. The ref steps over no main no run judged, so a
  # ref behind this main waits on the first main ahead of it that
  # moved the folder, which may be an earlier one than the folder's
  # last mover; a main between them that moved nothing there has a
  # net that judges nothing. Only a ref found among main's first
  # parents is read so, and one that isn't behind this main has no
  # such main among this main's own parents: the last mover is then
  # all there is to name. The log holds what the move said, which is
  # why the ref stayed only where it moved nothing.
  next=
  if [[ -n $among ]]; then
    next=$(git rev-list --first-parent --reverse "$names..$HEAD_SHA" -- "$PACKAGE" 2>> ../out/clone.log)
    next=${next%%$'\n'*}
  fi
  if [[ -n $next ]]; then
    ask="The first main ahead of the ref that moved the folder is $next: where its net is running still, ask this one again once it has ended, and otherwise its net is the one to ask; out/judged.log says what this run's move did with the ref"
  else
    last=$(git rev-list -1 --first-parent "$HEAD_SHA" -- "$PACKAGE" 2>> ../out/clone.log)
    ask="The main that last moved the folder is ${last:-unread}: where its net is running still, ask this one again once it has ended, and otherwise its net is the one to ask"
  fi
  say "stopped: main $HEAD_SHA moved nothing under $PACKAGE, so it has no package of its own to judge, and the judged ref names $said. $ask"
  ended 96
fi

# A net and a join are each judged against a main that origin's main
# may have moved past, and the gate asks origin for main.
if [[ -n $before ]]; then
  git clone --quiet --bare . ../before.git >> ../out/clone.log 2>&1 || {
    say "stopped: no bare copy of the clone could be made"
    ended 96
  }
  git -C ../before.git update-ref refs/heads/main "$before"
  git -C ../before.git config uploadpack.allowAnySHA1InWant true
  git remote set-url origin "$here/before.git"
  git update-ref refs/remotes/origin/main "$before"
  if [[ -n $SINCE_JUDGED ]]; then
    behind=$(git rev-list --count --first-parent "$before..$HEAD_SHA" 2>> ../out/clone.log) || behind=unread
    say "net: main $HEAD_SHA judged against $before, the main the judged ref named as the run began, $behind landing(s) behind it"
  elif [[ -n $NET ]]; then
    say "net: main $HEAD_SHA judged against the main before it, $before"
  fi
fi

# A run told MERGED ends here, as main's rules ended over the tree:
# main's copy, run in the package of the checkout git's tree stands
# in. The gate's sum is taken again as it is after a check, and the
# line is left only by a run that ends 0, so none is read of a tree
# the rules failed or of rules that were written to as they ran. Rules
# that end 0 and never say they passed end the run 90, as a check that
# left no word of what it ran does: what decides is their end and the
# sum, and the `merged-rules: ` lines the result carries are picked
# from a log the tree's own code writes to as well. A file under the
# line's name is taken out before the rules run and after any end but
# 0, so one the tree's code wrote doesn't outlast the run.
#
# Between the rules and the sum come the tests of the paths both
# moved that main's list gives to them, where the rules passed: every
# test that imports such a path, and the path itself where it is a
# test, run by vitest over the same checkout, in the lanes the rules
# run tests/package in and with no count of process files to run at
# once, as they do. What decides is vitest's end. Its report of which
# files ran is read too, since it ends 0 where it ran none. A test
# that ran no case, as a host's does with no runtime, main's
# related-host.sh runs again on the hosts' where the room holds one
# and writes into the report. A run that left no report, that found
# no test, in which a test ran no case there either, or that found no
# test in a path that is itself one (one of the browser's lane), ends
# 90, having judged less than it was given.
# A helper no test imports is not told from one a test does, where
# both moved one of each: vitest says which files ran and not which
# path led to each. The report is written beside the tree's own
# code, as the rules' log is.
#
# Where the rules passed and the list gives the tests no path both
# moved, the run runs none and says so, on a line that opens
# `related: ` as every word of this step does. Until 18 December it
# said nothing there, and a result with no such line read the same
# whether no test was owed or the run never came to this step.
if [[ -n $MERGED ]]; then
  line=../out/merged-${weighed:0:8}.log
  rm -f "$line"
  began=$(clock)
  (cd "./$PACKAGE" && bash "$gate/merged-rules.sh") > ../out/rules.log 2>&1
  worst=$?
  ending=$(clock)
  say "part rules rc=$worst began $began ended $ending"
  found="out/rules.log says what the rules found"
  # The files vitest's report at `$1` says it ran, each ended by a
  # NUL: how it ended (`passed`, `failed`, or `skipped` where no case
  # of it ran), a space, and its path from the checkout's top, which
  # vitest may name through a link or as the folder it links to.
  ran_of() {
    node -e '
      const { readFileSync, realpathSync } = require("node:fs");
      const [report, through] = process.argv.slice(1);
      const tops = [through, realpathSync(through) + "/"];
      const said = JSON.parse(readFileSync(report, "utf8"));
      if (!Array.isArray(said.testResults)) process.exit(1);
      for (const file of said.testResults) {
        const cases = file.assertionResults;
        if (typeof file.name !== "string" || !Array.isArray(cases)) process.exit(1);
        const ended = (how) => cases.some((one) => one.status === how);
        const broke = ended("failed") || file.status === "failed";
        const how = broke ? "failed" : ended("passed") ? "passed" : "skipped";
        const top = tops.find((one) => file.name.startsWith(one)) ?? "";
        const name = file.name.slice(top.length);
        process.stdout.write(how + " " + name + "\0");
      }' "$1" "$here/work/"
  }
  # Whether `$1` is among the words after it.
  among() {
    local one=$1 other
    shift
    for other in "$@"; do [[ $other != "$one" ]] || return 0; done
    return 1
  }
  # Says each path after `$1` on a line of the result that opens with
  # it, the first BY_TESTS_NAMED of them and how many more there are.
  each_said() {
    local opens=$1 path
    shift
    for path in "${@:1:BY_TESTS_NAMED}"; do
      path=$(plain <<< "$path")
      path=${path//[$'\n\t']/ }
      say "$opens ${path:0:300}"
    done
    [[ $# -le $BY_TESTS_NAMED ]] || say "$opens and $(($# - BY_TESTS_NAMED)) more"
  }
  # How many test files passed over the paths the tests speak for:
  # empty where the run ran none, having none to speak for.
  tested=
  if [[ $worst == 0 && ${#by_tests[@]} -gt 0 ]] && grep -q "^merged-rules: passed: " ../out/rules.log; then
    found="out/related.log says what the tests found"
    reaching=()
    for path in "${by_tests[@]}"; do
      [[ ! -f $here/work/$path ]] || reaching+=("$here/work/$path")
    done
    rm -rf ../out/related.json ../out/related.log
    if [[ ${#reaching[@]} == 0 ]]; then
      say "related: what git made of the two holds none of the ${#by_tests[@]} path(s) main's scripts/both-moved-by-tests.txt gives to the tests that reach them, both having taken each away, so no test had a file to run over, the line can count none and none is left: $again"
      worst=90
    else
      began=$(clock)
      (cd "./$PACKAGE" && env -u PI_HOST_WORKERS pnpm exec vitest related --run \
        --project unit --project process --reporter=default --reporter=json \
        --outputFile.json="$here/out/related.json" "${reaching[@]}") > ../out/related.log 2>&1
      worst=$?
      ending=$(clock)
      say "part related rc=$worst began $began ended $ending"
      if [[ $worst == 0 && -s $gate/related-host.sh ]]; then
        # Main's own gate file runs the host's tests among them that
        # ran no case, and says in the result what it did.
        (cd "./$PACKAGE" && HGATE_RUNTIME=$RUNTIME HGATE_RESULT=$R bash "$gate/related-host.sh" "$here/out/related.json") >> ../out/related.log 2>&1
        worst=$?
      fi
      passed=()
      failed=()
      unrun=()
      unsaid=
      if [[ -f ../out/related.json && ! -L ../out/related.json ]] && ran_of ../out/related.json > "$T/ran" 2>> ../out/clone.log; then
        while IFS= read -r -d '' one; do
          case $one in
            passed\ *) passed+=("${one#passed }") ;;
            failed\ *) failed+=("${one#failed }") ;;
            skipped\ *) unrun+=("${one#skipped }") ;;
            *) ;;
          esac
        done < "$T/ran"
      else
        unsaid=1
      fi
      # A path that is itself a test, and that the report doesn't name.
      # Both lanes take a test by the ending `.test.ts` alone, so one
      # named as a test under another ending is in neither.
      unreached=()
      for path in "${by_tests[@]}"; do
        [[ ${path##*/} == *.test.* && -f $here/work/$path ]] || continue
        among "$path" "${passed[@]}" "${failed[@]}" "${unrun[@]}" || unreached+=("$path")
      done
      each_said related-failed "${failed[@]}"
      if [[ $worst != 0 && ${#failed[@]} == 0 ]]; then
        say "related: vitest ended $worst over what git made of the two and its report names no test file that failed, as where an error rose outside every case or it couldn't start: out/related.log says which, and the run is laid again where the machine failed it, else $again"
      elif [[ $worst != 0 ]]; then
        say "related: vitest ended $worst over what git made of the two, where ${#failed[@]} test file(s) that reach a path both moved failed, each on a line above opening 'related-failed ', and out/related.log says how: what the two changes make of those files together is broken, so $again"
      elif [[ ${#failed[@]} -gt 0 ]]; then
        # The report is the closer word of the two: an end of 0 beside
        # a file it names as failed is no pass.
        say "related: vitest ended 0 and its report names ${#failed[@]} test file(s) that reach a path both moved as failed, each on a line above opening 'related-failed ', so its end isn't taken for a pass and no line is left: out/related.log says how they failed, and $again"
        worst=90
      elif [[ -n $unsaid ]]; then
        say "related: vitest ended 0 and left no report of which tests ran (out/related.json), so what ran isn't known and no line is left: out/related.log says what it said, and the run is laid again as it is"
        worst=90
      elif [[ ${#unrun[@]} -gt 0 || ${#unreached[@]} -gt 0 ]]; then
        each_said related-unrun "${unrun[@]}"
        [[ ${#unrun[@]} == 0 ]] ||
          say "related: ${#unrun[@]} test file(s) that reach a path both moved ran no case over what git made of the two, each on a line above opening 'related-unrun ', as a host's runs none with no runtime to run on, so they judged nothing of it and no line is left: $again"
        each_said by-tests-unreached "${unreached[@]}"
        [[ ${#unreached[@]} == 0 ]] ||
          say "related: ${#unreached[@]} path(s) both moved are tests that vitest ran in neither lane, each on a line above opening 'by-tests-unreached ', as one of the browser's lane is, so nothing judged them and no line is left: $again"
        worst=90
      elif [[ ${#passed[@]} == 0 ]]; then
        say "related: vitest found no test that reaches any of the ${#by_tests[@]} path(s) both moved, so nothing judged a file two changes made and no line is left: $again"
        worst=90
      else
        say "related: ${#passed[@]} test file(s) that reach the ${#by_tests[@]} path(s) both moved passed over what git made of the two"
        tested=${#passed[@]}
      fi
    fi
  elif [[ $worst == 0 ]] && grep -q "^merged-rules: passed: " ../out/rules.log; then
    # The rules passed and no path is the tests': said, so a reader of
    # the result tells a run that owed no test from one that never
    # came this far, which says nothing opening `related: `.
    say "related: main's rules passed and no path both moved is one main's scripts/both-moved-by-tests.txt gives to the tests that reach it, so no test was owed a run over what git made of the two and none ran"
  fi
  after=$(gate_sum)
  awk '/^merged-rules: /{said[n++]=substr($0,1,300)} END{for(i=(n>40?n-40:0);i<n;i++)print said[i]}' ../out/rules.log > "$T/said"
  plain < "$T/said" >> "$R"
  load=$(cut -d' ' -f1-3 /proc/loadavg 2> /dev/null) || load=
  say "tree $judging main $main load $load"
  [[ -z $PACKAGE ]] || say "package $PACKAGE, whose tree $judging is in what git makes of the two, $made"
  git status --short > "$T/dirty" 2>> ../out/clone.log
  dirty=$(wc -l < "$T/dirty") || dirty=
  stood=$(git rev-parse HEAD) || stood=
  say "left $dirty changed files in the clone at $stood"
  if [[ $after != "$laid" ]]; then
    say "gate CHANGED while the rules ran, from sum $laid to $after, so what judged wasn't main's alone"
    worst=97
  fi
  if [[ $worst == 0 ]] && ! grep -q "^merged-rules: passed: " ../out/rules.log; then
    say "merged: the rules ended 0 and said no line opening 'merged-rules: passed: ', so what they ran isn't known and no line is left"
    worst=90
  fi
  if [[ $worst == 0 ]]; then
    # Moved over the line's name from one of its own (-T: into no folder),
    # so a link the tree's code laid there is replaced, not written through.
    new=$(mktemp ../out/merged.XXXXXX) || new=
    # The tests' own line, which a run that ran none doesn't write.
    counted=
    [[ -z $tested ]] || counted="tests $tested rc=0"$'\n'
    if [[ -n $new ]] && printf 'head %s main %s merged %s\nrules %s\n%src=0\n' "$weighed" "$main" "$judging" "$ruled_by" "$counted" > "$new" && mv -fT "$new" "$line" && [[ -f $line && ! -L $line ]]; then
      say "merged-${weighed:0:8}.log: head $weighed main $main merged $judging rules $ruled_by${tested:+ tests $tested}"
    else
      [[ -z $new ]] || rm -f "$new"
      say "merged: the line couldn't be written in out/, so the run ends 1 though the rules passed"
      worst=1
    fi
  fi
  if [[ $worst != 0 ]]; then
    rm -f "$line"
    if [[ -e $line || -L $line ]]; then
      say "merged: a file under the line's name lies in out/ still, which the run didn't write and couldn't take out, though the run ends $worst"
    elif [[ $worst != 90 ]]; then
      say "merged: no line left in out/, since the run ends $worst; $found"
    fi
  fi
  ended "$worst"
fi

# The hosts' runtime: the machine's own link, else the one named,
# brought where the machine doesn't hold it. One the run was handed
# from outside is no word on what was found here.
link=${XDG_STATE_HOME:-$HOME/.local/state}/pi-host/runtime
rt=$(readlink -f "$link" 2> /dev/null)
if [[ -z $rt || ! -e $rt ]] && [[ -n $RUNTIME ]]; then
  [[ -e $RUNTIME ]] || nix-store -r "$RUNTIME" > ../out/runtime.log 2>&1
  rt=$RUNTIME
fi
if [[ -n $rt && -e $rt ]]; then
  export PI_HOST_RUNTIME=$rt
  say "runtime $rt"
else
  unset PI_HOST_RUNTIME
  why="this machine's link names none"
  [[ -z $RUNTIME ]] || why="$why, and $RUNTIME couldn't be brought (out/runtime.log says why)"
  say "runtime MISSING: $why, so the gate refuses a change pi hosts run"
fi

# The check: main's gate at this commit, against main. Its logs are
# this run's own: what an earlier run left at the commit is no word on
# this one. It is told it is judging, so a gate that finds itself on no
# cloud machine refuses, where it would ask one that reads another
# origin (gate-there.sh).
#
# The pass. Where the package is a folder of another repository, that
# repository's own gate lets a head merge only on a pass main's gate
# wrote, in a folder whoever ran the gate named to it by its whole
# path (HARNESS_GATE_OUT in gate-objects.sh). The run names ./out, so
# the gate's gate-HEAD8.log and the rc.txt beside it come back with
# everything else the run leaves, as the gate left them, and are read
# wherever that folder is carried. What the gate takes out of the
# folder as it begins bears those two names alone, which nothing else
# the run leaves there does. A net judges a main that has landed and
# asks for none, and a package at its repository's top has no such
# gate above it.
pass=
[[ -n $NET || -z $PACKAGE ]] || pass=$here/out
unsaid=()
G=${XDG_STATE_HOME:-$HOME/.local/state}/pi/agentic-harness.pi/merge-gate/here/$stands
rm -f "$G".lent-check.log "$G".test-host*.log
began=$(clock)
HARNESS_GATE_OUT=$pass GATE_THERE_JUDGING=1 bash "$gate/lent-check.sh" > ../out/gate.log 2>&1
check=$?
say "part check rc=$check began $began ended $(clock)"
after=$(gate_sum)
grep -E "^(merge-gate|lent-check-gate|host-gate|✕)" ../out/gate.log | tail -n 40 | plain | cut -c1-300 >> "$R"
counts() { grep -E "$1" "$2" | tail -n 8 | plain | cut -c1-160 | tr -s ' ' | tr '\n' ';'; }
if [[ -f $G.lent-check.log ]]; then
  say "check counts: $(counts "Test Files|Tests  " "$G.lent-check.log")"
  grep -nE "^ FAIL|^ +× " "$G.lent-check.log" | cut -c1-300 > ../out/check-failed.txt
  tail -n 300 "$G.lent-check.log" > ../out/check-tail.log
else
  say "check counts: none, the check's own log wasn't written"
  [[ $check != 0 ]] || unsaid+=("the check ended 0 and left no log of what it ran")
fi

# test:host: run by the gate where the change touches what hosts run,
# and not owed where the gate's own line says no host runs what
# changed. A gate that passed and said neither judged less than the
# whole, which is said and ends 90.
log=$G.test-host.log
if [[ -f $log ]]; then
  say "part test-host ran in the gate"
  say "test-host counts: $(counts "Test Files|Tests  |Duration" "$log")"
  grep -E "^ (✓|❯|×|↓) \|process\| tests/host/(parity|soak)" "$log" | tail -n 20 | plain | cut -c1-160 >> "$R"
  grep -nE "^ FAIL|^ +× " "$log" | cut -c1-300 > ../out/test-host-failed.txt
  tail -n 300 "$log" > ../out/test-host-tail.log
  # What each case asked twice failed with at its first asking, whole,
  # as the run's reporter said it (tests/host/end-to-end/support/
  # every-case-ran.mts): its block's first line, then every indented
  # line under it. The tail keeps the run's last lines alone, and the
  # line that names such a case keeps 160 characters of its failure.
  awk '
    /^pnpm test:host kept what [0-9]+ first asking\(s\) failed with, whole:$/ {
      on = 1; print; next
    }
    on && /^  / { print; next }
    { on = 0 }
  ' "$log" > ../out/test-host-asked-twice.txt
elif grep -q "^host-gate: .* touches nothing pi hosts run, so test:host isn't needed" ../out/gate.log; then
  say "part test-host not owed: the gate found no host runs what changed"
elif [[ $check != 0 ]]; then
  say "part test-host skipped: the check failed before it"
else
  say "part test-host unsaid: the gate neither ran it nor said none was owed"
  unsaid+=("test:host, as said above")
fi
# What the gate asked twice, and what failed once: read, never judged here.
logs=("$G".test-host*.log)
[[ -e ${logs[0]} ]] || logs=()
say "host logs ${#logs[@]} asked-twice-lines $(cat ${logs[@]+"${logs[@]}"} ../out/gate.log 2> /dev/null | grep -ci "asked twice")"
say "asked-twice record lines $(wc -l < "${XDG_STATE_HOME:-$HOME/.local/state}/pi/agentic-harness.pi/merge-gate/asked-twice.log" 2> /dev/null || echo none)"
if [[ -f $G.lent-check.log ]]; then
  say "failed-once $(grep -c "failed once" "$G.lent-check.log") running-again $(grep -c "running again" "$G.lent-check.log") $(counts "Duration" "$G.lent-check.log")"
fi
say "tree $judging main $(git rev-parse refs/remotes/origin/main) load $(cut -d' ' -f1-3 /proc/loadavg 2> /dev/null)"
[[ -z $PACKAGE ]] || say "package $PACKAGE, whose tree that is, in the commit's whole tree $(git rev-parse 'HEAD^{tree}')"
say "left $(git status --short | wc -l) changed files in the clone at $(git rev-parse HEAD)"

worst=$check
for what in ${unsaid[@]+"${unsaid[@]}"}; do
  say "unsaid: $what, so this run alone doesn't stand for the whole gate"
  worst=90
done
if [[ $after != "$laid" ]]; then
  say "gate CHANGED while the check ran, from sum $laid to $after, so what judged wasn't main's alone"
  worst=97
fi
# The pass, said once the run's own end is known, since whoever reads
# the folder reads the gate's log alone and nothing of this result:
# a log left by a check that then failed, by a gate that judged less
# than the whole or by one written to while it ran would let a head
# merge on a run that says it shouldn't. So a run that ends other
# than 0 takes out of out/ whatever lies there under a pass's names,
# and says how many; one that ends 0 says the pass by its first
# line where the gate closed it on rc=0, how the log ends where it
# lies there closed on anything else, or that the gate left none.
if [[ -n $pass ]]; then
  left=$pass/gate-${stands:0:8}.log
  # Each read alone, so none fails unseen inside another: a log that
  # isn't there, or can't be read, has no first line and no end. The
  # end is read as the repository's own gate reads it (`ended` in
  # tools/merge-net/src/ready/writers.rs), the last line that opens
  # rc= with the space about it gone, whatever follows it: a run
  # that read the last line whole said none of a log whose end that
  # gate takes. Three ways the two still part, on logs main's gate
  # doesn't write: the space taken here is the five characters named
  # and no other, whatever the machine's locale, where that gate
  # takes every space Unicode names; a NUL is dropped here and kept
  # there; and a log that isn't UTF-8 is none to that gate.
  #
  # The log is the head's to write, so the read costs by its length
  # and no more: the space before a line is measured by one match
  # and cut by its count, and the space after is only looked for,
  # never cut from a whole line by a pattern, which took 9 seconds
  # at 20,000 characters of space and 33 at twice as many.
  lain=
  first=
  end=
  space=$' \t\v\f\r'
  opens="^[$space]*rc="
  if [[ -f $left && -r $left ]]; then
    lain=1
    first=$(head -n 1 "$left" 2> /dev/null) || first=
    while IFS= read -r each || [[ -n $each ]]; do
      [[ $each =~ $opens ]] || continue
      end=${each:${#BASH_REMATCH[0]}-3}
    done < "$left"
  fi
  first=$(plain <<< "$first")
  # The end is judged as written and said plain: what is said is its
  # first 200 characters with the space after them gone, with no
  # control character, cut at 40. One that reads rc=0 by what is
  # said and isn't is said with the words that it holds more.
  closed=
  [[ ${end:0:4} != rc=0 || ${end:4} == *[!"$space"]* ]] || closed=1
  closing=${end:0:200}
  closing=${closing%"${closing##*[!"$space"]}"}
  closing=$(plain <<< "$closing")
  closing=${closing:0:40}
  [[ $closing != rc=0 ]] || closing+=" and characters that aren't shown"
  # join.txt, of a join that passed: beside a pass that ends rc=0 and
  # nowhere else, so whatever reads the folder reads a join only with
  # the pass of the commit made of it. It is written before the pass
  # is said, since a run that can't write it ends 1 and leaves no
  # pass. What lay under its name is the head's own code's and goes
  # first, a link or a folder among it, and the file is moved there
  # from a name of the run's own (-T: into no folder).
  join_said=
  if [[ -n $MAIN_SHA && $worst == 0 ]]; then
    joined=$pass/join.txt
    rm -rf "$joined"
    if [[ -z $closed ]]; then
      join_said="join: no join.txt is left, since the gate left no pass that ends rc=0 for it to lie beside"
    else
      new=$(mktemp "$pass/join.XXXXXX") || new=
      if [[ -n $new ]] && printf 'main %s\nhead %s\ntree %s\n' "$MAIN_SHA" "$HEAD_SHA" "$join_tree" > "$new" && mv -fT "$new" "$joined" && [[ -f $joined && ! -L $joined ]]; then
        join_said="join.txt: main $MAIN_SHA head $HEAD_SHA tree $join_tree"
      else
        [[ -z $new ]] || rm -f "$new"
        join_said="join: join.txt couldn't be written in out/, so the run ends 1 though the gate passed"
        worst=1
      fi
    fi
  fi
  if [[ $worst != 0 ]]; then
    # What was taken out is told by what lies there after, never by
    # the names found: a name that couldn't be taken out is found too.
    under=(-maxdepth 1 \( -name 'gate-*.log' -o -name 'rc.txt' -o -name 'rc.txt.*' \) -print)
    took=$(find "$pass" "${under[@]}" -delete 2> /dev/null) || true
    found=0
    [[ -z $took ]] || found=$(wc -l <<< "$took")
    kept=$(find "$pass" "${under[@]}" 2> /dev/null) || true
    stays=0
    [[ -z $kept ]] || stays=$(wc -l <<< "$kept")
    # A look that names nothing may be one that couldn't look, and
    # the gate above opens the head's log by its name: so that name
    # is asked for by itself before the log is said to be gone.
    if [[ $stays != 0 ]]; then
      say "pass: none, since the run ends $worst; of $found file(s) under a pass's names that lay in out/, $stays couldn't be taken out, so the repository's own gate may yet read what is left as a pass of a run that didn't end 0: take gate-*.log and rc.txt* out of the folder that gate is given before it is asked"
    elif [[ -e $left || -L $left ]]; then
      say "pass: none, since the run ends $worst; a look through out/, after what lay under a pass's names was taken out, found nothing, yet gate-${stands:0:8}.log lies there still, so the repository's own gate may yet read it as a pass of a run that didn't end 0: take gate-*.log and rc.txt* out of the folder that gate is given before it is asked"
    else
      say "pass: none, since the run ends $worst; $found file(s) under a pass's names lay in out/ and were taken out, so the repository's own gate reads no pass of a run that didn't end 0"
    fi
  elif [[ -z $lain ]]; then
    say "pass: none left in out/, so the repository's own gate has nothing of this run to read; out/gate.log may say why"
  elif [[ -n $closed ]]; then
    say "pass gate-${stands:0:8}.log: ${first:0:160}"
  elif [[ -n $end ]]; then
    say "pass: none, since gate-${stands:0:8}.log in out/ ends its run with $closing, not rc=0; out/gate.log may say why"
  else
    say "pass: none, since gate-${stands:0:8}.log in out/ holds no line rc=N, which the gate writes last; out/gate.log may say why"
  fi
  [[ -z $join_said ]] || say "$join_said"
fi
if [[ $worst == 0 ]]; then
  if [[ -f $gate/judged-main.sh ]]; then
    # A net told SINCE_JUDGED says the main it judged since, too.
    judged record "$judging" ${SINCE_JUDGED:+"$before"}
    judged move
  else
    say "judged: unrecorded, main's $from holds no scripts/judged-main.sh"
  fi
fi
ended "$worst"
