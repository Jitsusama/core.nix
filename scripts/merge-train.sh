#!/usr/bin/env bash
# The merge train: a writer's head, or several ready together, merges
# into main as one tip, on one run of the checks a merge waits for over
# main and every rider together. On 16
# November 2026 each merge sent every other open change back to rebase and
# build its checks again, about 20 minutes each, so five changes ready at
# once took over an hour and a half to land. Long because make and
# land are one program: land lays a train again by make's own steps,
# on the same reading of main and the same signing, and split, each
# half would hold those again.
#
#   merge-train.sh make SHA...
#   merge-train.sh land TIP
#   merge-train.sh stop TIP
#
# Each SHA is a head's full commit id, never a branch, so what rides is
# the commit its writer named even if its branch moves on. Since 7
# December 2026 no review runs before a merge: each writer makes and
# lands its own, and one review after it finds the next change.
#
# make lays each head, in the order named, onto main as GitHub's merge
# button would: a merge commit, with main, then each rider before it, as
# its first parent. A head main or the train already holds, or one that
# doesn't merge cleanly onto those before it, is left off, saying why.
# MERGE_TRAIN_TRAILER, where set, ends each merge's words, such as the
# Co-Authored-By line naming the model that makes the train. Each merge
# is signed where the checkout signs its commits (commit.gpgsign), as
# every other commit made there is, and make and land each say how many
# of the train's merges are signed. A setting git can't read as yes or
# no, or a signer that fails, ends the train with nothing pushed.
# Of a train this checkout didn't make, land says that count is only
# what its headers say, which anyone who can push a branch can write.
# Each merge is dated as the train is made and always after main's
# tip, a second past it where main is dated five or more ahead or
# the maker's clock doesn't pass it in a hundred turns of the wait,
# so main's date moves on with each train past every landing before it,
# for whatever tells a landing by it, as core's agents daemon does; a
# rider's own date, which its author sets, plays no part. Making the same
# train again on the same main, in the same checkout, gives the tip
# already pushed for it, so the checks built there still count, and asks
# nothing of the signer; one pushed unsigned is no longer that tip once
# the checkout signs, so a checkout that signs lands no unsigned merge
# of its own. The
# checkout keeps each tip it pushed in merge-trains in its git folder,
# and takes no other, since anyone who can push a branch could push a
# train dated as no landing allows, or under another's name. The tip is pushed as train/<its
# first twelve>, so a builder can fetch it, and said on the last line.
# Before it pushes, make asks main's gate whether a head owes the
# tests a change under src/share, or to a file the gate names with
# it, waits for (merge-gate.sh --owes), and
# where one does it makes no train, saying the command that builds
# them at the head: no build at a tip answers them, so none is begun
# at one that would wait on them.
# Build every check the gate asks of a merge there, as the gate names
# them:
#
#   git fetch -q --no-tags origin +refs/heads/main:refs/remotes/origin/main &&
#     gate=$(git show refs/remotes/origin/main:scripts/merge-gate.sh) &&
#     asks=$(bash -c "${gate}" merge-gate.sh --asks) &&
#     printf '%s\n' "${asks}" |
#       xargs nix-offload there github:Jitsusama/mycelium/TIP
#
# land asks main's own merge gate whether the tip may merge (it holds main
# and every check a merge waits for passed at it), then moves main to it
# without forcing, so it goes only if main hasn't moved since. Each rider's
# head is then in main, and its change reads merged so long as that is
# still its head. The train's branch goes. The gate names the checks it
# left for main: build them there next, and say main may be taken only
# once merge-gate.sh --after says so.
#
# Where main moved under the tip first, land lays the tip's heads again,
# in their order, onto main as it is, and asks the gate whether the pass
# kept at TIP carries to the tip made again (merge-gate.sh --remade): it
# does where each head still merges cleanly and the pass is no older
# than thirty minutes. The pass says nothing of what main gained
# since, so land then type-checks the tip made again itself, and
# lints it: its whole tree, every target, for the machine it runs
# on, by the dev shell's own cargo and clippy with every warning
# refused (`nix develop path:TREE -c cargo-clippy clippy --color
# never --locked --all-targets -- -D warnings`), laid in
# merge-train-check in the checkout's git folder with the build kept
# there from one landing to the next, one minute to four so by the
# measures README.md gives. Only where that passes does main move
# to the tip made again, with no second run of the checks: nothing
# else was built there, so the gate names every check to build at
# main. Where it doesn't type-check nothing lands, and land says
# cargo's first error; where a lint or a warning refuses it nothing
# lands either, and land names the lint and its place and says that
# nothing was pushed. Until the change after 11 December 2026's
# that asked clippy here cargo was asked to type-check alone, and
# two heads that each passed clippy and together broke a lint
# landed: main was red at clippy for five merges and 43 minutes
# that day. The counts are not read here: the gate asked `--remade`
# has read main's over the tip made again by then. Where cargo
# can't be asked, as on a machine with
# no nix, nothing lands either, and land names the tip made again to
# build the checks at and land. Until the change after 10 December
# 2026 a tip made again landed with nothing built at it: eleven of
# the twelve landings between 08:49 and 09:14 UTC that day were made
# so, each telling its writer to build at main what could no longer
# keep it from main.
# While cargo type-checks, land reads the remote's main every five
# seconds, by one reader, and where that main is a commit the tip
# doesn't hold it stops cargo at once, with all cargo started, and
# lays the heads once more. Main is read by its own name alone, and
# a main the tip already holds is not one that moved. A landing
# asked to end ends cargo and its reader with it; one ended
# outright, which nothing can answer, leaves cargo to run to its own
# end and its reader to look once more, and what that reader says
# no other landing acts on. Until the change after 10 December
# 2026's sixth the check ran to its end and its push was lost, a
# minute to
# three a round: with a merge every three or four minutes one landing
# lost four rounds in ten minutes and ended with nothing landed. A
# read that fails, or never answers, stops nothing: cargo runs to its
# end and the push says whether main moved. The tip is laid afresh
# each time, and a file that is byte for byte what the tree laid last
# held keeps the date it had there, so cargo checks again what main
# gained and what it had not ended when stopped, and no more.
# Where a head no longer merges, or
# the pass is too old, land names the tip made again to build the
# checks at and land. Until 7 December 2026 every tip main moved under
# was built again, about three minutes a time, and with a main every
# three minutes one writer's tip went back three times running.
#
# A landing that loses its push to another, main having moved while its
# gate judged, is laid again the same way, on the pass the gate has just
# read; until 7 December 2026 a tip that held main when asked was told
# to make the train again, and so to build its checks again. So is a
# tip that held main as land read it and no longer as the gate does.
# Where the gate refuses a tip made again for more than its pass, as
# one raising a list that only shrinks, land says no build would change
# that, and names no tip to build at. A push that fails with main
# unreadable after it leaves the landing unknown, and land says so.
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
# The push is held to the main the tip was made on, which this
# checkout keeps beside each tip it made, in merge-trains-on in its
# git folder, or, where main has gone on since to a commit the tip
# holds, to main as the landing last read it: the remote takes the
# push only where its main is still that. A main set back meanwhile
# to a commit the tip holds refuses it, and land says main was set
# back and that nothing landed. Until the change after 10 December
# 2026's seventh the push was held to nothing: a tip made on the
# newer main moved main forward again, and what had been taken out
# of main was back in it under a line saying main is now the tip. A
# main that moved on refuses the push as it always did, and the
# heads are laid again, but not where it no longer holds the main
# the tip was made on: it was set back and has moved
# on since, the heads to lay are every rider from the tip back to
# main's line, those of each main taken out among them, and land
# says main was set back and lays nothing. Until the change after
# 10 December 2026's eighth it laid them, and they landed. The
# making fetches main again before it lays, so it asks the same of
# the main it read: one set back and moved on since the landing's
# read has no head laid onto it either, where until the change
# after 11 December 2026's fourth the tip's own heads were laid
# and a train of them pushed to be built and landed, one cut on
# what was taken out among them, with no word that main had been
# set back.
#
# The main a tip was made on is read from the tip itself. Every
# merge of a train is authored and committed at one time, the tip's,
# has two parents and is worded by the making, naming its rider, so
# down the tip's first parents the first commit that is no such
# merge lies under them all, and the main the tip was made on is that
# commit or one of the merges above it. The record picks among those
# where it names one. Where it names none of them, or says nothing
# of the tip, the commit under them all is taken: the oldest the
# main could be, so a main that was never set back always holds it.
# Until the change after 11 December 2026's fifth the record alone
# said it: a tip this checkout had no record of making was held to
# main as the landing last read it, so a main set back before that
# read was not seen and the tip put back what was taken out; and a
# line written into the record by another hand, naming a commit main
# held longer ago, made a main set back read as sound. Only where
# main's own tip is itself a train's merge of the tip's very second
# is the commit under them all older than the main the tip was made
# on: with no record of that main, a main set back no further than
# that commit is not seen. No making dates a tip so since the change
# after 11 December 2026's eighth, which dates a train past its
# main; until it one did wherever main's clock was at or ahead of
# the maker's, and a tip made before it may still read so. A tip
# that is no such merge says nothing of itself and is read by the
# record alone. A hand merge of main into a branch is none, though
# git dates it at one time and gives it two parents: it isn't worded
# as the making words its own, and where it was read as one, main
# was said to be set back under it when nothing was.
#
# The record's word for a tip is a commit's own id. One that names
# a commit this checkout lacks, or one that isn't among those the
# tip itself says, is no record. Any other word, a tag's id or a
# name or the id of what is no commit, ends the landing before
# anything is laid or pushed: make the train again, which records
# its main. On a main that has
# not moved that is the same tip, and it lands on its pass; on one
# that has, it is another tip, and its checks are built there. Until
# the change after 11 December 2026's fourth a tag's id was read as
# the commit it names and any other such word as no record, so this
# is tighter than the copy before in one way: a landing whose record
# read such a word went on, one reading a tag's id that names the
# very main the tip was made on among them, and is now refused.
#
# Heads are laid again so for as long as a pass carries, thirty
# minutes from the landing's start, which MERGE_TRAIN_LASTS, a number
# of seconds below that, shortens and never lengthens. Only a push
# main refused is counted against a landing, each having cost a whole
# check: the fourth ends it with nothing landed, told to land again.
# Until the change after 10 December 2026's sixth every round was
# counted, though it never reached a push. This does not land a
# checkout whose type-check outlasts every gap between two merges: no
# push of its is reached, and after thirty minutes land says nothing
# landed. Its writer says so to who keeps the merge rules, raw.
# Main is
# fetched as refs/heads/main, the branch by its whole name: by its short
# name a tag the remote names main is taken for it, and the branch is
# left as it was last read.
#
# Run main's own copy, as the gate is run, so no branch can loosen it,
# main fetched into the name the copy is read from, which a checkout
# set to fetch another branch alone writes nowhere otherwise:
#
#   git fetch -q --no-tags origin +refs/heads/main:refs/remotes/origin/main &&
#     git show refs/remotes/origin/main:scripts/merge-train.sh |
#       bash -s -- make SHA...
set -euo pipefail

usage="merge-train.sh make SHA... | merge-train.sh land TIP | merge-train.sh stop TIP"
# Main as the remote has it, by its branch's whole name: a tag named
# origin/main outranks the branch when asked for so, and until
# 7 December 2026 a train was made on, and judged against, what such a
# tag named.
main_ref=refs/remotes/origin/main
# The crate's folder, said from the checkout's top with no slash at
# either end: nothing while the crate is the whole repository, and the
# one word here that changes when it lies under a folder of a larger
# one. Main's gate is read from that folder, and a tip made again is
# laid whole and type-checked in that folder of it.
crate=
# The same folder with the slash a path said from the top needs after
# it, and nothing where the crate is the top.
below=${crate:+${crate}/}
# The dev shell whose cargo type-checks a tip, as the flake at the
# top names it: nothing where it is the flake's own.
shell=
verb=${1:?${usage}}
shift

