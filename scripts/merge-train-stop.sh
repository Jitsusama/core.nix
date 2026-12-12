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
#
# The word, as merge-train.sh says and reads it:
#
# A tip made again carries, after its own heads, those of every
# other landing that has said on origin it has begun, which one
# whose tip still holds main never does: on 11 December 2026 each main that
# landed stopped every other landing's type-check, so one head
# landed per check, the landing on the slowest room lost each time,
# and two were made again six times, a quarter hour each. A landing
# says it has begun as origin's branch landing/TIP, at its passed
# tip and named by that tip's whole id, once the gate has said yes
# to its own kept pass and before cargo is asked; it takes the
# branch down as it ends. Each making reads those branches and lays
# their tips' heads after its own, oldest tip first, each tip whole
# or not at all: none dated ahead or more than twenty-five minutes
# back, none with a head main holds, none made on a main that
# main's line no longer holds, none the gate's --owes doesn't
# answer for here, none that clashes with a head before it; each
# left out is said, but one whose every head main holds, and of one
# taken down as spent only that it was, and stops nothing. The gate
# is asked of the tip
# with each such tip named (--remade PASSED SHA RIDING...), and one
# type-check answers for the join. What rides so rides on its own
# landing's word, not on a pass kept here: the last line says so by
# count and by head, and whoever pushed the tip builds its checks
# once and says how they end to each rider's writer. Each merge is
# made, and signed where the checkout signs, by the checkout that
# lands it, a carried head's among them. A tip that carries and
# gets no yes of the gate, or doesn't type-check, or can't be
# type-checked, or one of whose words is gone from origin as it is
# about to be pushed, is laid once more with none carried, as every
# tip of that landing is from then on. A landing stopped by INT or
# TERM takes its word down; one killed outright leaves it, and its
# writer takes it down: merge-train.sh stop TIP, which stops one
# still running too, since a landing reads its own word just before
# its push and pushes nothing where it is gone or unread. Of
# the mains one landing lays, only the tip it pushed has a check
# built at it, so only that one is named for a machine.
# A landing whose heads another carried finds main holding them and
# ends well, naming the merge that laid each and the train it was
# of: its writer's landing line is of that merge.
# MERGE_TRAIN_RIDES_ALONE=1 has a landing neither say its word nor
# carry another's. A landing ended outright leaves its word, which
# the next landing to read it past thirty minutes takes down; until
# then its heads may still be carried on it.
#
# One landing carries every head whose own landing has begun. On 11
# December 2026 each main that landed stopped every other landing's
# type-check, so one head landed per check and the landing on the
# slowest room lost each time: two were made again six times, a
# quarter hour each. A landing that has had its own gate's yes of
# its own kept pass, and is about to type-check a tip made again,
# says so on origin: the branch landing/TIP, named by its passed
# tip's whole id and standing at that tip, whose merges name its
# heads. It takes the branch down as it ends, however it ends; one
# ended outright leaves it, and it is taken down by whichever
# landing next reads it past the thirty minutes a pass carries for.
#
# The branch is a word and no pass: whoever can push it can push
# main, so it gives nobody a power it lacks, but the pass it speaks
# of is kept on another machine. `MERGE_TRAIN_RIDES_ALONE=1` has a
# landing neither say it nor read another's.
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
