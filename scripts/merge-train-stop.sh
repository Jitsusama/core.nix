#!/usr/bin/env bash
# Stops a landing by its word: takes down origin's branch
# landing/TIP, which `merge-train.sh land` pushes once it has begun
# on a tip made again, and reads it back gone.
#
#   merge-train-stop.sh TIP
#
# TIP is the passed tip the landing was given, by its whole id. It is
# run as `merge-train.sh stop TIP`, which runs main's copy of this,
# from any checkout that reaches origin, whatever machine the landing
# runs on: the checkout needn't hold the tip. On 12 December 2026 a
# landing was stopped to keep its head out of main, and another
# landing carried the head to main on the word it had said.
#
# A landing reads its own word just before its push and pushes
# nothing where the word is gone or can't be read, and a landing that
# carries another's heads reads that landing's word then too. So once
# the word is read back gone its landing ends at its push with nothing
# landed, and no tip made from then on carries its heads. The landing
# type-checks until its push: its command may be ended at once, before
# this is run or after.
#
# Each step is said, and it ends:
#
# - 0 where it read the word back gone after the delete;
# - 2 where origin held no such word, so nothing was taken down and
#   nothing is said to be stopped;
# - 1 otherwise, saying which: no whole id was given; origin couldn't
#   be read, before the delete or after it; the branch stands at a
#   commit it isn't named by, so it is no landing's word and is left;
#   or the branch still stands, read back, and is said by its whole
#   name with the commit origin lists it at.
#
# What it doesn't reach, where ending the landing's own command is
# the whole of stopping it:
#
# - a landing that has said no word yet: one still asking the gate of
#   its tip, one whose tip still holds main, which says none and is
#   carried by none, and one run with MERGE_TRAIN_RIDES_ALONE=1. It
#   ends 2 of each. Run again once a landing has said its word, it
#   stops that one;
# - a push already sent, by the landing or by one that carries its
#   heads and read the word standing a moment before: read main five
#   minutes on where the heads were to stay out.
#
# A word dated over thirty minutes back may be gone before this reads
# it, taken down as spent by another landing. That ends 2 here, and
# the landing whose word it was pushes nothing all the same: its pass
# no longer carries, and its train is made again.
set -euo pipefail

usage="merge-train.sh stop TIP"
tip=${1:?Name the passed tip the landing was given, by its whole id: ${usage}}
if [[ ! ${tip} =~ ^([0-9a-f]{40}|[0-9a-f]{64})$ ]]; then
  echo "merge-train: a landing's word is named by its passed tip's whole" \
    "id, and what was given is no whole id, so nothing was taken down:" \
    "${usage}" >&2
  exit 1
fi
word="refs/heads/landing/${tip}"
short="landing/${tip:0:12}"

# Origin's branch `word` as origin lists it now: `stands` is the commit
# it stands at, or nothing where origin lists no such branch, and
# `unread` is why origin couldn't be read, on one line, or nothing
# where it could. Only the branch itself counts: git lists every ref
# whose name ends as the one asked does.
stands=""
unread=""
reads() {
  local listed at name ended=0
  stands=""
  unread=""
  listed=$(git ls-remote origin "${word}" 2>&1) || ended=$?
  if ((ended != 0)); then
    unread="git ended ${ended}"
    [[ -z ${listed} ]] || unread=${listed//$'\n'/ }
    return 0
  fi
  while read -r at name; do
    [[ ${name} != "${word}" ]] || stands=${at}
  done <<< "${listed}"
}

reads
if [[ -n ${unread} ]]; then
  echo "merge-train: origin's branch ${short} couldn't be read, so nothing" \
    "was taken down and nothing is stopped: ${unread}. Stop ${tip} again" \
    "once origin answers." >&2
  exit 1
fi
if [[ -z ${stands} ]]; then
  echo "merge-train: origin holds no branch ${short}, so nothing was taken" \
    "down and nothing is said to be stopped. A landing of ${tip:0:12} that" \
    "has said no word yet isn't reached by this: end its command, or stop" \
    "${tip} again once it has said its word. One that said its word and" \
    "no longer has it pushes nothing." >&2
  exit 2
fi
if [[ ${stands} != "${tip}" ]]; then
  echo "merge-train: origin's branch ${short} stands at ${stands:0:12}, not" \
    "at the commit it is named by, so it is no landing's word: it is left" \
    "as it is, and nothing is stopped." >&2
  exit 1
fi
echo "merge-train: origin's branch ${short} stands at the tip it is named" \
  "by, a landing's word that it has begun: taking it down, held to that" \
  "tip." >&2
deleted=0
git push -q origin --force-with-lease="${word}:${tip}" --delete "${word}" >&2 ||
  deleted=$?
reads
if [[ -n ${unread} ]]; then
  echo "merge-train: whether ${short} still stands isn't known: its delete" \
    "ended ${deleted}, and origin couldn't be read after it: ${unread}." \
    "Nothing is said to be stopped: stop ${tip} again once origin answers." >&2
  exit 1
fi
if [[ -n ${stands} ]]; then
  echo "merge-train: origin still lists ${word} at ${stands}: its delete" \
    "ended ${deleted}, as git says above, so nothing is stopped. End the" \
    "landing's command, and stop ${tip} again once origin lets the branch" \
    "go." >&2
  exit 1
fi
echo "merge-train: ${short} is taken down: read back, origin lists it no" \
  "more. Its landing reads that word just before its push and pushes" \
  "nothing, and no tip made from here carries its heads, so its command" \
  "may be ended now. A push already sent is not undone: read main five" \
  "minutes on where ${tip:0:12}'s heads were to stay out."