# What fetches main as the remote has it now into the name it is read
# by: a checkout set to fetch another branch alone writes main nowhere
# otherwise, and until 7 December 2026 a train there was made, and
# landed, on main as last had. It is fetched with no tag following
# it: fetched into a name, main brings every tag on its line, and until
# the change after that day a tag the remote names origin/main came
# into the checkout so.
main_fetched="+refs/heads/main:${main_ref}"

# Each push here asks the remote nothing first of what the two hold in
# common. A checkout set to ask (push.negotiate), as a seat's is on a
# room it reached by a carry, has that asking answered 404 by a remote
# that doesn't speak it, and until 10 December 2026 such a seat's
# train was pushed and landed only where its writer set the asking
# aside by hand. It is said to git beside whatever the shell already
# says to it so, as one more setting, and where the checkout's is
# unset, as at home, it is git's own way and changes nothing.
said_to_git=${GIT_CONFIG_COUNT:-0}
export "GIT_CONFIG_KEY_${said_to_git}=push.negotiate"
export "GIT_CONFIG_VALUE_${said_to_git}=false"
export GIT_CONFIG_COUNT=$((said_to_git + 1))

# A commit by its full id, fetched where this checkout hasn't seen it.
# A branch or a short id could name a commit its writer never meant.
known() {
  if [[ ! $1 =~ ^[0-9a-f]{40}$ ]]; then
    echo "merge-train: ${1@Q} isn't a commit's full id; name the" \
      "head's sha whole." >&2
    exit 1
  fi
  if ! git cat-file -e "$1^{commit}" 2> /dev/null; then
    git fetch -q origin "$1"
  fi
  echo "$1"
}

# The tree `tip` and `sha` merge to, or nothing where they clash. Any other
# failure of git's is said as it is and ends the train.
merged() {
  local tree code=0
  tree=$(git merge-tree --write-tree --no-messages "$1" "$2") || code=$?
  case ${code} in
    0) echo "${tree%%$'\n'*}" ;;
    1) ;;
    *)
      echo "merge-train: git couldn't merge ${2:0:12} (exit ${code}); it needs" \
        "git 2.38 or later." >&2
      exit 1
      ;;
  esac
}

# The merge of rider `sha` onto `tip`, holding `tree` and dated `stamp`,
# made as whatever follows asks of git, as -S does to sign it. Its words
# are the rider's subject, read without what git would say of the
# rider's own signature where the checkout has it shown
# (log.showSignature), which until 4 December 2026 became part of them.
# A merge git can't make, as where its signer fails, ends the train
# saying so, before anything is pushed.
merge_of() {
  local tree=$1 tip=$2 sha=$3 stamp=$4 code=0 how=make
  shift 4
  [[ " $* " != *" -S "* ]] || how=sign
  local -a trailer=()
  # Each merge ends with the trailer the one making the train names, as
  # every commit an agent writes names the model that wrote it (2
  # December 2026); none where none is named.
  [[ -z ${MERGE_TRAIN_TRAILER:-} ]] || trailer=(-m "${MERGE_TRAIN_TRAILER}")
  git log -1 --no-show-signature --format=%s "${sha}" |
    GIT_AUTHOR_DATE="${stamp} +0000" GIT_COMMITTER_DATE="${stamp} +0000" \
      git commit-tree "$@" "${tree}" -p "${tip}" -p "${sha}" \
      -m "Merge ${sha:0:12} on the merge train" -F - "${trailer[@]}" ||
    code=$?
  ((code == 0)) || {
    local see=""
    [[ ${how} != sign ]] ||
      see=" See that a commit made in this checkout is signed, as its commit.gpgsign asks."
    echo "merge-train: git couldn't ${how} the merge of ${sha:0:12} (exit" \
      "${code}), so no train is pushed.${see}" >&2
    exit 1
  }
}

# Whether this checkout signs its commits, as its commit.gpgsign says
# and git reads it: `true` or `false`. One git can't read as either ends
# the train, since it can't tell whether its merges are to be signed.
signs() {
  git config --type=bool --default=false commit.gpgsign || {
    echo "merge-train: this checkout's commit.gpgsign is neither a yes nor a" \
      "no, so the train can't tell whether to sign its merges: set it to" \
      "true or false." >&2
    exit 1
  }
}

# Whether commit `$1` is signed, as its header says: `signed` where it
# is, and nothing where it isn't. Whose signature it is, and whether it
# holds, isn't judged: a train this checkout made says what the
# checkout did, land says of any other that it read only headers, and a
# reader of main checks a signature against the keys they trust.
signed() {
  local written
  written=$(git cat-file commit "$1")
  # Only what comes before its words is its header.
  [[ ${written%%$'\n\n'*} != *$'\ngpgsig '* ]] || echo signed
}

# How many of the merges from `main` to the train's `tip` are signed,
# then how many there are.
signed_among() {
  local merge all=0 count=0 merges is
  merges=$(git rev-list --first-parent "$1..$2") || exit 1
  while read -r merge; do
    [[ -n ${merge} ]] || continue
    all=$((all + 1))
    is=$(signed "${merge}")
    [[ -z ${is} ]] || count=$((count + 1))
  done <<< "${merges}"
  echo "${count} ${all}"
}

# `count` of a train's `all` merges signed, as make and land say it, so
# a train from a checkout that signs nothing doesn't read as a signed
# one does.
signed_of() {
  local count=$1 all=$2
  case ${count} in
    "${all}") echo "each of its ${all} merges signed" ;;
    0) echo "none of its ${all} merges signed" ;;
    *) echo "${count} of its ${all} merges signed" ;;
  esac
}

make_train() {
  (($# > 0)) || {
    echo "merge-train: name the heads to ride: ${usage}" >&2
    exit 1
  }
  git fetch -q --no-tags origin "${main_fetched}"
  local main tip head sha tree onto
  local -a riding=() made=() off=() riders=() trees=()
  # Signed where the checkout signs its commits: commit-tree reads no
  # commit.gpgsign of its own, so until 4 December 2026 a train's merges
  # went unsigned onto a main whose every other commit was signed.
  local signing
  signing=$(signs)
  main=$(git rev-parse "${main_ref}")
  # A landing lays a passed tip's heads again here, onto main as this
  # fetch read it, which need not be main as the landing read it. Set
  # back and moved on between the two, it is refused of the very main
  # the heads would be laid onto, before one is laid or a train pushed.
  # The heads are the passed tip's own, so what would go back is what
  # one of them holds.
  if [[ -n ${laying_again} ]]; then
    ends_set_back "${laying_again}" "${main}" \
      "It was set back since this landing last read it, and a head of ${laying_again:0:12} that holds what was taken out would put it back."
  fi
  tip=${main}
  # Dated now, and after main's tip, so main's date never steps back
  # and no merge of a train is dated as the main under it. `laid_on`
  # tells a tip's own merges from that main by their one date: until
  # the change after 11 December 2026's eighth a tip made on a main
  # dated at or ahead of this clock was dated as it, so that main,
  # taken out since, read as the tip's own merge and rode with it.
  # A main dated in this very second, or under five ahead, is waited
  # past, so the train is dated by this clock and none of its readers
  # meets one dated ahead; one further ahead isn't waited for, and
  # the train is dated a second past it, ahead as that main is.
  # A `sleep` that takes no fraction waits a whole second, and a
  # clock that doesn't pass main in a hundred turns ends the wait,
  # the train dated a second past main and so ahead of this clock
  # as well, as it is where a `sleep` returns at once: until the
  # change after 11 December 2026's ninth the first ended the
  # making and the second never ended.
  local stamp main_date turns=0
  main_date=$(git log -1 --no-show-signature --format=%ct "${main}")
  stamp=$(date +%s)
  while ((stamp <= main_date && main_date - stamp < 5 && turns < 100)); do
    sleep 0.1 2> /dev/null || sleep 1
    turns=$((turns + 1))
    stamp=$(date +%s)
  done
  ((stamp > main_date)) || stamp=$((main_date + 1))
  # Laid unsigned first, to look for the train already pushed by, so a
  # train found asks nothing of the signer.
  for head in "$@"; do
    sha=$(known "${head}")
    if git merge-base --is-ancestor "${sha}" "${tip}"; then
      off+=("${sha:0:12}, which main or a rider before it already holds")
      continue
    fi
    tree=$(merged "${tip}" "${sha}")
    if [[ -z ${tree} ]]; then
      onto=$(merged "${main}" "${sha}")
      if [[ -z ${onto} ]]; then
        off+=("${sha:0:12}, which clashes with main: rebase it")
      else
        off+=("${sha:0:12}, which clashes with a rider before it: it rides after them")
      fi
      continue
    fi
    tip=$(merge_of "${tree}" "${tip}" "${sha}" "${stamp}")
    riding+=("${sha:0:12}")
    riders+=("${sha}")
    trees+=("${tree}")
    made+=("${tip}")
  done
  local each
  for each in "${off[@]}"; do
    echo "merge-train: left off ${each}." >&2
  done
  if ((${#riding[@]} == 0)); then
    echo "merge-train: nothing rides, so there's no train to make." >&2
    exit 1
  fi
  # Main's gate is asked of the tip laid here, before anything is
  # pushed, whether a head owes the tests a change under src/share,
  # or to a file the gate names with it, waits for: they are built at
  # a head, about 16 minutes, and no
  # build at a tip answers them, so a train made before they passed
  # had its checks built and was refused as it landed. Until 9
  # December 2026 that refusal was the first said of them, and that
  # day one head's checks were built at a tip six times running. The
  # gate names each head and the one command; nothing is pushed, so
  # no check is built at a tip that would wait. Not asked where a
  # landing lays a passed tip again, which the gate judges whole. The
  # copy is read whole before it runs, off no pipe: the gate ends
  # well partway down it, and git would be stopped still writing.
  if [[ -z ${laying_again} ]]; then
    local gate owed=0
    if ! gate=$(git show "${main_ref}:${below}scripts/merge-gate.sh"); then
      echo "merge-train: main's copy of ${below}scripts/merge-gate.sh couldn't be" \
        "read, as git says above, so nothing says whether a head owes" \
        "tests and no train is pushed: make it again." >&2
      exit 1
    fi
    bash -s -- --owes "${tip}" <<< "${gate}" > /dev/null || owed=$?
    if ((owed == 1)); then
      echo "merge-train: so no train is made of ${riding[*]}: ${tip:0:12} is" \
        "the tip laid here, pushed nowhere, and nothing is to be built at" \
        "it." >&2
      exit 1
    fi
    if ((owed != 0)); then
      echo "merge-train: the gate ended ${owed} of ${tip:0:12}, asked what tests it" \
        "owes, so no train is pushed. What stopped it is said above: mend what" \
        "it names of a head, where it names one, then make the train again." >&2
      exit 1
    fi
  fi
  sweep "${main}"
  local made_before
  made_before=$(pushed "${signing}" "${main}" "${main_date}" "${made[@]}")
  if [[ -n ${made_before} ]]; then
    tip=${made_before}
    if [[ -n ${laying_again} ]]; then
      echo "merge-train: its heads were laid onto this main before, as" \
        "train/${tip:0:12}." >&2
    else
      echo "merge-train: this train was already made as train/${tip:0:12}, so" \
        "the checks built there count." >&2
    fi
  else
    if [[ ${signing} == true ]]; then
      local i
      tip=${main}
      for i in "${!riders[@]}"; do
        tip=$(merge_of "${trees[i]}" "${tip}" "${riders[i]}" "${stamp}" -S)
      done
    fi
    git push -q origin "${tip}:refs/heads/train/${tip:0:12}"
    echo "${tip}" >> "${trains_made}"
  fi
  # The main it was made on, which its landing's push is held to.
  echo "${tip} ${main}" >> "${trains_on}"
  local among signed_as
  among=$(signed_among "${main}" "${tip}")
  signed_as=$(signed_of "${among%% *}" "${among##* }")
  echo "merge-train: the train is ${tip:0:12} on main ${main:0:12}, riding" \
    "${riding[*]}; ${#off[@]} left off, ${signed_as}." \
    "It's pushed as train/${tip:0:12}: build the checks there, then land it," \
    "whatever main is by then."
  echo "${tip}"
  last_train=${tip}
}
# The tip of the train made last, for a landing that makes one again.
last_train=""
# The passed tip whose heads a landing is laying again, set only
# while it does, where a train found already pushed has no checks of
# its own to count.
laying_again=""
# How many pushes a landing lost to a main that moved under the tip
# pushed, each after whatever check that tip owed had run to its end.
lost_pushes=0
# How many tips a landing made of the passed tip, which is one fewer
# than it was laid where the tip named held main when it was read.
made_again=0

# A train's branch, named `$1` and seen at the tip `$2`, is deleted by
# its whole name, so a tag of that short name neither goes in its
# stead nor has git refuse the delete as unclear, and only while it
# stands at `$2`: git itself refuses the delete of one gone or moved
# since, where asked by the whole name alone it deletes what isn't
# there and warns of it, and deletes in its stead a tag whose name
# ends as the branch's does. Such a tag at `$2` itself still goes so.
# Every lander sweeps, and deletes its own train once landed, so two
# race to delete one branch: a delete git refuses where the branch
# is gone after it lost nothing, and nothing is said of it. Until
# the change after 7 December 2026 the one git refused said so of a
# branch another had deleted. What git says of a delete that went
# through is said, as the words of a hook at origin are. Where the
# branch still stands, git's words are said and `$3` under them.
# Where origin can't be read after, git's words of the delete are
# said, then its words of the read, then `$3`, then that whether the
# branch stands isn't known. The making or landing goes on in each.
# Only the branch itself, read back, stands: git lists every ref
# whose name ends as the one asked does. A name that isn't plain,
# as `plain_name` reads it, is its pusher's to choose and is said
# on no road here, nor are git's words of it, which hold it: until
# the change after 11 December 2026's ninth both were said wherever
# the delete failed, which its pusher can make it do by moving the
# branch.
drop() {
  local heard listed sha ref stands="" named=$1 above=", as git says above"
  local plain
  plain_name "$1"
  if ((plain == 0)); then
    named="that branch"
    above=""
  fi
  if heard=$(git push -q origin --force-with-lease="refs/heads/$1:$2" \
    --delete "refs/heads/$1" 2>&1); then
    gits_words "$1" "${heard}"
    return 0
  fi
  if listed=$(git ls-remote origin "refs/heads/$1" 2>&1); then
    while read -r sha ref; do
      [[ ${ref} != "refs/heads/$1" ]] || stands=${sha}
    done <<< "${listed}"
    [[ -n ${stands} ]] || return 0
    gits_words "$1" "${heard}"
    echo "$3" >&2
    return 0
  fi
  gits_words "$1" "${heard}"
  gits_words "$1" "${listed}"
  echo "$3" >&2
  echo "merge-train: whether ${named} still stands isn't known: origin" \
    "couldn't be read after${above}." >&2
}

# Sets its caller's `plain` to 1 where the name `$1` holds no more
# than letters, digits and . _ / -, each letter listed, so no range
# takes in a letter a locale would fold into it, and to 0 otherwise:
# a plain name can be said to a seat that may run what it reads, and
# made a command of. Until the change after 11 December 2026's tenth
# it set the locale to read ranges as bytes, and a shell warns each
# time it sets back one the machine lacks.
plain_name() {
  local all='abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ'
  all+='0123456789._/-'
  plain=1
  [[ $1 != *[!${all}]* ]] || plain=0
}

# Git's words `$2` of the branch named `$1` are said where there are
# any and the name is plain; of one that isn't, only that git said
# something, since its words hold the name.
gits_words() {
  local plain
  [[ -n $2 ]] || return 0
  plain_name "$1"
  if ((plain == 1)); then
    echo "$2" >&2
  else
    echo "merge-train: what git said of that branch holds its name, so" \
      "it isn't said here." >&2
  fi
}

# Every train's branch whose tip no longer holds `main` goes: it can't
# land as it is, and where its checks passed it lands made again, as
# another tip, from the checkout that made it and so still has it. One
# this checkout hasn't seen is fetched first, so a train another made
# on main is kept. Git lists every ref whose name ends as a train's
# does, a tag `refs/tags/refs/heads/train/x` among them, and only a
# branch is a train. A branch under train/ is its pusher's to name
# as one under landing/ is, so where its delete fails one whose name
# isn't plain is said as that spent train: until the change after
# 11 December 2026's tenth it was said by name. It is said with
# twelve letters of the commit origin listed it at where each of
# the twelve is a hex digit, read here and not left to git, which
# takes a name where it takes an id. Its pusher chose that commit,
# and can make one whose id begins as it likes, but of those
# sixteen letters alone. Until the change after 11 December 2026's
# eleventh nothing told which train it was, and until the one after
# its thirteenth the twelve were said whatever letters they held.
sweep() {
  local ref sha trains name spent plain hex=0123456789abcdef
  trains=$(git ls-remote origin 'refs/heads/train/*')
  while read -r sha ref; do
    [[ -n ${sha} && ${ref} == refs/heads/train/* ]] || continue
    git cat-file -e "${sha}^{commit}" 2> /dev/null || git fetch -q origin "${sha}"
    if ! git merge-base --is-ancestor "$1" "${sha}"; then
      name=${ref#refs/heads/}
      spent="merge-train: couldn't delete the spent ${name}."
      plain_name "${name}"
      if ((plain == 0)); then
        spent="merge-train: couldn't delete that spent train"
        if ((${#sha} >= 12)) && [[ ${sha:0:12} != *[!${hex}]* ]]; then
          spent+=", which origin listed at ${sha:0:12}"
        fi
        spent+="."
      fi
      drop "${name}" "${sha}" "${spent}"
    fi
  done <<< "${trains}"
}

# Each train's tip this checkout pushed, one a line, shared by its trees.
trains_made="$(git rev-parse --path-format=absolute --git-common-dir)/merge-trains"
# Each train's tip this checkout made and the main it was made on, a
# line each, the last said of a tip standing, shared by its trees.
trains_on="$(git rev-parse --path-format=absolute --git-common-dir)/merge-trains-on"

# The word this checkout's record keeps for `tip`, the last said of
# it, after a plus sign, and nothing where the record says nothing
# of it: so a line that keeps no word is told from no line.
recorded() {
  local tip=$1 said="" each main
  [[ -f ${trains_on} ]] || return 0
  while read -r each main; do
    [[ ${each} != "${tip}" ]] || said="+${main}"
  done < "${trains_on}"
  printf '%s' "${said}"
}

# The record's word for `tip` is a commit's own id, as the making
# writes it, or the landing ends here with nothing laid or pushed. A
# word naming a commit this checkout lacks is let by, and is no
# record, as one `made_on` doesn't take is. Any other word, a tag's id
# or a name or the id of what is no commit, says nothing a push can
# be held to: read as the commit it names, it is leased as one; read
# as no record, the push is held to whatever main the landing read,
# a main set back among them. The train made again records its main:
# on a main that hasn't moved it is the same tip, which then lands on
# its pass; on one that has, it is another, and nothing writes a
# sound word for the passed one, so its checks are built anew.
ends_odd_record() {
  local tip=$1 word seen shown
  word=$(recorded "${tip}")
  [[ -n ${word} ]] || return 0
  word=${word#+}
  shown=${word:0:64}
  [[ -n ${shown} ]] || shown="no word"
  if [[ ${word} =~ ^[0-9a-f]{40,64}$ ]]; then
    if seen=$(git rev-parse --verify -q "${word}^{commit}"); then
      [[ ${seen} != "${word}" ]] || return 0
    elif ! git cat-file -e "${word}" 2> /dev/null; then
      return 0
    fi
  fi
  echo "merge-train: this checkout's record of the main ${tip:0:12} was" \
    "made on reads ${shown}, which isn't a commit's own id, so" \
    "nothing landed: make the train again, which records the main it" \
    "is made on. Where main has moved since, that is another tip, and" \
    "its checks are built there." >&2
  exit 1
}

# Each commit `tip` may have been made on, by the tip itself, a line
# each, the nearest first: down its first parents, the commit under
# each merge that is authored and committed at the tip's one time,
# as the making dates every merge of a train, has two parents and
# is worded as the making words it, naming its second parent.
# The last is the first commit that is no such merge, which lies
# under them all. Nothing where the tip is no such merge, or where
# git can't read it.
laid_on() {
  local tip=$1 at=$1 dated said words listed under=""
  local -a parents
  dated=$(git log -1 --no-show-signature --format=%ct "${tip}" 2> /dev/null) ||
    return 0
  while :; do
    listed=$(git rev-list --parents -n 1 "${at}" 2> /dev/null) || return 0
    read -ra parents <<< "${listed}"
    ((${#parents[@]} == 3)) || break
    said=$(git log -1 --no-show-signature --format='%at %ct %s' "${at}" \
      2> /dev/null) || return 0
    words="Merge ${parents[2]:0:12} on the merge train"
    [[ ${said} == "${dated} ${dated} ${words}" ]] || break
    at=${parents[1]}
    under+="${at}"$'\n'
  done
  printf '%s' "${under}"
}

# The main `tip` was made on, or nothing where none is known. Where
# the tip is a train's merge, it is read from the tip itself: the
# commit this checkout's record names, where that is one the tip
# may have been made on, and otherwise the commit under all its own
# merges, whatever the record says or doesn't. So a record another
# hand wrote moves it no further than the tip's own merges reach,
# and a tip with no record is still asked of. Where the tip is no
# such merge, it is the commit the record names where the tip holds
# that, as it was for every tip until the change after 11 December
# 2026's fifth. The word kept is read as a commit once and said as
# git names that commit, so each ask made of it after is of the one
# commit, whatever else a word of that length might name.
made_on() {
  local tip=$1 on may under
  may=$(laid_on "${tip}")
  on=$(recorded "${tip}")
  on=${on#+}
  [[ ${on} =~ ^[0-9a-f]{40,64}$ ]] || on=""
  [[ -z ${on} ]] || on=$(git rev-parse --verify -q "${on}^{commit}") || on=""
  if [[ -z ${may} ]]; then
    [[ -n ${on} ]] || return 0
    git merge-base --is-ancestor "${on}" "${tip}" 2> /dev/null || return 0
    echo "${on}"
    return 0
  fi
  if [[ -n ${on} ]] && grep -qxF "${on}" <<< "${may}"; then
    echo "${on}"
    return 0
  fi
  under=$(sed -n '$p' <<< "${may}")
  echo "${under}"
}

# Main as `now` names it doesn't hold the main `tip` was made on,
# as `made_on` reads it: it was set back. No head is laid onto it
# and the landing ends here, saying so, and saying `would`, what
# laying them would have put back, which differs by where it is
# asked: at the landing's read the heads to lay are every rider from
# the tip back to main's line as it is, the rider of each main taken
# out with the tip's own; at the making's read they are the tip's
# own alone; and a tip with no rider to lay would have had none
# laid, so nothing is said there. A tip that is no train's merge and
# has no record says nothing of the main it was made on, and goes on
# as it always did.
ends_set_back() {
  local tip=$1 now=$2 would=$3 on moved=" and has moved on since"
  on=$(made_on "${tip}")
  [[ -n ${on} ]] || return 0
  if git merge-base --is-ancestor "${on}" "${now}"; then
    return 0
  fi
  # At the landing's read main holds something the tip lacks, so it
  # has moved on. At the making's it may only have been set back, to
  # a commit the tip holds, and isn't said to have moved.
  if git merge-base --is-ancestor "${now}" "${tip}"; then
    moved=""
  fi
  now=$(git rev-parse "${now}")
  echo "merge-train: main was set back under ${tip:0:12}${moved}:" \
    "it reads ${now:0:12}, which doesn't hold ${on:0:12}, the" \
    "main ${tip:0:12} was made on, so no head is laid onto main again" \
    "and nothing landed.${would:+ ${would}}" \
    "Where that stays out, make the train again on main as it is," \
    "naming its own heads alone, each cut again first where it holds" \
    "what was taken out. Where main is put forward again, land" \
    "${tip} again." >&2
  exit 1
}

# The main the push of `tip` as main is held to, or nothing where
# none is known that the tip holds. It is the main the tip was made
# on, as `made_on` reads it, or main as it was last read here where
# that has gone on from that main to a commit the tip holds, or
# where none is known. Only a commit the tip holds is said: held
# to any other, the push would set main back to the tip.
held_to() {
  local tip=$1 seen on
  seen=$(git rev-parse "${main_ref}")
  on=$(made_on "${tip}")
  if [[ -n ${on} ]]; then
    if git merge-base --is-ancestor "${on}" "${seen}" &&
      git merge-base --is-ancestor "${seen}" "${tip}"; then
      echo "${seen}"
    else
      echo "${on}"
    fi
    return 0
  fi
  if git merge-base --is-ancestor "${seen}" "${tip}"; then
    echo "${seen}"
  fi
}

# The tip of a train this checkout pushed on `main`, dated after
# `main_date`, that is the train `made` but for its date, or nothing. Only one
# it pushed itself is taken, and only where every merge is the one just
# made, so what rides, every tree main's history gains, who made it and
# when are still what this checkout said. Where `signing` is true, as
# the checkout's commit.gpgsign, only one whose every merge is signed.
# Only a branch is taken, as `sweep` takes one.
pushed() {
  local signing=$1 main=$2 main_date=$3 sha ref trains verdict
  shift 3
  [[ -f ${trains_made} ]] || return 0
  trains=$(git ls-remote origin 'refs/heads/train/*')
  while read -r sha ref; do
    [[ -n ${sha} && ${ref} == refs/heads/train/* ]] || continue
    grep -qxF "${sha}" "${trains_made}" || continue
    verdict=$(same_train "${signing}" "${sha}" "${main}" "${main_date}" "$@")
    if [[ ${verdict} == same ]]; then
      echo "${sha}"
      return
    fi
  done <<< "${trains}"
}

# Whether the train whose tip is `at` is, merge by merge from its tip
# back to `main`, each of `made`: two parents, the same rider, tree and
# words, and all authored and committed at the tip's one time, after
# `main_date` and no later than now, so it neither carries what wasn't
# merged, nor is dated as its main or before it, nor past now;
# and, where `signing` is true, signed,
# so a train pushed before the checkout signed isn't landed unsigned by
# one that now does. Whose signature it is isn't judged: the train is
# one this checkout pushed. It says `same` where it is, and nothing
# where it isn't or where git can't read it, so a train in doubt is
# made anew.
same_train() {
  local signing=$1 at=$2 main=$3 main_date=$4 i ours authored committed now
  local dated listed rider theirs_tree our_tree theirs_words our_words stamps is
  shift 4
  local -a made=("$@") parents
  now=$(date +%s)
  dated=$(git log -1 --no-show-signature --format=%ct "${at}" 2> /dev/null) ||
    return 0
  for ((i = ${#made[@]} - 1; i >= 0; i--)); do
    ours=${made[i]}
    listed=$(git rev-list --parents -n 1 "${at}" 2> /dev/null) || return 0
    read -ra parents <<< "${listed}"
    ((${#parents[@]} == 3)) || return 0
    rider=$(git rev-parse "${ours}^2")
    theirs_tree=$(git rev-parse "${at}^{tree}")
    our_tree=$(git rev-parse "${ours}^{tree}")
    theirs_words=$(git log -1 --no-show-signature --format=%B "${at}")
    our_words=$(git log -1 --no-show-signature --format=%B "${ours}")
    stamps=$(git log -1 --no-show-signature --format='%at %ct' "${at}")
    is=$(signed "${at}")
    [[ ${signing} != true || -n ${is} ]] || return 0
    # Quoted, so a rider's subject is matched as it is, never as a glob.
    [[ ${parents[2]} == "${rider}" ]] || return 0
    [[ ${theirs_tree} == "${our_tree}" ]] || return 0
    [[ ${theirs_words} == "${our_words}" ]] || return 0
    read -r authored committed <<< "${stamps}"
    ((authored == dated && committed == dated)) || return 0
    ((dated > main_date && dated <= now)) || return 0
    at=${parents[1]}
  done
  [[ ${at} == "${main}" ]] || return 0
  echo same
}

# The heads the train `tip` laid, a line each in order, onto whichever
# commit of `main`'s own line of first parents it was made on; nothing
# where its first parents reach none through merges alone, or where git
# can't read it.
riders_of() {
  local main=$1 at=$2 listed line heads=""
  local -a parents
  line=$(git rev-list --first-parent "${main}") || return 0
  while ! grep -qxF "${at}" <<< "${line}"; do
    listed=$(git rev-list --parents -n 1 "${at}") || return 0
    read -ra parents <<< "${listed}"
    ((${#parents[@]} == 3)) || return 0
    heads="${parents[2]}"$'\n'"${heads}"
    at=${parents[1]}
  done
  printf '%s' "${heads}"
}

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
# `said_begun` is the tip so said, or nothing.
#
# The branch is a word and no pass: whoever can push it can push
# main, so it gives nobody a power it lacks, but the pass it speaks
# of is kept on another machine. `MERGE_TRAIN_RIDES_ALONE=1` has a
# landing neither say it nor read another's.
said_begun=""
rides_alone=""
[[ ${MERGE_TRAIN_RIDES_ALONE:-} != 1 ]] || rides_alone=1
# Said once a tip of this landing's that carried other landings'
# heads got no yes: it carries none from then on, and still says
# its own word.
carries_none=""
# The passed tips whose heads the tip made last carries after its
# own, and those heads, in the order they ride.
carried_tips=()
carried_heads=()
# A tip that rides is held to this many seconds from its own date,
# five minutes inside what the gate holds it to: the gate reads it
# a moment later and would refuse the whole tip for one that aged
# out between the two reads.
rides_within=1500
takes_down() {
  local was=${said_begun}
  trap - EXIT
  [[ -n ${was} ]] || return 0
  said_begun=""
  drop "landing/${was}" "${was}" \
    "merge-train: couldn't delete landing/${was:0:12}, this landing's word."
}
says_begun() {
  [[ -z ${rides_alone} && -z ${said_begun} ]] || return 0
  if git push -q origin "$1:refs/heads/landing/$1"; then
    said_begun=$1
    trap takes_down EXIT
    echo "merge-train: this landing has said on origin that it has begun," \
      "as the branch landing/${1:0:12}. To stop it and keep its heads out" \
      "of main, run main's copy of this with: stop $1" >&2
    return 0
  fi
  echo "merge-train: origin wouldn't take landing/${1:0:12}, the word that" \
    "this landing has begun, as git says above, so no other landing" \
    "carries its heads. It goes on." >&2
}

# This landing's own word is read just before its push, as each word
# it carries is: `stop` takes it down, from any checkout, to keep the
# landing's heads out of main, and a landing whose word is gone, or
# can't be read, pushes nothing and says which last. One that said
# no word isn't asked, and `stop` doesn't reach it. Another landing
# whose clock reads the word over thirty minutes old takes it down
# too, as spent, and this one then pushes nothing either: its pass
# no longer carries. Until 12 December 2026 a landing read only the
# words it carried, and one stopped by its word landed all the same.
reads_own_word() {
  local word=${said_begun} listed at name stands="" ended=0
  [[ -n ${word} ]] || return 0
  listed=$(git ls-remote origin "refs/heads/landing/${word}" 2>&1) || ended=$?
  if ((ended != 0)); then
    takes_down
    echo "merge-train: this landing's word, origin's branch" \
      "landing/${word:0:12}, couldn't be read: ${listed//$'\n'/ }. Nothing" \
      "landed and nothing was pushed to main: land ${word} again." >&2
    exit 1
  fi
  while read -r at name; do
    [[ ${name} != "refs/heads/landing/${word}" ]] || stands=${at}
  done <<< "${listed}"
  [[ ${stands} != "${word}" ]] || return 0
  said_begun=""
  echo "merge-train: this landing's word, origin's branch" \
    "landing/${word:0:12}, was taken down, by a stop or as spent, so" \
    "nothing landed and nothing was pushed to main. Where its heads are" \
    "still to land, make the train again." >&2
  exit 1
}

# The first word of a tip this one carries that origin no longer
# holds at that tip, said as a clause, or nothing where each still
# stands. Only the branch itself counts, as `drop` reads one back.
# A read that fails is said as a word gone: the push goes on no
# word unread.
word_gone() {
  local each listed at name stands
  for each in "${carried_tips[@]}"; do
    if ! listed=$(git ls-remote origin "refs/heads/landing/${each}" \
      2> /dev/null); then
      echo "origin's branch landing/${each:0:12} couldn't be read just" \
        "before the push"
      return 0
    fi
    stands=""
    while read -r at name; do
      [[ ${name} != "refs/heads/landing/${each}" ]] || stands=${at}
    done <<< "${listed}"
    if [[ ${stands} != "${each}" ]]; then
      echo "origin's branch landing/${each:0:12} no longer stands there," \
        "as it did when the gate read it: its landing ended or took its" \
        "word back, or another took it down as spent"
      return 0
    fi
  done
}

# Which landings' heads ride after this one's own: `$1` is its passed
# tip, the rest its own heads in their order, and `carried_tips` and
# `carried_heads` are left saying which. The words are read as each
# tip is made again, oldest tip first, since a branch holds no time
# of its push and the oldest pass runs out first. A tip rides whole
# or not at all, and none rides that:
#
# - isn't named by its own whole id, or is this landing's own;
# - is dated ahead of this clock or more than `rides_within` seconds
#   back (over thirty minutes either way its word is taken down as
#   spent: one dated further ahead would stand until its date came,
#   and ride then on a pass older than any clock here says);
# - lays no head onto a main of main's own line, or one main holds
#   or that rides already (where main holds them all, its own
#   landing says so and takes its word down, and nothing is said);
# - was made on a main that main's own line no longer holds, read
#   from the tip as `laid_on` reads it: main was set back since,
#   and until the change after 11 December 2026's seventh the heads
#   of each main taken out rode with its own, put back by a landing
#   that named none of them;
# - main's gate, asked what tests it owes, doesn't answer for: its
#   tests are kept where its writer built them, not here;
# - doesn't merge clean after those before it.
#
# Each left out is said, with why, and is no stop for the rest. A
# branch under landing/ not named by the commit it stands at is no
# word: it is said, with how to take it down where its name holds
# no more than letters, digits and . _ / -, and where it stands
# at a train's merge dated over thirty minutes from this clock it
# is taken down as a spent word is, and said so, as each word taken
# down is; any other commit may be its writer's only copy, and is
# left. A read of origin that fails
# leaves this landing riding alone for this making.
rides_with() {
  local own_tip=$1 at try tree head heads sha ref now made age gate owed
  local held why words spent under own on name shown how when plain
  local -a theirs
  shift
  carried_tips=()
  carried_heads=()
  [[ -z ${rides_alone} && -z ${carries_none} ]] || return 0
  if ! git fetch -q --no-tags --prune origin \
    '+refs/heads/landing/*:refs/remotes/origin/landing/*' 2> /dev/null; then
    echo "merge-train: origin's landing/ branches couldn't be read, so this" \
      "tip carries no head but its own." >&2
    return 0
  fi
  words=$(git for-each-ref --sort=committerdate \
    --format='%(objectname) %(refname)' refs/remotes/origin/landing) || return 0
  [[ -n ${words} ]] || return 0
  gate=$(git show "${main_ref}:${below}scripts/merge-gate.sh" 2> /dev/null) || return 0
  # Each head is laid here as the making will lay it, unsigned and
  # pushed nowhere, to say whether the next merges clean after it.
  at=$(git rev-parse "${main_ref}")
  now=$(date +%s)
  for head in "$@"; do
    tree=$(merged "${at}" "${head}")
    [[ -n ${tree} ]] || return 0
    at=$(merge_of "${tree}" "${at}" "${head}" "${now}")
  done
  while read -r sha ref; do
    [[ ${sha} != "${own_tip}" ]] || continue
    made=$(git log -1 --no-show-signature --format=%ct "${sha}" 2> /dev/null) ||
      continue
    age=$((now - made))
    name=${ref#refs/remotes/origin/}
    when="${age} seconds back by this clock"
    ((age >= 0)) || when="$((-age)) seconds ahead of this clock"
    if [[ ${name} != "landing/${sha}" ]]; then
      # A name is its pusher's to choose, and the line that says it
      # is read by whoever lands, a seat that may run what it reads.
      # One holding more than letters, digits and . _ / - is not
      # said, and no command is made of it: until the change after
      # 11 December 2026's eighth both were, whatever it held.
      shown="origin's branch ${name}"
      how="Whoever pushed it takes it down: git push origin --delete ${name}"
      plain_name "${name}"
      if ((plain == 0)); then
        shown="a branch of origin's under landing/, whose name holds"
        shown+=" more than letters, digits and . _ / - and so isn't"
        shown+=" said here,"
        how="Whoever pushed it takes it down."
      fi
      under=$(laid_on "${sha}")
      if [[ -n ${under} ]] && ((age > 1800 || age < -1800)); then
        echo "merge-train: ${shown} stands at ${sha:0:12}, a train's" \
          "tip dated ${when}, over thirty minutes from it, so it is" \
          "taken down as a spent word is." >&2
        drop "${name}" "${sha}" "merge-train: couldn't delete it."
        continue
      fi
      echo "merge-train: ${shown} isn't named by the id of" \
        "the commit it stands at, ${sha:0:12}, so it is no landing's word" \
        "and nothing rides on it. ${how}" >&2
      continue
    fi
    if ((age > 1800 || age < -1800)); then
      # Said as it is taken down, with what this clock read: one
      # lander's clock over thirty minutes off takes down every live
      # word, and until the change after 11 December 2026's eighth it
      # said nothing, so no writer could read who took its word.
      echo "merge-train: origin's branch landing/${sha:0:12}, a landing's" \
        "word, is dated ${when}, over thirty minutes from it, so it is" \
        "taken down as spent." >&2
      spent="merge-train: couldn't delete landing/${sha:0:12}."
      drop "landing/${sha}" "${sha}" "${spent}"
      continue
    fi
    why=""
    ((age >= 0 && age <= rides_within)) ||
      why="it is dated ${age} seconds ago, not within ${rides_within}"
    heads=$(riders_of "${main_ref}" "${sha}")
    [[ -n ${why} || -n ${heads} ]] ||
      why="it lays no head onto a main of main's own line"
    if [[ -z ${why} ]]; then
      mapfile -t theirs <<< "${heads}"
      held=0
      for head in "${theirs[@]}"; do
        if git merge-base --is-ancestor "${head}" "${main_ref}"; then
          held=$((held + 1))
        elif [[ " $* ${carried_heads[*]:-} " == *" ${head} "* ]]; then
          why="${head:0:12}, a head of its, rides already"
        fi
      done
      ((held != ${#theirs[@]})) || continue
      ((held == 0)) || why="main holds ${held} of its ${#theirs[@]} heads"
    fi
    if [[ -z ${why} ]]; then
      # The merges of its own making, by their one date and words,
      # are fewer than the merges between it and main's line: one
      # between was a main, taken out since.
      under=$(laid_on "${sha}")
      own=0
      [[ -z ${under} ]] || own=$(wc -l <<< "${under}")
      on=${under##*$'\n'}
      if ((${#theirs[@]} > own)); then
        why="main's own line doesn't hold ${on:0:12}, the main it was"
        why+=" made on, so what was taken out of main would ride with it"
        [[ -n ${on} ]] ||
          why="its merges aren't a making's, so nothing says its main"
      fi
    fi
    if [[ -z ${why} ]]; then
      owed=0
      bash -s -- --owes "${sha}" <<< "${gate}" > /dev/null 2>&1 || owed=$?
      ((owed == 0)) ||
        why="main's gate, asked what tests it owes, ended ${owed} of it here"
    fi
    if [[ -z ${why} ]]; then
      try=${at}
      for head in "${theirs[@]}"; do
        tree=$(merged "${try}" "${head}")
        if [[ -z ${tree} ]]; then
          why="${head:0:12}, a head of its, doesn't merge clean after"
          why+=" those before it"
          break
        fi
        try=$(merge_of "${tree}" "${try}" "${head}" "${now}")
      done
    fi
    if [[ -n ${why} ]]; then
      echo "merge-train: ${sha:0:12}, whose landing origin says has begun," \
        "isn't carried: ${why}." >&2
      continue
    fi
    at=${try}
    carried_tips+=("${sha}")
    carried_heads+=("${theirs[@]}")
  done <<< "${words}"
}

# The merge on `main`'s own line that laid `head`, and after a space
# the tip of the train that merge is of: the last merge above it on
# that line dated as it is and worded as the making words its own.
# Nothing where no merge on that line laid the head.
landed_as() {
  local main=$1 head=$2 merge="" tip dated said words each above
  merge=$(git rev-list --first-parent --parents "${main}" |
    awk -v head="${head}" '$3 == head && !found { print $1; found = 1 }') ||
    return 0
  [[ -n ${merge} ]] || return 0
  tip=${merge}
  dated=$(git log -1 --no-show-signature --format=%ct "${merge}")
  above=$(git rev-list --first-parent --reverse --parents "${merge}..${main}")
  while read -r each _ head; do
    [[ -n ${each} && -n ${head} ]] || break
    words="Merge ${head:0:12} on the merge train"
    said=$(git log -1 --no-show-signature --format='%at %ct %s' "${each}")
    [[ ${said} == "${dated} ${dated} ${words}" ]] || break
    tip=${each}
  done <<< "${above}"
  echo "${merge} ${tip}"
}

# Main moved again under `tip`, the passed tip `passed_at` made again,
# while it was judged, type-checked or pushed: its heads are laid onto
# main once more. Where `$4` is said nothing moved: the tip carried
# other landings' heads and was refused, or didn't type-check, so it
# is laid once more with none carried, as it is for the rest of this
# landing. A round that ended in a push main refused, which
# `$3` says, cost the landing a whole check and is counted: three at
# most in one landing, so a main that never rests ends it, told to
# land again rather than to build what passed. A round that ended
# before its push, the gate having found main moved, or the landing
# itself as it waited its turn or as cargo checked, cost no whole
# check and is not counted: until the change after 10 December 2026's
# sixth each was, and a landing main moved under four times in ten
# minutes ended there, its writer sent back to land again. Counted or
# not, no heads are laid again once the landing has lasted as long as
# a pass carries, `lasts_at_most` seconds: the gate would refuse the
# pass by then, and nothing here goes round with no end.
lay_once_more() {
  local passed_at=$1 tip=$2 pushed=${3:-}
  if ((SECONDS >= lasts_at_most)); then
    echo "merge-train: main has moved under ${passed_at:0:12} and under each" \
      "of the ${made_again} tips made of it here, ${tip:0:12} the last, for" \
      "${SECONDS} seconds, as long as a pass carries or as it was told to go" \
      "on, so nothing landed: land ${passed_at} again, and where the gate" \
      "says its pass is too old, make the train again." >&2
    exit 1
  fi
  if [[ -n ${pushed} ]]; then
    if ((lost_pushes >= 3)); then
      # The tips made, not the times laid: until the change after
      # 7 December 2026 a tip that held main when read was counted among
      # those made of it.
      echo "merge-train: main has moved under ${passed_at:0:12} and under each" \
        "of the ${made_again} tips made of it here, ${tip:0:12} the last, so" \
        "nothing landed. Its pass still carries while it is fresh: land" \
        "${passed_at} again." >&2
      exit 1
    fi
    lost_pushes=$((lost_pushes + 1))
  fi
  # A tip that passed as it is says so of itself in the landing's own
  # words, as any tip main moved under does.
  if [[ -n ${4:-} ]]; then
    carries_none=1
    echo "merge-train: so the heads of ${passed_at:0:12} are laid once more," \
      "none carried with them from here on." >&2
  elif [[ ${passed_at} != "${tip}" ]]; then
    echo "merge-train: main moved again under ${tip:0:12}, so the heads of" \
      "${passed_at:0:12} are laid once more." >&2
  fi
  land_train "${passed_at}"
}

# Where a tip made again is laid and type-checked: beside the record
# of this checkout's trains, so the build kept there is this
# checkout's own and goes when it does.
checks_laid="$(git rev-parse --path-format=absolute --git-common-dir)/merge-train-check"

# One landing at a time lays and checks there: two at once from trees
# of one checkout would each have cargo read what the other laid.
# `held` there is a link naming the process that holds it, made in one
# step, so no two make it. One whose process is gone is taken away
# under `held.breaking`, made the same way, so one landing alone takes
# it and none takes a living one's; a process that can't be seen from
# here, as one in another container, is taken for gone. One that
# lives is waited for, said once, and so is one that lives and is
# taking the folder over: until the change after 10 December 2026's
# fourth a landing went round that one with no rest and no word. It
# is let go as the landing ends, however it ends, and by `lets_go`
# once cargo has answered; a landing lets go of its own hold alone,
# where until that change it took away whoever's stood there.
#
# The link names the process by its number and, after a `.`, by when
# it began, as the kernel counts that: a number is given again once
# its process is gone, and until that change a landing waited with
# no end for a holder killed outright whose number another process,
# or a thread of one, had since. A number alone, as a machine with
# no /proc writes and as landings wrote before, is read as before,
# but none that isn't above zero, which the shell would answer for
# as its own group. A holder named with its beginning whose line in
# /proc can't be read from here, as by a landing in a fence with no
# /proc, or where /proc shows another user's process and not its
# line, is asked after as a number alone is: until the change after
# 10 December 2026's fifth such a landing took a living holder for
# gone and checked beside it. Another user's holder that neither
# the shell nor /proc answers for, as in a fence with no /proc or
# under a /proc that hides it whole, is still read as gone. And a
# number given again to a process of this user, where the holder's
# beginning can't be read, is waited for as the holder would be.
#
# A wait ends the landing once it has lasted as long as a pass
# carries, and so does a folder that can't be taken over from a
# holder that is gone, which is tried again each second and said
# once: until that change a landing went round such a folder with
# no rest, no word and no end. A holder that neither ends nor lets
# go would otherwise hold every landing of the checkout with it.
# The gate is asked before the wait and not after it where main
# stands unmoved, so a landing that waited can push on a pass
# older than one carries, by as long as it waited and cargo then
# took. `MERGE_TRAIN_WAITS`, a number of seconds below what a pass
# carries, shortens the wait and never lengthens it.
#
# Whether a process lives is asked of the shell itself and of /proc,
# never of `ps`: a room, or the sandbox these scripts' cases run in,
# may have none on its path, and a `ps` that can't be run would read
# every living holder as gone. The shell's `kill -0` answers for a
# process of this user; /proc, where there is one, for another's.
# `alive` holds the answer: 1, or nothing for one that is gone;
# `began` when process `$1` began, the twenty-second word of its
# line in /proc past the name's `)`, or nothing where it has none
# or has ended and waits only to be counted; `unread` 1 where that
# line couldn't be read, so that nothing is known of its beginning.
alive=""
began=""
unread=""
holds_as=""
waited_turn=""
waits_at_most=1800
if [[ ${MERGE_TRAIN_WAITS:-} =~ ^[0-9]+$ ]] && ((MERGE_TRAIN_WAITS < waits_at_most)); then
  waits_at_most=${MERGE_TRAIN_WAITS}
fi
# How long a landing goes on laying its heads again, in seconds: as
# long as a pass carries. `MERGE_TRAIN_LASTS`, a number of seconds
# below that, shortens it and never lengthens it.
lasts_at_most=1800
if [[ ${MERGE_TRAIN_LASTS:-} =~ ^[0-9]+$ ]] && ((MERGE_TRAIN_LASTS < lasts_at_most)); then
  lasts_at_most=${MERGE_TRAIN_LASTS}
fi
# How often a landing reads main while cargo type-checks its tip, in
# seconds. It is the one look by time here: `looks` below, begun as
# cargo is asked and ended as cargo ends or is stopped, and by itself
# within one look of the landing's own end, however that ended, and
# at the latest once it has looked for as long as a landing lasts.
# Of a landing ended outright it stands one look more, as the header
# says; of any other, nothing once the landing is gone.
looks_every=5
# The process group cargo runs in while it type-checks, and the one
# `looks` runs in: each a group of its own, so that stopping it ends
# all it started. Empty where none runs.
checking=""
looking=""
begins() {
  local line="" words=()
  began=""
  unread=1
  [[ -r /proc/$1/stat ]] || return 0
  { read -r line < "/proc/$1/stat"; } 2> /dev/null || return 0
  unread=""
  line=${line##*) }
  read -r -a words <<< "${line}"
  [[ ${words[0]:-} == Z ]] || began=${words[19]:-}
}
lives() {
  local number=${1%%.*} from=""
  alive=""
  [[ $1 != *.* ]] || from=${1#*.}
  [[ ${number} =~ ^[1-9][0-9]*$ ]] || return 0
  if [[ -n ${from} ]]; then
    begins "${number}"
    if [[ -z ${unread} ]]; then
      [[ ${began} != "${from}" ]] || alive=1
      return 0
    fi
  fi
  if kill -0 "${number}" 2> /dev/null || [[ -d /proc/${number} ]]; then
    alive=1
  fi
}
holds_check() {
  local held="${checks_laid}/held" by="" tries=0 doing="" since=${SECONDS}
  local told="" named="" last="" last_since=0 takes=0 rounds=0
  local stuck_since=0 stuck_told=""
  waited_turn=""
  mkdir -p "${checks_laid}"
  begins "$$"
  holds_as="$$${began:+.${began}}"
  until ln -s "${holds_as}" "${held}" 2> /dev/null; do
    if ! by=$(readlink "${held}" 2> /dev/null); then
      tries=$((tries + 1))
      ((tries > 3)) || continue
      echo "merge-train: ${held} can't be made, so no tip made again can be" \
        "type-checked here and nothing landed." >&2
      exit 1
    fi
    doing="type-checking its tip"
    named=${held}
    lives "${by}"
    if [[ -z ${alive} ]]; then
      if ln -s "${holds_as}" "${held}.breaking" 2> /dev/null; then
        by=$(readlink "${held}" 2> /dev/null) || by=""
        lives "${by}"
        [[ -z ${by} || -n ${alive} ]] || rm -f "${held}" 2> /dev/null || :
        rm -f "${held}.breaking" 2> /dev/null || :
        takes=$((takes + 1))
        ((takes > 1)) || continue
      elif by=$(readlink "${held}.breaking" 2> /dev/null); then
        lives "${by}"
        if [[ -z ${alive} ]]; then
          echo "merge-train: a landing that ended as it took over ${held} left" \
            "${held}.breaking, so nothing landed: remove it and land again." >&2
          exit 1
        fi
        doing="taking the folder its tip is checked in"
        named=${held}.breaking
      fi
    fi
    waited_turn=1
    if [[ -n ${alive} ]]; then
      [[ -n ${told} ]] ||
        echo "merge-train: another landing in this checkout, process ${by%%.*}," \
          "is ${doing}: this one waits for it." >&2
      told=1
      rounds=0
      if [[ ${by} != "${last}" ]]; then
        last=${by}
        last_since=${SECONDS}
      fi
      if ((SECONDS - since >= waits_at_most)); then
        echo "merge-train: this landing waited $((SECONDS - since)) seconds for" \
          "${held}, as long as a pass carries or as it was told to wait, the" \
          "last $((SECONDS - last_since)) of them for process ${by%%.*}, which" \
          "${named} names, so nothing landed. Where that process is no" \
          "landing, end it or remove ${named}; then land again." >&2
        exit 1
      fi
    else
      rounds=$((rounds + 1))
      ((rounds != 1)) || stuck_since=${SECONDS}
      if ((rounds == 3)) && [[ -z ${stuck_told} ]]; then
        echo "merge-train: ${held} names a landing that is gone, and this one" \
          "can't take the folder over: ${held}.breaking can be neither made" \
          "nor read as a link, or ${held} can't be removed. It tries again" \
          "each second." >&2
        stuck_told=1
      fi
      if ((SECONDS - since >= waits_at_most)); then
        echo "merge-train: this landing waited $((SECONDS - since)) seconds for" \
          "${held}, as long as a pass carries or as it was told to wait, the" \
          "last $((SECONDS - stuck_since)) of them to take it over from a" \
          "landing that is gone, so nothing landed. See that ${checks_laid}" \
          "can be written, remove ${held}.breaking where it is no link, then" \
          "land again." >&2
        exit 1
      fi
    fi
    sleep 1
  done
  trap 'lets_go; takes_down' EXIT
}
# Ends the process group `$1`, all of it: asked to end, and where any
# of it still lives five seconds on, killed. A group already gone is
# left as it is.
stops() {
  local group=$1 tries=0
  kill -TERM -- "-${group}" 2> /dev/null || return 0
  while kill -0 -- "-${group}" 2> /dev/null && ((tries < 100)); do
    tries=$((tries + 1))
    ((tries != 50)) || kill -KILL -- "-${group}" 2> /dev/null || :
    sleep 0.1 2> /dev/null || sleep 1
  done
  wait "${group}" 2> /dev/null || :
}
# Reads main each `looks_every` seconds while cargo type-checks the
# tip `$1`, and says in merge-train-check/moved.HOLDER, the holder
# this landing, where the remote's main is a commit the tip doesn't
# hold. The file is named for the landing so that it acts on its own
# reader's word alone: until the change after 10 December 2026's
# seventh every reader wrote the one file, and one left by a landing
# ended outright stopped the next landing's cargo. Main is the line
# whose ref is main's own name, since git lists every ref whose name
# ends as the one asked does: until that change the first line was
# taken, and a branch named `a/refs/heads/main` was read as main and
# stopped every check. What the tip holds is asked of the tip: until
# that change the remote's main was held against what this checkout
# had read of main last, so an older main, answered by a copy of the
# remote that lags, was taken for moved, and a main that a peer's
# push from this checkout had moved as the tip was laid was not. A
# commit this checkout doesn't have is one the tip doesn't hold. A
# read that fails, or answers with no main, says nothing: main is
# not taken for moved on it, cargo runs on, and the push says
# whether main moved. It alone asks the remote while cargo checks,
# and the landing reads only what it says there, so a read that
# never answers holds no landing. It stops looking once the landing
# is gone or has lasted as long as one may; the landing ends it
# sooner, as cargo ends.
looks() {
  local tip=$1 answer="" sha="" ref="" main_at="" looked=0
  while kill -0 "$$" 2> /dev/null && ((looked * looks_every < lasts_at_most)); do
    sleep "${looks_every}"
    looked=$((looked + 1))
    answer=$(git -c http.lowSpeedLimit=1 -c http.lowSpeedTime=30 \
      ls-remote origin refs/heads/main 2> /dev/null) || continue
    main_at=""
    while read -r sha ref; do
      [[ ${ref} != refs/heads/main ]] || main_at=${sha}
    done <<< "${answer}"
    [[ ${main_at} =~ ^[0-9a-f]{40,64}$ ]] || continue
    git merge-base --is-ancestor "${main_at}" "${tip}" 2> /dev/null ||
      : > "${checks_laid}/moved.${holds_as}"
  done
}
# Ends a landing whose tip `$2`, the passed tip `$1` made again,
# couldn't be laid in `$3`.
unlaid() {
  echo "merge-train: ${2:0:12}, which is ${1:0:12} made again," \
    "couldn't be laid in $3 to be type-checked, so nothing landed:" \
    "git or tar says why above. Build the checks at ${2:0:12}, pushed" \
    "as train/${2:0:12}, then land that." >&2
  exit 1
}
# Lays `tip`, the passed tip `passed_at` made again, afresh in `tree`,
# so no file of a tip laid before it is checked with it, each file
# dated as it is laid, since git keeps no dates and cargo builds by
# them; then a file that is byte for byte what the tree laid last
# held in its place is given the date it had there, and that tree is
# taken away. Until the change after 10 December 2026's sixth every
# file was dated as laid, so cargo checked each tip made again from
# its first line of our own code, whatever main had gained. The bytes
# are compared, never a record of what was laid: a file changed by
# hand there since is dated as laid. It ends the landing where the
# tip can't be laid.
lays() {
  local passed_at=$1 tip=$2 tree=$3 new="$3.new" list="$3.files" file="" was="" up=""
  rm -rf "${new}" || unlaid "${passed_at}" "${tip}" "${tree}"
  mkdir -p "${new}" || unlaid "${passed_at}" "${tip}" "${tree}"
  # Asked from the checkout's top, wherever the landing was asked
  # from: from a folder below it git would lay that folder alone,
  # with no flake to name a shell by.
  up=$(git rev-parse --show-cdup) || unlaid "${passed_at}" "${tip}" "${tree}"
  git -C "${up}" archive "${tip}" | tar -xm -C "${new}" ||
    unlaid "${passed_at}" "${tip}" "${tree}"
  if [[ -d ${tree} ]]; then
    find "${new}" -type f -print0 > "${list}" ||
      unlaid "${passed_at}" "${tip}" "${tree}"
    while IFS= read -r -d '' file; do
      was="${tree}/${file#"${new}/"}"
      [[ -f ${was} && ! -L ${was} ]] || continue
      cmp -s "${was}" "${file}" || continue
      touch -r "${was}" "${file}" || unlaid "${passed_at}" "${tip}" "${tree}"
    done < "${list}"
    rm -f "${list}"
  fi
  rm -rf "${tree}" || unlaid "${passed_at}" "${tip}" "${tree}"
  mv "${new}" "${tree}" || unlaid "${passed_at}" "${tip}" "${tree}"
}
lets_go() {
  local by=""
  [[ -z ${checking} ]] || stops "${checking}"
  [[ -z ${looking} ]] || stops "${looking}"
  checking=""
  looking=""
  rm -f "${checks_laid}/moved.${holds_as}" 2> /dev/null || :
  by=$(readlink "${checks_laid}/held" 2> /dev/null) || by=""
  [[ ${by} != "${holds_as}" ]] || rm -f "${checks_laid}/held"
  trap takes_down EXIT
}

# Whether `tip`, the passed tip `passed_at` made again, type-checks:
# its tree as git holds it, laid afresh so no file of a tip laid
# before it is checked with it, each file dated as it is laid, since
# git keeps no dates and cargo builds by them, and
# asked of cargo in the dev shell that tree names. It ends the
# landing where the answer is no, and where there is none: a check
# that couldn't run has said nothing of the tip, and its pass was
# kept at another. The shell is named by the tree's path, as a
# folder and no repository: laid in a git folder, it would otherwise
# be taken for a part of the checkout that git doesn't keep, and
# refused. What is asked is clippy, every warning refused, as the
# check built at main asks it: it type-checks as `cargo check`
# does and costs about what that cost, and a lint that two
# landings break together is refused here and not at main. It is
# asked by its program's own name, `cargo-clippy clippy`, and not
# as `cargo clippy`: clippy is no command built into cargo, so an
# alias named `clippy` in a cargo config, the tip's own or one of
# the checkout the tip is laid in, answers in its place, and one
# that ran some other thing and ended well would land a tip that
# doesn't compile, which no alias could do to `cargo check`. The
# lander's own compiler flags are taken out of what cargo is given
# (`RUSTFLAGS`, `CARGO_ENCODED_RUSTFLAGS`, `CARGO_BUILD_RUSTFLAGS`):
# with `--cap-lints allow` among them every lint would pass, and
# the landing would say of the tip what was true of its lander.
# So is the lander's `CARGO`: clippy asked by its own name runs
# what that names, where `cargo clippy` had cargo set it, and one
# naming a thing that ends well would land a tip that doesn't
# compile; with none given clippy finds the dev shell's cargo.
# A wrapper named for the compiler is taken out too, by
# `RUSTC_WRAPPER` given empty, which names none whatever the
# lander's own word or a cargo config says, the tip's own tree's
# among them: one that ended well whatever it was given would land
# a tip that doesn't compile, as it would have under the
# type-check. What a cargo config names besides, a compiler, an
# alias for another command or flags for the compiler, is trusted
# as it was when cargo was asked to type-check. The
# lint is read off the first note of one that cargo gives, and
# where its first error has a code, or it gives no such note, the
# tip is said as one that doesn't type-check. Cargo is given
# nothing to read: what the shell was given
# is this script, as the header says to run it, and none of it is
# cargo's. Its words are asked in no colour, whatever the shell
# asks of cargo, since its no is read off them: until the change
# after 10 December 2026's third a tip that didn't compile, said in
# colour, was named to build the checks at. It is asked so on
# cargo's own line as well as through the shell, which a dev shell
# could set otherwise. Cargo says nothing until it has
# ended, so the landing says first that it asks. A landing that
# waited its turn reads main once more before it asks: the one it
# waited for has likely moved main, and until the change after 10
# December 2026's fourth cargo was asked of a tip that could no
# longer land. `main_moved` then says so, and nothing was asked.
# The one waited for lets go before it pushes, so this read often
# finds main unmoved yet: cargo is then asked of a tip the push
# refuses, as before that change, and the read saves the asking
# only where the other's push is in first.
main_moved=""
# Said where a tip carrying other landings' heads didn't type-check.
unjoined=""
type_checks() {
  local passed_at=$1 tip=$2 tree="${checks_laid}/tree" said="" ended=0 first place
  local lint="" fault="doesn't type-check"
  local heard="${checks_laid}/said"
  main_moved=""
  unjoined=""
  holds_check
  if [[ -n ${waited_turn} ]] && git fetch -q --no-tags origin "${main_fetched}" &&
    ! git merge-base --is-ancestor "${main_ref}" "${tip}"; then
    lets_go
    main_moved=1
    return 0
  fi
  echo "merge-train: ${tip:0:12}, which is ${passed_at:0:12} made again, is" \
    "type-checked before it lands, and cargo says nothing until it ends:" \
    "clippy is what's asked, every warning refused," \
    "one minute to five where a build is kept here, more where none is yet." >&2
  mkdir -p "${checks_laid}/target"
  lays "${passed_at}" "${tip}" "${tree}"
  # What any reader said before this check, this landing's own or one
  # left by a landing that is gone, is of no tip asked now.
  rm -f "${checks_laid}/moved" "${checks_laid}"/moved.*
  # Nor is what cargo said of a tip laid before: where this one
  # holds no folder for the crate cargo is never asked, and the
  # words read below would be another tip's.
  : > "${heard}"
  set -m
  (cd "${tree}/${crate}" && CARGO_TARGET_DIR="${checks_laid}/target" CARGO_TERM_COLOR=never \
    exec env -u RUSTFLAGS -u CARGO_ENCODED_RUSTFLAGS -u CARGO_BUILD_RUSTFLAGS -u CARGO \
    RUSTC_WRAPPER= nix develop "path:${tree}${shell:+#${shell}}" -c cargo-clippy clippy \
    --color never --locked --all-targets -- -D warnings > "${heard}" 2>&1 < /dev/null) &
  checking=$!
  looks "${tip}" &
  looking=$!
  set +m
  while kill -0 "${checking}" 2> /dev/null; do
    if [[ -e ${checks_laid}/moved.${holds_as} ]]; then
      lets_go
      echo "merge-train: main moved under ${tip:0:12} as it was type-checked," \
        "so cargo was stopped, with all it had started." >&2
      main_moved=1
      return 0
    fi
    sleep 0.2 2> /dev/null || sleep 1
  done
  wait "${checking}" 2> /dev/null || ended=$?
  checking=""
  said=$(< "${heard}") || said=""
  lets_go
  ((ended)) || return 0
  if grep -q '^error: could not compile' <<< "${said}"; then
    first=$(grep -m 1 -E '^error(\[E[0-9]+\])?:' <<< "${said}") || first=""
    place=$(grep -m 1 -E '^ *--> ' <<< "${said}") || place=""
    place=${place##*--> }
    # A lint's no names its lint in a note, and an error with a code
    # is the compiler's own, whatever lint is noted after it.
    if [[ ${first} != "error["* ]]; then
      lint=$(grep -m 1 -oE "\`-D [A-Za-z0-9_:-]+\` implied by" <<< "${said}") || lint=""
      lint=${lint#*-D }
      lint=${lint%%\`*}
    fi
    [[ -z ${lint} ]] || fault="doesn't pass clippy: the lint ${lint}"
    # With other landings' heads in it, whose it is isn't known: it
    # is laid once more with none of them, and a no there is its own.
    if ((${#carried_heads[@]} > 0)); then
      echo "merge-train: ${tip:0:12}, which is ${passed_at:0:12} made again" \
        "and carries ${#carried_heads[@]} heads of other landings," \
        "${fault}. Cargo's first word of it:" \
        "${first}${place:+, at ${place}}. The tips it carried:" \
        "${carried_tips[*]}." >&2
      unjoined=1
      return 0
    fi
    if [[ -n ${lint} ]]; then
      echo "merge-train: ${tip:0:12}, which is ${passed_at:0:12} made again," \
        "doesn't pass clippy, so nothing landed and nothing was pushed to" \
        "main: the lint ${lint}${place:+, at ${place}}. Cargo's first word" \
        "of it: ${first}. What main gained since ${passed_at:0:12} passed" \
        "and what its heads bring don't pass clippy as one on this" \
        "machine: mend the head on main as it is now, and make the train" \
        "again." >&2
      exit 1
    fi
    echo "merge-train: ${tip:0:12}, which is ${passed_at:0:12} made again," \
      "doesn't type-check, so nothing landed. Cargo's first word of it:" \
      "${first}${place:+, at ${place}}. What main gained since" \
      "${passed_at:0:12} passed and what its heads bring no longer build as" \
      "one: mend the head on main as it is now, and make the train again." >&2
    exit 1
  fi
  # Nor is a tip that carries named to be built at and landed where
  # cargo couldn't be asked: landed so, no word of those it carries
  # would be read. Until the change after 11 December 2026's seventh
  # it was, other landings' heads in it and unsaid.
  if ((${#carried_heads[@]} > 0)); then
    echo "merge-train: ${tip:0:12}, which is ${passed_at:0:12} made again" \
      "and carries ${#carried_heads[@]} heads of other landings," \
      "couldn't be type-checked here: the check ended ${ended} with no" \
      "word from cargo that it doesn't compile, saying last:" \
      "${said##*$'\n'}. The tips it carried: ${carried_tips[*]}." >&2
    unjoined=1
    return 0
  fi
  echo "merge-train: ${tip:0:12}, which is ${passed_at:0:12} made again," \
    "couldn't be type-checked here, so nothing landed: \`nix develop" \
    "path:${tree}${shell:+#${shell}} -c cargo-clippy clippy --color never --locked --all-targets" \
    "-- -D warnings\`${crate:+, asked in its folder ${crate},} ended ${ended}" \
    "with no word from" \
    "cargo that it doesn't compile, saying last: ${said##*$'\n'}" >&2
  echo "merge-train: so the pass at ${passed_at:0:12} carries nowhere by" \
    "itself: build the checks at ${tip:0:12}, pushed as" \
    "train/${tip:0:12}, then land that." >&2
  exit 1
}

land_train() {
  local tip signing
  # What a round before this one carried is none of this round's.
  carried_tips=()
  carried_heads=()
  tip=$(known "${1:?Name the tip of the train: ${usage}}")
  signing=$(signs)
  git fetch -q --no-tags origin "${main_fetched}"
  # Landed already, as where the word that it had never reached who
  # landed it: nothing is left to judge or to count.
  if git merge-base --is-ancestor "${tip}" "${main_ref}"; then
    echo "merge-train: main already holds ${tip:0:12}, so there's nothing" \
      "to land."
    return
  fi
  # Main moved under the tip while its checks ran: until 7 December 2026
  # it was sent back to be made and built again, about three minutes a
  # time, and one writer's tip went back three times running. Its heads
  # are laid again, in their order, onto main as it is now, and where
  # each still merges cleanly the gate is asked whether the pass kept at
  # the tip named carries to the one made again; the gate reads both
  # tips itself and takes nothing here on trust. A head that no longer
  # merges, or that main has since taken, leaves the tip made again for
  # its checks to be built at.
  local passed_at="" heads again
  if ! git merge-base --is-ancestor "${main_ref}" "${tip}"; then
    heads=$(riders_of "${main_ref}" "${tip}")
    if [[ -z ${heads} ]]; then
      # A main set back past a commit that isn't a train's merge reads
      # so too, and is said as what it is; nothing could be laid.
      ends_odd_record "${tip}"
      ends_set_back "${tip}" "${main_ref}" ""
      echo "merge-train: main moved under ${tip:0:12}, which isn't a train made" \
        "on a main of main's own line, so it can't be made again from its" \
        "heads: make the train on main, naming each head." >&2
      exit 1
    fi
    local -a riding
    mapfile -t riding <<< "${heads}"
    # Landed already as a tip made again, or head by head some other
    # way: until 7 December 2026 landing it again failed on "nothing
    # rides", where a train landed as it was made says main holds it.
    local head held=yes
    for head in "${riding[@]}"; do
      git merge-base --is-ancestor "${head}" "${main_ref}" || held=no
    done
    if [[ ${held} == yes ]]; then
      # Which merge of main's laid each, and of which train: where
      # another landing carried it, that merge is the one its writer
      # names, and the train is one this checkout has no record of.
      local as where="" whose
      for head in "${riding[@]}"; do
        as=$(landed_as "${main_ref}" "${head}")
        [[ -n ${as} ]] || continue
        whose="which this checkout made"
        grep -qxF "${as##* }" "${trains_made}" 2> /dev/null ||
          whose="which another checkout made, carrying it"
        where+=" ${head} is the rider of main's merge ${as%% *}, of the"
        where+=" train ${as##* }, ${whose}."
      done
      echo "merge-train: main already holds each head ${tip:0:12} laid, so" \
        "there's nothing to land.${where}"
      return
    fi
    # The record is read from here on, so its word is judged here,
    # after both looks for a tip already landed, which are said as
    # landed whatever the record reads, and before anything is laid
    # or pushed.
    ends_odd_record "${tip}"
    # Set back and then moved on: nothing is laid onto such a main.
    ends_set_back "${tip}" "${main_ref}" \
      "Laid again, the riders of each main taken out would ride with its own and put back what was taken out."
    echo "merge-train: main moved under ${tip:0:12}, so its heads are laid" \
      "again, in their order, onto main as it is now." >&2
    # Made in this shell, never one of its own, so whatever stops the
    # making stops the landing, saying why; what it says of the train
    # made is for one who builds it, and is said here only where the
    # pass doesn't carry.
    laying_again=${tip}
    # After its own heads, those of each landing origin says has
    # begun, read anew at each making.
    rides_with "${tip}" "${riding[@]}"
    local meant=${heads}
    if ((${#carried_heads[@]} > 0)); then
      echo "merge-train: after them it lays ${#carried_heads[@]} more, the" \
        "heads of ${#carried_tips[@]} landings origin says have begun:" \
        "${carried_heads[*]}." >&2
      for head in "${carried_heads[@]}"; do
        meant+=$'\n'"${head}"
      done
      make_train "${riding[@]}" "${carried_heads[@]}" > /dev/null
    else
      make_train "${riding[@]}" > /dev/null
    fi
    laying_again=""
    made_again=$((made_again + 1))
    passed_at=${tip}
    tip=${last_train}
    again=$(riders_of "${main_ref}" "${tip}")
    if [[ ${again} != "${meant}" ]] && ((${#carried_heads[@]} > 0)); then
      echo "merge-train: ${tip:0:12} doesn't lay each head as it was read to" \
        "ride (above says which was left off)." >&2
      lay_once_more "${passed_at}" "${tip}" "" alone
      return
    fi
    if [[ ${again} != "${heads}" ]] && ((${#carried_heads[@]} == 0)); then
      echo "merge-train: main moved under ${passed_at:0:12}, and not each of its" \
        "heads rides on main now (above says which was left off), so its pass" \
        "doesn't carry: build the checks at ${tip:0:12}, pushed as" \
        "train/${tip:0:12}, then land that." >&2
      exit 1
    fi
  else
    # Main is the tip's own or behind it: the push is held by the
    # record, so its word is judged before that.
    ends_odd_record "${tip}"
  fi
  local among signed_as
  among=$(signed_among "${main_ref}" "${tip}")
  signed_as=$(signed_of "${among%% *}" "${among##* }")
  # A checkout that signs lands only a train whose every merge is: until
  # 4 December 2026 making the train again passed an unsigned one over,
  # but landing still took it, saying so only once main had moved.
  if [[ ${signing} == true && ${among%% *} != "${among##* }" ]]; then
    echo "merge-train: this checkout signs its commits, and train" \
      "${tip:0:12} has ${signed_as}, so it doesn't land: make the train" \
      "again, which signs it." >&2
    exit 1
  fi
  # A train made elsewhere lands as the gate lets it, and a checkout
  # that signs asks no more of it than a header on each merge, which
  # this checkout didn't write: until 5 December 2026 landing called
  # such a train signed just as it does one made here. The record is of
  # tips this checkout pushed, so one it lost, or a clone that never
  # made a train, says the same of a train made here. A train with no
  # merge signed has no header to doubt. It is read here, before main
  # moves, so nothing after that can fail for it.
  local only=""
  if [[ ${among%% *} != 0 ]] && ! grep -qxF "${tip}" "${trains_made}" 2> /dev/null; then
    only=" This checkout has no record of making this train, so all it"
    only+=" knows of those merges is their headers, which anyone who can"
    only+=" push a branch can write."
  fi
  # What the gate says of the tip is kept as well as how it ended, and
  # said on as it was.
  local refused=0 gate_said=""
  if [[ -n ${passed_at} ]] && ((${#carried_tips[@]} > 0)); then
    gate_said=$(git show "${main_ref}:${below}scripts/merge-gate.sh" |
      bash -s -- --remade "${passed_at}" "${tip}" "${carried_tips[@]}") ||
      refused=$?
  elif [[ -n ${passed_at} ]]; then
    gate_said=$(git show "${main_ref}:${below}scripts/merge-gate.sh" |
      bash -s -- --remade "${passed_at}" "${tip}") || refused=$?
  else
    gate_said=$(git show "${main_ref}:${below}scripts/merge-gate.sh" |
      bash -s -- "${tip}") || refused=$?
  fi
  [[ -z ${gate_said} ]] || printf '%s\n' "${gate_said}"
  # The gate's refusals end 1 or 3. Any other end is no verdict: git
  # failed under it, or it was stopped, or main's copy of it couldn't
  # be read. Until the change after 7 December 2026 that was read as
  # the gate's own no, and a tip made again was told no build would
  # change it and to make the train again. The gate ends 4 where what
  # failed under it ended as its refusals do, so a 1 or a 3 is its own.
  # A tip that carries other landings' heads and gets no yes is laid
  # once more with none of them, whatever the gate's end: what it
  # refused may be theirs, and this landing's own pass is asked of
  # again alone, where a no is its own.
  if ((refused != 0 && ${#carried_tips[@]} > 0)); then
    git fetch -q --no-tags origin "${main_fetched}"
    if ! git merge-base --is-ancestor "${main_ref}" "${tip}"; then
      lay_once_more "${passed_at}" "${tip}"
      return
    fi
    echo "merge-train: the gate gave no yes of ${tip:0:12}, which carries" \
      "${#carried_heads[@]} heads of other landings." >&2
    lay_once_more "${passed_at}" "${tip}" "" alone
    return
  fi
  if ((refused != 0 && refused != 1 && refused != 3)); then
    echo "merge-train: the gate ended ${refused} without judging ${tip:0:12}," \
      "so nothing landed, and nothing is said of its checks. What stopped" \
      "it is said above: land ${passed_at:-${tip}} again." >&2
    exit 1
  fi
  # The gate's yes is the line it says of the tip, that it holds main,
  # and ending well is no yes without it: a copy of main's gate that
  # is empty, or cut short above its first command, ends well having
  # judged nothing, and until the second change after 7 December 2026
  # the train landed on that.
  if ((!refused)) && ! grep -q "^merge-gate: ${tip:0:12} holds main" <<< "${gate_said}"; then
    echo "merge-train: the gate ended well without its yes of ${tip:0:12}, the" \
      "line saying it holds main, so nothing landed, and nothing is said of" \
      "its checks: land ${passed_at:-${tip}} again. Where it says so twice," \
      "main's copy of ${below}scripts/merge-gate.sh is no gate, and main is mended" \
      "first." >&2
    exit 1
  fi
  if ((refused)); then
    # The gate refuses a tip that doesn't hold main, whatever else is
    # so of it: where main moved meanwhile nothing was said of the
    # pass, and until 7 December 2026 a tip made again was told to
    # build the checks again all the same, and one that held main as
    # the train read it ended here on the gate's refusal.
    git fetch -q --no-tags origin "${main_fetched}"
    if ! git merge-base --is-ancestor "${main_ref}" "${tip}"; then
      lay_once_more "${passed_at:-${tip}}" "${tip}"
      return
    fi
    # A tip that holds main and was asked of as it is: the gate said
    # why above, and what to do.
    [[ -n ${passed_at} ]] || exit 1
    # The gate ends 3 where all it refused is that the pass carries,
    # which checks built at the tip made again answer. Any other end
    # is of the tip itself, and until 7 December 2026 its writer was
    # told to build checks that would end refused the same.
    if ((refused == 3)); then
      echo "merge-train: so the pass at ${passed_at:0:12} doesn't carry to" \
        "${tip:0:12}, pushed as train/${tip:0:12}: build the checks there," \
        "then land that." >&2
    else
      echo "merge-train: so ${tip:0:12}, which is ${passed_at:0:12} made again," \
        "doesn't land, and no build of its checks would change that. Do what" \
        "the gate says above. Where it names no step, make the train again" \
        "once what it refuses is mended." >&2
    fi
    exit 1
  fi
  # The gate's yes of a tip made again is that its pass carries, and
  # the pass was kept before main gained what the tip now holds.
  # The yes is of this landing's own kept pass too, so here it says
  # on origin that it has begun, for whichever landing lands first.
  if [[ -n ${passed_at} ]]; then
    says_begun "${passed_at}"
    type_checks "${passed_at}" "${tip}"
    if [[ -n ${main_moved} ]]; then
      lay_once_more "${passed_at}" "${tip}"
      return
    fi
    if [[ -n ${unjoined} ]]; then
      lay_once_more "${passed_at}" "${tip}" "" alone
      return
    fi
    reads_own_word
    # Each word the tip carries on is read once more, here, just
    # before the push: the gate read it before the landing waited
    # its turn and cargo checked, minutes ago, and a landing that
    # ended since, or was stopped to keep its head out, took its
    # word down. Until the change after 11 December 2026's seventh
    # its head landed all the same, its writer told nothing had.
    local gone
    gone=$(word_gone)
    if [[ -n ${gone} ]]; then
      echo "merge-train: ${gone}, so ${tip:0:12}, which carries its" \
        "heads, isn't pushed." >&2
      # Said before main is read again: where origin can't be read
      # the landing ends here, and until the change after 11 December
      # 2026's eighth it ended at the read with this unsaid.
      if ! git fetch -q --no-tags origin "${main_fetched}"; then
        echo "merge-train: nor could origin's main be read, so nothing" \
          "landed: land ${passed_at} again." >&2
        exit 1
      fi
      if ! git merge-base --is-ancestor "${main_ref}" "${tip}"; then
        lay_once_more "${passed_at}" "${tip}"
        return
      fi
      lay_once_more "${passed_at}" "${tip}" "" alone
      return
    fi
  fi
  # The push is held to the main the tip was made on where one is
  # known: the remote takes it only while its main is that.
  local leased lost=0
  leased=$(held_to "${tip}")
  # Held so, git lets the push set main back where the tip doesn't
  # hold the main named, so that is asked here once more, beside the
  # push itself, whatever `held_to` asked.
  if [[ -n ${leased} ]] && git merge-base --is-ancestor "${leased}" "${tip}"; then
    git push -q origin --force-with-lease="refs/heads/main:${leased}" \
      "${tip}:refs/heads/main" || lost=$?
  else
    git push -q origin "${tip}:refs/heads/main" || lost=$?
  fi
  if ((lost != 0)); then
    # What the remote has now says what the push did, whatever it said:
    # main moved, so the tip's heads are laid onto it, a tip that held
    # main when asked as one made again; or main is the tip, so it
    # landed, which until 7 December 2026 was said not to have; or main
    # was set back to a commit the tip holds, which the main the push
    # was held to says; or main stands where it was, and git says why
    # above.
    local now
    if ! git fetch -q --no-tags origin "${main_fetched}"; then
      echo "merge-train: the push of ${tip:0:12} as main failed, and main" \
        "couldn't be read after it, so whether ${tip:0:12} landed isn't" \
        "known: land ${passed_at:-${tip}} again once the remote answers," \
        "which says so if main already holds it." >&2
      exit 1
    fi
    now=$(git rev-parse "${main_ref}")
    if [[ ${now} != "${tip}" ]]; then
      if ! git merge-base --is-ancestor "${now}" "${tip}"; then
        lay_once_more "${passed_at:-${tip}}" "${tip}" pushed
        return
      fi
      if [[ -n ${leased} && ${now} != "${leased}" ]] &&
        ! git merge-base --is-ancestor "${leased}" "${now}"; then
        echo "merge-train: main was set back under ${tip:0:12}: it reads" \
          "${now:0:12}, which no longer holds ${leased:0:12}, the main" \
          "${tip:0:12} was made on, so the push, held to that main, was" \
          "refused and nothing landed. Landed, ${tip:0:12} would put back" \
          "what was taken out of main. Where that stays out, make the train" \
          "again on main as it is, naming its own heads alone, each cut" \
          "again first where it holds what was taken out. Where main is" \
          "put forward again, land" \
          "${passed_at:-${tip}} again." >&2
        exit 1
      fi
      if [[ -n ${leased} && ${now} != "${leased}" ]]; then
        echo "merge-train: main moved on to ${now:0:12}, which ${tip:0:12}" \
          "holds, as ${tip:0:12} was pushed held to ${leased:0:12}, so it" \
          "didn't land: land ${passed_at:-${tip}} again." >&2
        exit 1
      fi
      echo "merge-train: ${tip:0:12} couldn't be pushed as main, though main" \
        "didn't move, so it didn't land: git says why above." >&2
      exit 1
    fi
    echo "merge-train: the push of ${tip:0:12} said it failed, and main is" \
      "${tip:0:12} all the same, so it landed." >&2
  fi
  drop "train/${tip:0:12}" "${tip}" \
    "merge-train: couldn't delete train/${tip:0:12}; it's spent."
  local carried=""
  if [[ -n ${passed_at} ]]; then
    carried=" It is ${passed_at:0:12} made again, on the pass kept there: no"
    carried+=" check was built at ${tip:0:12} itself but cargo's, which"
    carried+=" type-checked its every target for this machine and passed"
    carried+=" clippy there with every warning refused, so build every"
    carried+=" check there, as the gate names them above."
  fi
  # What rode on another's word is said by count and by head, with
  # what its lander owes them: the checks at the tip are laid once,
  # by whoever pushed it.
  if [[ -n ${passed_at} ]] && ((${#carried_heads[@]} > 0)); then
    carried+=" ${#carried_heads[@]} riders on passes said on origin, not kept"
    carried+=" here: ${carried_heads[*]}, of the passed tips"
    carried+=" ${carried_tips[*]}. Build the checks once, at ${tip:0:12}, and"
    carried+=" say how they end to each of those riders' writers."
  fi
  takes_down
  echo "merge-train: main is now ${tip:0:12}, each rider's head in it as" \
    "made, ${signed_as}.${only}${carried}"
}

case ${verb} in
  make) make_train "$@" ;;
  land) land_train "$@" ;;
  stop) git show "${main_ref}:${below}scripts/merge-train-stop.sh" | bash -s -- "$@" ;;
  *)
    echo "merge-train: no verb ${verb}: ${usage}" >&2
    exit 1
    ;;
esac
