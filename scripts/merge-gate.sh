#!/usr/bin/env bash
set -euo pipefail
chosen=""
scratch=""
ended=0
trap '
  ended=$?
  set +e
  [[ -z ${scratch} ]] || rm -rf "${scratch}"
  if [[ -z ${chosen} ]] && ((ended == 0 || ended == 1 || ended == 3)); then
    echo "merge-gate: the gate ended ${ended} by no choice of its own, a command" \
      "under it having failed or its copy being cut short, so it judged" \
      "nothing: what failed is said above. Ask once more: an end that" \
      "comes twice is this machine'"'"'s or git'"'"'s to mend, and no chance." >&2
    exit 4
  fi
  exit "${ended}"
' EXIT
# The lines above are said where the gate's ends are, below: they come
# first so that a copy cut short anywhere past them ends 4.
#
# Whether a head may merge into main: it holds main as it is now, and every
# check a merge waits for passed at that very commit. Long because it
# is read whole, as one file of main's, before any of it runs: what it
# judges by in a second file would be one more a head could bring. On 16 November 2026
# two changes each passed on their own base, and main stopped compiling
# once both were in, since nothing proved the head that merged was main as
# it would be.
#
#   merge-gate.sh SHA
#   merge-gate.sh --after SHA
#   merge-gate.sh --asks
#   merge-gate.sh --asks --after
#   merge-gate.sh --asks --around
#   merge-gate.sh --remade PASSED SHA [RIDING...]
#   merge-gate.sh --owes SHA
#
# A merge waits for the checks that prove the join, and no longer for the
# release builds and their tests: on 5 December 2026 those took 29 of a
# train's 32 minutes, rustc building the crate and every test in release
# twice, while the tests themselves ran in two; the same tests in a debug
# build took under six. The release tests have since been built in a
# profile of their own (nix/checks.nix), and the three checks together
# still took 15 to 17 minutes that day on a room building a tip beside
# them, against 8 to 10 for the twelve a merge then waited for. Nor does
# a merge wait any longer for the tests in a debug build: on 7 December
# 2026 the trains ended, each writer merging its own change, and twelve
# checks of 12 to 13 minutes at a tip that must hold main as it is let
# one change land in that time and sent every other tip back to build
# them again. The eleven left took 2 minutes 40 to 49 seconds that
# night on four rooms, clippy the long one. Since 8 December 2026
# clippy's check also runs the command's own tests, those in
# src/main.rs (nix/checks.nix says what landed green without them,
# and why they have no name of their own here), so a red
# `mycelium-passes-clippy` is clippy's or those tests', its last
# lines saying which; alone and cold on a shared room that day the
# check took 209 seconds with them and 206 without. Since 9 December
# 2026 it runs tests/sources.rs with them, the tests that read the
# source alone, at no second more, and tests/written.rs, those that
# read PROTOCOL.md against what the crate makes public. Since 10
# December 2026 a twelfth, `mycelium-type-checks-for-a-mac`,
# type-checks the crate for a Mac on Linux (nix/checks.nix says what
# lay in main for 66 merges without it); cold and beside other runs
# it took 178 to 189 seconds as a step of the writers' own. The other
# tests a change can break are its writer's to run
# before it merges, and a change under src/share is held to it, as
# said where the gate reads what a tip changes, below; the debug
# build's run of them all is left for main
# with the release builds, named as a head merges, and --after
# says whether main at SHA may be taken, by a lock in core.nix or by a
# node: SHA is on main, and every Linux check passed there, those left
# for main among them, by the lists the gate at SHA itself names where
# it can say them (as said where a landing is judged, below) and by
# the lists here otherwise. Nothing takes a main
# before that, and a check red there is mended by the next change or
# reverts the change it names. The yes
# is for SHA and all it held, so it covers every landing before it, and
# SHA must be on main's own line, its first parents: a rider's own head,
# which a train's merge puts under main, isn't and gets none. That line
# is what the gate can read, not where main stood: a train of several
# leaves its inner merges on it, and each holds what the yes says only
# if the checks were built there. Ask main's own copy, as a merge does,
# so the gate that judges is main's, and so that a copy git can't show asks
# nothing, where a pipe into bash would end well having said nothing:
#
#   git fetch -q --no-tags origin +refs/heads/main:refs/remotes/origin/main &&
#     gate=$(git show refs/remotes/origin/main:scripts/merge-gate.sh) &&
#     bash -c "${gate}" merge-gate.sh --after SHA
#
# The yes is the line it says; an end without that line is no yes.
#
# One yes covers every main it holds, so the release builds needn't run
# at each landing: on a room that builds one set at a time they run at
# the newest main as the set before ends. Whether an older main is held
# is read, never remembered, and read as --after reads a landing: the
# older is on the newer's own line, so `git rev-list --first-parent
# NEWER` names it. `git merge-base --is-ancestor OLDER NEWER` ending 0
# is needed and isn't enough, being as true of a rider's own head. A
# set red at a main holding several landings names none of them green:
# the merges on main's line since the main that last passed, in order,
# are whose it may be, and whoever landed second of two that broke
# together mends it in its next change. Where that doesn't say which,
# build the set at each main between, oldest first, to find the landing
# that broke; a change that can't be mended at once is reverted. A set
# red on one test alone, which then passes run alone many times at that
# main, is built once more there before it is laid to any change: the
# tests in a debug build race under load, and here they build beside
# the release builds.
#
# --asks names each check a merge waits for by its whole name, a line
# each, and --asks --after each one left for main, reading no checkout,
# so whatever builds a tip or a main asks the gate rather than keep a
# list of its own to fall behind. A list with nothing in it is refused,
# so an end that names nothing is never taken for nothing to build.
# --asks --around names, of the checks a merge waits for, those that
# are a larger repository's own and read the crate's folder, so a
# reader can count them apart from the crate's; they are in what
# --asks alone says too, and where there are none it says nothing and
# ends well, the one list here that may be empty. Main
# is fetched first, as for a merge, and the names go on as lines, which
# a Mac's zsh passes on as bash does where an unquoted word would stay
# whole there:
#
#   git fetch -q --no-tags origin +refs/heads/main:refs/remotes/origin/main &&
#     gate=$(git show refs/remotes/origin/main:scripts/merge-gate.sh) &&
#     asks=$(bash -c "${gate}" merge-gate.sh --asks) &&
#     printf '%s\n' "${asks}" |
#       xargs nix-offload there github:Jitsusama/mycelium/TIP
#
# Its end is no yes: only a line the gate says of a commit is one.
#
# --remade asks of SHA, a tip made again on a main that moved under
# PASSED after PASSED's checks passed: whether that pass carries, so the
# tip merges with no second run. What must hold is said where it is
# read, below. `merge-train.sh land` asks it; nothing else needs to.
# Asked so, the gate ends 3 where all it refuses is that the pass
# carries, so checks built at SHA would answer, and 1 where no build
# of them there would change its answer, as where SHA raises a list
# that only shrinks, doesn't hold main, or owes tests at a head; the
# train tells a writer to build the checks only on 3. Until 7 December 2026 it ended 1 for both, and
# every such writer was sent to build. Any other end is no answer of
# the gate's, as said where it is made, below.
#
# Each RIDING is the passed tip of another landing, one that has
# said on origin that it has begun: SHA may lay that tip's heads too,
# after PASSED's own, so that one landing's push lands them all. On
# 11 December 2026 every main that landed stopped every other
# landing's type-check, one head landed per check, and two landings
# on loaded rooms were made again six times each, a quarter hour
# both. What must hold of each is said where it is read, below; the
# pass of a tip that rides is not kept here, and the gate says so.
#
# --owes asks of SHA, a train's tip nothing is built at yet, only
# whether it owes the tests a change under a folder named below waits
# for, at a head where they aren't kept. `merge-train.sh make` asks it
# of the tip it has laid, before it pushes it: until 9 December 2026
# the tests were first said as a tip landed, once the checks a merge
# waits for had been built there, and that day a program landing one
# head under src/share for its writer built those checks at a tip six
# times running, each refused for tests no build at a tip answers.
# Asked so, the gate ends 1 where they are owed, naming each head and
# the command that builds them there, and 0 where none is, saying so.
# It reads no count and no check kept at the tip, so its 0 is no yes
# to a merge: the tip is asked of whole as it lands. Main may have
# moved since the tip was made, so where the tip no longer holds main
# it is read against the main it was made on, the first of its own
# first parents that main's line holds.
#
# Run from a checkout of the repository, as a merge tool runs its gate,
# main's own copy judging, so a branch can't loosen the gate it's judged
# by, and read whole before any of it runs, so a copy git can't show
# judges nothing rather than end well having said nothing. Main is
# fetched into the name its copy is read from: a checkout set to fetch
# another branch alone writes it nowhere otherwise, and runs the copy
# it last had:
#
#   git fetch -q --no-tags origin +refs/heads/main:refs/remotes/origin/main &&
#     gate=$(git show refs/remotes/origin/main:scripts/merge-gate.sh) &&
#     bash -c "${gate}" merge-gate.sh SHA
#
# The train reads main's copy off a pipe instead, and so takes as the
# yes only the line said of its tip, that it holds main, whatever the
# end: the words `SHA holds main` open every yes to a merge, below.
#
# What counts is what nix-offload's keeper kept as passed: the keeper
# alone writes a pass, in its folder where the machine runs a keeper,
# else in the account's own. Where MERGE_GATE_PASSED names a folder,
# one named as nothing being none, that folder is read in place of
# either, for all this gate asks and for whether a Mac built it. Each
# yes names the folder it read, as does what `--owes` answers, the
# name said on one line (`%q`), and a folder named is said to be
# named ahead of whatever the gate goes on to say. One is named by
# this gate's tests, and for a pass carried home from the room whose
# keeper wrote it, that file
# brought unchanged, its time kept (`cp -p`, since the pass of a tip
# made again is dated by its file), to a folder of the merging
# account's own. That only the keeper's word is read there rests on
# the writer: such a file the gate can't tell from one made by hand,
# as it can't in the account's own folder on a machine with no
# keeper, and the terms it is carried on are AGENTS.md's. A Mac's
# build is said, never asked:
# where no Mac answered, the merge says so, and a Mac builds it
# before a Mac takes it (AGENTS.md).

# How the gate ends is its answer to whatever asked, so an end it
# didn't choose is never read as one it did: 0 is its yes, 1 and 3 its
# refusals, each reached through end_as. A command failing under it,
# or a copy of it cut short, ends 0, 1 or 3 as well, having judged
# nothing, and until the change after 7 December 2026 the train read
# a git that ended 1 as the gate's considered no. Such an end is made
# 4 and says so, by the trap set in the gate's first lines; any other
# is left as it came, under the words of whatever ended it. The trap
# stops heeding what fails under it, since until the second change
# after that day a remover that failed there ended the gate 1, a yes
# among them. A copy cut short above the trap, or an empty one, still
# ends well: the yes is the line the gate says, which the train reads.
end_as() {
  chosen=yes
  exit "$1"
}
# A signal that stops the gate ends it as that signal does, saying so:
# left to bash, the trap read such an end as 0 and said the gate had
# ended 0 by no choice of its own.
trap 'echo "merge-gate: stopped by SIGHUP, having judged nothing." >&2; exit 129' HUP
trap 'echo "merge-gate: stopped by SIGINT, having judged nothing." >&2; exit 130' INT
trap 'echo "merge-gate: stopped by SIGTERM, having judged nothing." >&2; exit 143' TERM
# What the shell that asks holds for git that changes an answer
# here is set aside. With no lines kept either side of a change,
# a slip taken back after the lines beside it changed read as its
# exact undoing on one seat and not on the next; and told to stop
# a star at a folder's edge, or to match a path whatever its case,
# git refused a file the gate reads and the gate ended as git did.
# Told to match a path by its letters alone, or to read no
# pattern, git answers the same, and the back test holds that.
unset GIT_DIFF_OPTS GIT_GLOB_PATHSPECS GIT_ICASE_PATHSPECS
# Whether the second commit named holds the first, as git says it,
# left in `held`: ending 0 it does, 1 it doesn't. Any other end is git
# failing, which says neither, so the gate judges nothing: until the
# second change after 7 December 2026 it was read as a no, and a head
# told it didn't hold main.
held=0
holds() {
  local code=0
  git merge-base --is-ancestor "$1" "$2" || code=$?
  if ((code > 1)); then
    echo "merge-gate: git couldn't say whether ${2:0:12} holds ${1:0:12}, ending" \
      "${code} as it says above, so the gate judged nothing. Ask once more." >&2
    exit 4
  fi
  held=$((code == 0))
}

# What is asked is said one way only: a word out of place, or a commit not
# named whole, asks nothing rather than the weaker question.
usage="Name the commit by its whole sha: merge-gate.sh SHA, or merge-gate.sh --after SHA"
usage+="; or ask for the checks by name, and no commit: merge-gate.sh --asks, or"
usage+=" merge-gate.sh --asks --after, or merge-gate.sh --asks --around;"
usage+=" or name a passed tip made again on a main that"
usage+=" moved, both whole, and after them each passed tip that rides with it,"
usage+=" whole: merge-gate.sh --remade PASSED SHA [RIDING...]; or ask only"
usage+=" whether a"
usage+=" tip owes tests, before anything is built at it: merge-gate.sh --owes SHA"
asks=0
if [[ ${1:-} == --asks ]]; then
  asks=1
  shift
fi
# Whether, of the checks asked for by name, only those of a larger
# repository's own are: asked with --asks alone, never of a landing.
around_alone=0
if ((asks)) && [[ ${1:-} == --around ]]; then
  around_alone=1
  shift
fi
after_landing=0
if [[ ${1:-} == --after ]]; then
  after_landing=1
  shift
fi
# The tip whose checks passed, where the commit asked of is that tip
# made again; asked only of a merge.
passed_at=""
# The passed tips of other landings whose heads the tip made again
# lays after its own, each named whole; none where it rides alone.
rode_tips=()
if ((!asks && !after_landing)) && [[ ${1:-} == --remade ]]; then
  if (($# < 3)) || [[ ! $2 =~ ^[0-9a-f]{40}$ ]]; then
    echo "merge-gate: ${usage}" >&2
    end_as 1
  fi
  passed_at=$2
  shift 2
  if (($# > 1)); then
    for rode_tip in "${@:2}"; do
      if [[ ! ${rode_tip} =~ ^[0-9a-f]{40}$ ]]; then
        echo "merge-gate: ${usage}" >&2
        end_as 1
      fi
    done
    rode_tips=("${@:2}")
    set -- "$1"
  fi
fi
# Whether only the tests a tip owes are asked of it, before anything
# is built there; asked of a tip alone, never of a landing or of a
# tip made again, whose pass is read with them.
owes=0
if ((!asks && !after_landing)) && [[ -z ${passed_at} && ${1:-} == --owes ]]; then
  owes=1
  shift
fi
if ((asks)); then
  if (($# != 0)) || ((around_alone && after_landing)); then
    echo "merge-gate: ${usage}" >&2
    end_as 1
  fi
elif (($# != 1)) || [[ ! $1 =~ ^[0-9a-f]{40}$ ]]; then
  echo "merge-gate: ${usage}" >&2
  end_as 1
fi
sha=${1:-}
# The crate's folder, said from the checkout's top with no slash at
# either end: nothing while the crate is the whole repository, and the
# one word here that changes when it lies under a folder of a larger
# one. The gate works from that folder, so each path below is said from
# it, a list keeps its paths as it always has, and git is asked for a
# file there as `SHA:./PATH`, which reads from the folder git runs in.
crate=
# The same folder with the slash a path said from the top needs after
# it, and nothing where the crate is the top.
below=${crate:+${crate}/}
# The flake a writer is told to build a check from, a commit's sha
# after it.
flake=github:Jitsusama/mycelium
system=x86_64-linux
# Every check the flake has on Linux is in one of these two lists;
# nix/checks.nix fails when they and the flake's part ways. These a merge
# waits for.
checks=(
  agents-cargo-goes-through-nix-offload
  counts-name-their-lines
  counts-only-fall
  markdown-is-clean
  merge-gate-fits-the-tree
  merge-gate-holds
  mycelium-passes-clippy
  mycelium-type-checks-for-a-mac
  names-stay-out
  nix-is-clean
  rust-is-formatted
  toml-is-clean
  tree-keeps-its-rules
)
# And these are left for main, once it lands.
after=(
  mycelium
  mycelium-as-shipped
  mycelium-needs-no-libraries
  mycelium-tests-pass-in-dev
)
# The word that goes ahead of a check's name in the flake, its hyphen
# with it: nothing while the flake is the crate's own, and the one
# word here that changes when the crate's checks stand among a larger
# repository's. A check whose own name is that word, or begins with
# it and its hyphen, keeps its name as it is. The name as the flake
# has it is left in `as_flake`, and every name below is said that
# way: the lists asked for, what is kept as passed, and what a writer
# is told to build.
ahead=
as_flake=
flake_name() {
  as_flake=$1
  [[ -z ${ahead} || $1 == "${ahead%-}" || $1 == "${ahead}"* ]] || as_flake=${ahead}$1
}
for nth in "${!checks[@]}"; do
  flake_name "${checks[nth]}"
  checks[nth]=${as_flake}
done
for nth in "${!after[@]}"; do
  flake_name "${after[nth]}"
  after[nth]=${as_flake}
done
# The larger repository's own checks that read the crate's folder,
# named as its flake has them, no word laid ahead: none while the
# crate is the whole repository. A merge waits for each as it does
# for the crate's own, so they go after those in the one list every
# step below reads. Where the list is read whole it is written so
# that an empty one reads as no word: a bash before 4.4, a Mac's own
# among them, ends under `set -u` at an empty list's every word as
# at a name never set.
around=()
checks+=(${around[@]+"${around[@]}"})
# The check that names each line a reader counts, built at a head
# that raises a list.
flake_name counts-name-their-lines
lines_check=${as_flake}

# The lists themselves, asked for by name: said before anything reads a
# checkout or what was kept, since they are the same wherever asked.
if ((asks)); then
  named=("${checks[@]}")
  if ((after_landing)); then
    named=("${after[@]}")
  fi
  if ((around_alone)); then
    for check in ${around[@]+"${around[@]}"}; do
      echo "checks.${system}.${check}"
    done
    end_as 0
  fi
  if ((${#named[@]} == 0)); then
    echo "merge-gate: the gate names no check there, which is no list to build." >&2
    end_as 1
  fi
  for check in "${named[@]}"; do
    echo "checks.${system}.${check}"
  done
  end_as 0
fi

passed=${MERGE_GATE_PASSED:-}
told=${passed}
if [[ -z ${passed} ]]; then
  if [[ -e /etc/systemd/system/nix-offload-keep.socket ]]; then
    passed=/var/lib/nix-offload-passed
  else
    passed=${XDG_STATE_HOME:-${HOME}/.local/state}/nix-offload/passed
  fi
fi
# Named from where the gate was run, before it moves to the checkout's top.
if [[ ${passed} != /* ]]; then
  passed=${PWD}/${passed}
fi
# The folder as the gate says it: on one line, a space, a line's end or
# a control byte in its name marked, so none of those passes for the
# gate's words. Whatever else a name holds is said as `%q` leaves it.
printf -v kept_in '%q' "${passed}"
# A folder named is said to be named, whatever the gate goes on to say:
# one left named from an earlier carry is read as any other, and a
# refusal it brings is mended by no build. Where stderr is shut this
# one goes unsaid and ends nothing, since it judges nothing; a line
# said to stderr further on may still end the gate unsaid.
if [[ -n ${told} ]]; then
  echo "merge-gate: MERGE_GATE_PASSED names ${kept_in}, so every pass is read" \
    "there and nowhere else. Unset it where no pass was carried." >&2 || :
fi

# From the checkout's top, since git reads a path given to it, and checks
# an index out, from the folder it runs in. Read outside the `cd`, so a
# folder outside any checkout stops the gate in git's words.
top=$(git rev-parse --show-toplevel)
# Into the crate's folder, which is the top until the crate lies
# under one. A checkout that doesn't hold the folder can't be asked
# from it, and the gate there has judged nothing.
if ! cd "${top}${crate:+/${crate}}"; then
  echo "merge-gate: this checkout holds no ${crate} to work from, so the" \
    "gate judged nothing: check out a commit that holds the crate." >&2
  exit 4
fi
# The remote's branch by its whole name, fetched and read: a tag the
# remote names main is taken for the branch where it is fetched by its
# short name, which until 7 December 2026 it was, leaving the branch as
# it was last read; and a tag named origin/main can't stand in for it.
# Fetched into the name it is read by, since a checkout set to fetch
# another branch alone writes main nowhere otherwise, and until that
# day the gate there judged by main as last had.
# With no tag following it: fetched into a name, main brings every tag
# on its line, and until the change after that day a tag the remote
# names origin/main came into the checkout so, to stand in for the
# branch wherever it is asked for by that name.
git fetch -q --no-tags origin +refs/heads/main:refs/remotes/origin/main
main=$(git rev-parse refs/remotes/origin/main)
# A checkout cut short of its history can't say what two commits
# share: git ends 1 asked that of a head whose shared commit it
# doesn't hold, as it does of one that shares none, and until the
# third change after 7 December 2026 the gate there read an ordinary
# tip as no line of merges. It judges nothing in one.
shallow=$(git rev-parse --is-shallow-repository)
if [[ ${shallow} != false ]]; then
  echo "merge-gate: this checkout holds only part of the history, so git can't" \
    "say here what two commits share, and the gate judged nothing." \
    "Asked again as it is, the gate says the same: make this checkout whole" \
    "with git fetch --unshallow origin first, or ask in a whole one." >&2
  exit 4
fi
if ! git cat-file -e "${sha}^{commit}" 2> /dev/null; then
  git fetch -q origin "${sha}"
fi
if [[ -n ${passed_at} ]] && ! git cat-file -e "${passed_at}^{commit}" 2> /dev/null; then
  git fetch -q origin "${passed_at}"
fi
# A tip that rides and can't be had is no word against the tip made
# again, whose own pass may yet carry: it is refused as one whose
# pass doesn't, and laid again without it.
if ((${#rode_tips[@]} > 0)); then
  for rode_tip in "${rode_tips[@]}"; do
    git cat-file -e "${rode_tip}^{commit}" 2> /dev/null ||
      git fetch -q origin "${rode_tip}" || {
      echo "merge-gate: ${rode_tip:0:12}, named as riding with" \
        "${passed_at:0:12}, is no commit this checkout has or origin gives," \
        "as git says above," \
        "so nothing says what heads it laid: lay ${passed_at:0:12}'s heads" \
        "again without it." >&2
      end_as 3
    }
  done
fi
# What the keeper kept as passed at the commit, and which of the checks
# named aren't among it, left in missing. A check counts only as built
# from the flake at the commit's root: the keeper's record says which
# folder's flake a check was built from, a line for each check as
# {"check":"checks.x86_64-linux.NAME","dir":null} on 7 December 2026,
# read on a room, and a commit may bring a
# flake in a folder beside that names a check as it likes and builds
# nothing. Until the second change after the tests a change under
# src/share waits for, 7 December 2026, only those tests were held to
# that, and every other check counted from a flake in any folder, at a
# tip as at main once landed.
kept=""
if [[ -r "${passed}/${sha}" ]]; then
  kept=$(< "${passed}/${sha}")
fi
missing=()
lacking() {
  local check
  missing=()
  for check in "$@"; do
    if ! grep -qF "\"check\":\"checks.${system}.${check}\",\"dir\":null" <<< "${kept}"; then
      missing+=("checks.${system}.${check}")
    fi
  done
}
# Whether a Mac built it, said as a merge and a landing both end.
mac=0
if grep -qF '"check":"checks.aarch64-darwin.mycelium","dir":null' <<< "${kept}"; then
  mac=1
fi

if ((after_landing)); then
  holds "${sha}" "${main}"
  if ((!held)); then
    echo "merge-gate: ${sha:0:12} isn't on main, ${main:0:12}, so it's no landing" \
      "to take: name a commit main holds." >&2
    end_as 1
  fi
  # A train lays its riders onto main as merges, so every main a train
  # made is on main's line of first parents, and a rider's own head, a
  # merge's second parent, isn't. The line holds a train's inner merges
  # too, so the yes names the line rather than where main stood.
  line=$(git rev-list --first-parent "${main}")
  if ! grep -qxF "${sha}" <<< "${line}"; then
    echo "merge-gate: ${sha:0:12} isn't on main's own line, its first parents:" \
      "a merge put it under main, so it's no landing to take. Name the" \
      "commit main moved to." >&2
    end_as 1
  fi
  # A landing is judged by the checks its own gate names, where that
  # gate can say them: every commit on main's line landed through the
  # gate that stood then, on the checks that gate named, and a check
  # main has named since is in no flake before it, so nothing can be
  # built there to pass it. Until the change after 10 December
  # 2026's first the lists here judged every landing, and from the merge that made
  # a twelfth check wait no main before it could be taken by main's
  # own gate. A landing whose tree holds no gate, or a gate from before
  # one answered --asks, or one that answers with anything but checks
  # named whole, or names a check both as one a merge waits for and as
  # one left for main, is judged by the lists here, whole. Its gate is run
  # only here, once the landing is found on main's own line above, and
  # only where its words ask whether it was asked for its lists: one
  # from before that reads `--asks` as the commit to judge and fetches
  # for it. Where a landing's own lists lack a name the lists here
  # hold, the yes names it, so a check taken out of a gate's lists
  # reads as one in every yes from then on. A tip is never
  # judged so: what merges is held to main's lists, further on.
  held_to=("${checks[@]}" "${after[@]}")
  every="every Linux check"
  if its_gate=$(git show "${sha}:./scripts/merge-gate.sh" 2> /dev/null) &&
    grep -qF -- '== --asks' <<< "${its_gate}" &&
    its_waits=$(bash -s -- --asks <<< "${its_gate}" 2> /dev/null) &&
    its_left=$(bash -s -- --asks --after <<< "${its_gate}" 2> /dev/null) &&
    [[ -n ${its_waits} && -n ${its_left} ]] &&
    ! grep -qxF -- "${its_waits}" <<< "${its_left}"; then
    named_there=()
    named_whole=1
    while IFS= read -r check; do
      if [[ ${check} =~ ^checks\.${system}\.([a-z0-9-]+)$ ]]; then
        named_there+=("${BASH_REMATCH[1]}")
      else
        named_whole=0
      fi
    done <<< "${its_waits}"$'\n'"${its_left}"
    if ((named_whole)) && [[ ${named_there[*]} != "${held_to[*]}" ]]; then
      unheld=()
      for check in "${held_to[@]}"; do
        [[ " ${named_there[*]} " == *" ${check} "* ]] || unheld+=("${check}")
      done
      held_to=("${named_there[@]}")
      every="each of the ${#named_there[@]} Linux checks its own gate names"
      if ((${#unheld[@]} > 0)); then
        every+=" (not held to ${unheld[*]}, which that gate doesn't name)"
      fi
    fi
  fi
  lacking "${held_to[@]}"
  if ((${#missing[@]} > 0)); then
    echo "merge-gate: nothing kept in ${kept_in} says these passed at ${sha:0:12}:" \
      "${missing[*]}. Build them at that commit, as nix-offload there" \
      "${flake}/${sha} ${missing[*]}" >&2
    end_as 1
  fi
  said="merge-gate: ${sha:0:12} is on main's line, and it, with all it held,"
  said+=" passed ${every}, those left for main among them, by what"
  said+=" ${kept_in} keeps, so a lock or a"
  if ((mac)); then
    echo "${said} node may take it, and a Mac built it."
  else
    echo "${said} node may take it. No Mac built it, so no Mac takes it until" \
      "checks.aarch64-darwin.mycelium is built there."
  fi
  end_as 0
fi
holds "${main}" "${sha}"
# Asked only what tests a tip owes, a main that moved since the tip
# was made refuses nothing: what the tip changes is read against the
# main it was made on, as the landing reads a tip made again, and
# whether it holds main is asked as it lands.
if ((owes && !held)); then
  line=$(git rev-list --first-parent "${main}")
  its_line=$(git rev-list --first-parent "${sha}")
  was=$(awk 'FNR == NR { on[$0] = 1; next } $0 in on { print; exit }' \
    <(printf '%s\n' "${line}") <(printf '%s\n' "${its_line}"))
  if [[ -z ${was} ]]; then
    echo "merge-gate: ${sha:0:12} is made on no main of main's own line, so" \
      "nothing says what it changes against main: make the train on main," \
      "naming each head." >&2
    end_as 1
  fi
  main=${was}
  held=1
fi
if ((!held)); then
  echo "merge-gate: ${sha:0:12} doesn't hold main as it is now, ${main:0:12}," \
    "so what it merges into was never built. A train's tip whose checks" \
    "passed lands by merge-train.sh land, which lays its heads onto main" \
    "again; any other head is made a tip on main, and the checks run there." >&2
  end_as 1
fi

# Read before anything is asked of a pass: a count raised is refused
# whatever passed, and until the change after 7 December 2026 a tip
# made again whose pass didn't carry was sent to build checks first
# that ended refused for its count.
# The counts that only fall (nix/counts.sh), judged by main's copy of the
# rule over the head's own tree, each of the head's lists only shrinking
# against main's but by the lines a sharper reader it brings sees on main,
# as said below, so a head can neither loosen the rule it's judged by nor
# list its own new entry; a looser rule it brings judges only the heads
# after it, as a change to the rule, read before it merges. The train lands
# only as this lets its tip, so a train's merged tree is judged too. Main
# must have the rule, since a head's own copy would judge the head by
# whatever it brought, and a list main lacks is an empty one. The head
# must keep the rule as a file too, or once it merged main would have none
# and every head after it would be refused. The tree is read from an index
# of the gate's own, its attributes from the empty tree so none of the
# head's changes a file from its blob, and each link written as a file
# holding its target, so none reaches outside the copy. A git before 2.42
# ignores GIT_ATTR_SOURCE and would apply the head's attributes, so it's
# refused.
version=$(git version | sed -n 's/^git version \([0-9]*\.[0-9]*\).*/\1/p')
if ! printf '%s\n' 2.42 "${version}" | sort -C -t . -k 1,1n -k 2,2n; then
  echo "merge-gate: git ${version:-of no version} can't read a tree without its" \
    "own attributes; run the gate with git 2.42 or later." >&2
  end_as 1
fi
scratch=$(mktemp -d)
empty_tree=4b825dc642cb6eb9a060e54bf8d69288fbee4904
# A commit's tree written out under the scratch folder, by an index
# of its own there, and how the git that couldn't ended left in
# `unwritten`. It is the crate's folder of that tree, and no more,
# that the index holds, each name as said from that folder; and git
# is asked from the checkout's top to write it, since asked from a
# folder below it writes only the names that begin with that folder.
unwritten=0
write_out() {
  local commit=$1 index=${scratch}/$2 under=${scratch}/$3/
  unwritten=0
  GIT_INDEX_FILE="${index}" git read-tree "${commit}:${crate}" || unwritten=$?
  if ((!unwritten)); then
    GIT_INDEX_FILE="${index}" GIT_ATTR_SOURCE="${empty_tree}" \
      git -C "${top}" -c core.symlinks=false checkout-index -a --prefix="${under}" ||
      unwritten=$?
  fi
}
# Asked only what tests a tip owes, none of the counts is read: they
# are read of the tip as it lands, as they are of any head.
rises=""
if ((!owes)); then
  # A tree git can't write out is the head's to mend, and no asking
  # again would change it, only where git writes main's own out beside
  # it: a disk that is full or a scratch folder gone fails for both and
  # says nothing of the head, nor does a git a signal stopped. Until
  # the change after 7 December 2026 the gate ended there as git did,
  # and until the one after that it refused the head whatever had
  # failed.
  write_out "${sha}" index tree
  if ((unwritten > 128)); then
    echo "merge-gate: git was stopped writing ${sha:0:12}'s tree out, ending" \
      "${unwritten}, so the gate judged nothing. Ask once more." >&2
    exit 4
  fi
  if ((unwritten)); then
    write_out "${main}" main-index main-tree
    if ((unwritten)); then
      echo "merge-gate: git can't write ${sha:0:12}'s tree out, nor main's own," \
        "${main:0:12}, beside it, as it says above: that is this machine's to" \
        "mend, the folder its scratch is made in first, and says nothing of" \
        "the head, so the gate judged nothing." >&2
      exit 4
    fi
    echo "merge-gate: git can't write ${sha:0:12}'s tree out, as it says above," \
      "where it wrote main's own, so main's rule can't read its counts and it" \
      "doesn't merge: mend the path git names." >&2
    end_as 1
  fi
  rule=nix/counts.sh
  # Each commit's entry for the rule, read outside any condition so a commit
  # git can't read stops the gate with git's own words. Only a file's mode
  # holds it as a file, rather than as a link or not at all.
  main_rule=$(git ls-tree "${main}" -- "${rule}")
  head_rule=$(git ls-tree "${sha}" -- "${rule}")
  as_file='^100(644|755) blob '
  if [[ ! ${main_rule} =~ ${as_file} ]]; then
    echo "merge-gate: main has no ${rule}, so nothing of main's can judge" \
      "${sha:0:12}'s counts: put the rule back on main first." >&2
    end_as 1
  fi
  if [[ ! ${head_rule} =~ ${as_file} ]]; then
    echo "merge-gate: ${sha:0:12} doesn't keep ${rule} as a file, so main would" \
      "have nothing to judge the next head by: keep the rule." >&2
    end_as 1
  fi
  git show "${main}:./${rule}" > "${scratch}/counts.sh"
  raised=""
  for list in nix/long-files-waiting.txt nix/suppressions-waiting.txt; do
    # Main's entry read outside any condition, as the rule's is; one that
    # isn't a file is no list, the strictest reading.
    main_entry=$(git ls-tree "${main}" -- "${list}")
    main_list=""
    if [[ ${main_entry} =~ ${as_file} ]]; then
      main_list=$(git show "${main}:./${list}")
    fi
    head_list=""
    if [[ -f "${scratch}/tree/${list}" ]]; then
      head_list=$(< "${scratch}/tree/${list}")
    fi
    # Each line against main's, read as counts.sh reads it: the long list's
    # whole, as one path, and the suppressions' as "path count". One main
    # lacks, or a count above main's, raises the list, and a suppression line
    # that isn't a path and a count above 0 is refused as it stands, as is a
    # line with a space at either end, which counts.sh would read as another
    # path than the one it's keyed by here.
    whole=0
    if [[ ${list} == nix/long-files-waiting.txt ]]; then whole=1; fi
    # Under LC_ALL=C, as counts.sh reads the lists, so a space outside ASCII
    # is no space to either.
    raised+=$(LC_ALL=C awk -v list="${list}" -v whole="${whole}" '
      { line = $0; sub(/^[[:space:]]+/, ""); sub(/[[:space:]]+$/, "") }
      /^#/ || $0 == "" { next }
      whole { key = $0; n = 1 }
      !whole { key = $1; n = NF > 1 ? $2 : 1 }
      FNR == NR { main[key] = n; next }
      $0 != line { print list ": \"" line "\" begins or ends with a space"; next }
      !whole && (NF != 2 || $2 !~ /^[1-9][0-9]*$/) {
        print list ": \"" $0 "\" is not a path and a count above 0"
        next
      }
      n + 0 > main[key] + 0 && whole { print list ": " key " " n ", main has " main[key] + 0 }
      n + 0 > main[key] + 0 && !whole { print "rise " key " " main[key] + 0 " " n }
    ' <(printf '%s\n' "${main_list}") <(printf '%s\n' "${head_list}"))$'\n'
  done
  rises=$(sed -n 's/^rise //p' <<< "${raised}")
  raised=$(sed '/^$/d; /^rise /d' <<< "${raised}")
  if [[ -n ${raised} ]]; then
    echo "${raised}" >&2
    echo "merge-gate: ${sha:0:12} raises a list that only shrinks, above main's:" \
      "fix the code the line names rather than listing it." >&2
    end_as 1
  fi
fi
# The one list a count in may rise, as said below.
suppression_list=nix/suppressions-waiting.txt
# A rise is judged, below, by building from the head's own flake, which
# is trusted only as far as the checks built from it at that commit: at
# a tip made again none was.
if [[ -n ${passed_at} && -n ${rises} ]]; then
  # Under main's own reader no build would let it through, so it is
  # refused as it would be once built: until 7 December 2026 the writer
  # was sent to build checks first.
  if [[ ${main_rule} == "${head_rule}" ]]; then
    awk -v list="${suppression_list}" '{ print list ": " $1 " " $3 ", main has " $2 }' \
      <<< "${rises}" >&2
    echo "merge-gate: ${sha:0:12} raises a list that only shrinks, above main's" \
      "as it is now, with main's own reader: fix the code the line names rather" \
      "than listing it." >&2
    end_as 1
  fi
  echo "merge-gate: ${sha:0:12} raises a count above main's as it is now." \
    "Whether a reader it brings sees those lines on main is judged by" \
    "building from its flake, and no check was built at it: build the checks" \
    "at ${sha:0:12} and ask of it as of any head." >&2
  end_as 3
fi

# A tip main moved under after its checks passed, made again on the
# newest main: until 7 December 2026 it was sent back to build them
# again, about three minutes a time, and with a main every three minutes
# one writer's tip went back three times running. It merges on the pass
# kept at the tip it was, with no second run, only where all of these
# hold, each read here from git and the keeper's folder and none taken
# on the word of whatever made it again:
#
# - the tip it was sits on a main of main's own line of first parents;
# - both tips are lines of merges onto their mains, each merge of the
#   one before and a head and holding the tree git itself makes of that
#   merge, so neither carries a line no head brought, and a head that
#   clashes with what main gained has no such tree;
# - both lay the same heads in the same order;
# - every check a merge waits for is kept as passed at the tip it was,
#   in a record no older than thirty minutes. The keeper's record
#   holds no time, so its file's last change stands in for the pass,
#   which is when the last check kept there was; a later build there
#   changes it again, so the tip's own date, which no pass comes
#   before, is held to the thirty minutes too. Fifteen until the
#   change after 10 December 2026's third: a tip is eleven minutes old as
#   its gate ends, and from that day the landing type-checks the tip
#   made again, up to five minutes where no build is kept, so two
#   heads lost their pass to main moving under that check within a
#   quarter hour of its landing. Thirty bounds a landing that lays
#   again and again as main moves; what main gains under the pass
#   meanwhile is type-checked at each laying.
#
# After its own heads the tip made again may lay the heads of other
# passed tips, each named to the gate, where all of these hold of
# each, read here too:
#
# - origin's branch landing/TIP, named by the tip's whole id, stands
#   at that tip: its own landing pushes that only once its own gate
#   has read its own kept pass, and takes it down as it ends;
# - the tip is a line of merges onto a main of main's own line, as
#   above, and lays a head;
# - the tip is dated within the thirty minutes a pass carries for,
#   which no pass of it comes before;
# - each merge of that line is of the tip's own making, dated as
#   the tip is and worded as the making words one, so the commit
#   where it meets main's line is the main it was made on. Where
#   one isn't, either the tip is no making of a train, or main was
#   set back since the tip was made and that merge was a main,
#   taken out: until the change after 11 December 2026's seventh
#   its head rode with the tip's own, put back by a landing that
#   named neither. The refusal says both, since the tip alone
#   doesn't say which;
# - the tip made again lays those heads, whole and in their order,
#   after the heads before them, each merge the tree git itself
#   makes.
#
# The branch is a word: whoever can push it can push main, so it
# gives nobody a power it lacks, but the pass it speaks of is kept
# on another machine and is not read here, and the yes says so by
# count and by tip. A head that owes tests is refused with its tip
# made again as any is, above, since the tests kept where its writer
# built them aren't kept here.
#
# What that leaves unbuilt is the join of those heads with what main
# gained since: nothing compiled or read it, so a main landed this way
# holds no kept check at its own commit, every check is named to build
# there, and --after refuses it until each passed there. A break is
# then main's to mend forward (AGENTS.md). What the gate itself reads
# of a head, the counts that only fall, it has read above of the tip
# made again against the newest main, as of any head.
#
# The heads the line of merges from `base` to `tip` lays, a line each
# in order, or `no` alone where it isn't such a line, so a tip in
# doubt carries nothing, or `failed` alone where git couldn't read
# it: a merge git can't make, ending 1, is a head that clashes, and
# any other end of its is git failing. Until the change after the
# tests a change under src/share waits for, 7 December 2026, each was
# read as no line, and a tip that owed those tests was refused by
# choice, told to build them at itself. A head that shares no history
# with what it is laid on is no such line either, and git says so of
# the two before it is asked to merge them: asked, it refuses ending
# 128 each time, which until the change after that one ended the gate
# 4, telling its reader to ask once more of a tip no asking changes.
# What git says as it fails is left to be read, since it was thrown
# away while every failure was a no and is the only word of why.
laid() {
  local base=$1 tip=$2 at=$1 merges merge listed tree held heads="" made
  local -a parents
  if ! merges=$(git rev-list --first-parent --reverse "${base}..${tip}"); then
    echo failed
    return
  fi
  while read -r merge; do
    [[ -n ${merge} ]] || continue
    if ! listed=$(git rev-list --parents -n 1 "${merge}"); then
      echo failed
      return
    fi
    read -ra parents <<< "${listed}"
    tree=""
    held=none
    if ((${#parents[@]} == 3)) && [[ ${parents[1]} == "${at}" ]]; then
      made=0
      git merge-base "${at}" "${parents[2]}" > /dev/null || made=$?
      if ((made == 0)); then
        tree=$(git merge-tree --write-tree --no-messages "${at}" "${parents[2]}") || made=$?
      fi
      if ((made > 1)); then
        echo "merge-gate: git couldn't make the merge of ${at:0:12} and" \
          "${parents[2]:0:12}, ending ${made}." >&2
        echo failed
        return
      fi
      ((made == 0)) || tree=""
      if ! held=$(git rev-parse "${merge}^{tree}"); then
        echo failed
        return
      fi
    fi
    if [[ ${tree%%$'\n'*} != "${held}" ]]; then
      echo no
      return
    fi
    heads+="${parents[2]}"$'\n'
    at=${merge}
  done <<< "${merges}"
  printf '%s' "${heads}"
}
# Whether each commit of the line from `base` to `tip`, which `laid`
# has read as merges, is of the tip's own making: authored and
# committed at the tip's one time and worded as the making of a
# train words a merge, naming its second parent, as the landing
# reads it too. It says `one` where each is, and nothing where one
# isn't or where git can't read it.
made_as_one() {
  local base=$1 tip=$2 dated merges merge head said words
  dated=$(git log -1 --no-show-signature --format=%ct "${tip}") || return 0
  merges=$(git rev-list --first-parent --parents "${base}..${tip}") ||
    return 0
  while read -r merge _ head; do
    [[ -n ${merge} ]] || continue
    said=$(git log -1 --no-show-signature --format='%at %ct %s' "${merge}") ||
      return 0
    words="Merge ${head:0:12} on the merge train"
    [[ ${said} == "${dated} ${dated} ${words}" ]] || return 0
  done <<< "${merges}"
  echo one
}
not_merges="isn't a line of merges, each the tree git itself makes of the one"
not_merges+=" before and a head"
# A git that failed as such a line was read has said neither that the
# tip is one nor that it isn't, so the gate judges nothing.
line_unread() {
  echo "merge-gate: git couldn't read the line of merges ${1:0:12} is, failing" \
    "as it says above where it said anything, so the gate judged nothing." \
    "Ask once more." >&2
  exit 4
}
# The tests a change waits for before it merges. Every merge waits
# for the checks named above, and a tip that changes anything under a
# folder named here waits for the tests in a debug build as well, the
# one check that runs every suite asking a second process: on 7
# December 2026 a change under src/share passed the library's own
# tests and the checks every merge waits for, landed, and failed seven
# of tests/paced.rs at main, each waiting on marks a second process
# never read, and five mains stood red before its mend was green. A
# folder is named here once a red at main is traced to it, and none
# by guess. A file is named as a folder is: on 9 December 2026 a
# change to src/node/hub.rs passed the checks every merge waits for,
# landed, and held the hub records of ten thousand cells 23,935,176
# bytes where tests/hubs.rs holds them to 20,020,000, failing three
# checks left for main at every main after it; no check a merge waits
# for runs that test. So that file is named, and the test's own with
# it, since a bar moved to pass is the same red unseen. The assert
# that failed is not in that file, though: it and the fixture of ten
# thousand cells are in tests/realm, which tests/hubs.rs,
# tests/cells.rs and tests/networks.rs build on whole, and whose
# counting file tests/ties.rs, tests/forages.rs and tests/murmurs.rs
# read too, so the bar could still be moved there by a head that owed
# no test. That folder is named since the head after, traced by the
# panic's own line and not guessed. Why a change to each waits is
# said beside it, in `suites_why`, one for one.
#
# They must be kept as passed at the head that brings the change, the
# second parent of its merge on the tip's line, or at the tip itself,
# or at the tip it was where it is one made again. Not at the tip
# alone: the tests took 16 minutes that night on a shared room, a
# pass carried then for a tip made within fifteen, and main moved every
# two to five, so a tip would be older than its pass may be as its
# build ended and be built again without end. A head never changes,
# so a pass at it is never stale; what that leaves unproved is the
# join, which the checks at main prove of every change. A tip that is
# no line of merges onto main owes them at itself.
#
# What changes is read as git's trees differ, main against the tip
# that holds it and each merge against the one before, by no driver a
# head could bring. Whether the second commit named changes such a
# folder against the first is left in `changed`, and a git that can't
# say has said neither, so the gate judges nothing.
#
# Asked of paths named after the two commits, only those are read:
# the refusal says which of the named ones a tip changes.
suites_for=(src/share src/node/hub.rs tests/hubs.rs tests/realm)
suites_why=(
  "ask a second process what the library's own tests don't"
  "hold the hub records to their bar, which no check a merge waits for does"
  "hold the hub records to their bar, which no check a merge waits for does"
  "read ten thousand cells against their bars by the fixture and the assert kept there"
)
flake_name mycelium-tests-pass-in-dev
suite=${as_flake}
changed=0
changes_suites() {
  local differs=0 from=$1 to=$2
  shift 2
  (($# > 0)) || set -- "${suites_for[@]}"
  git diff-tree --quiet -r "${from}" "${to}" -- "$@" || differs=$?
  if ((differs > 1)); then
    echo "merge-gate: git couldn't say whether ${to:0:12} changes $*," \
      "ending ${differs} as it says above, so the gate judged nothing. Ask once more." >&2
    exit 4
  fi
  changed=${differs}
}
# Whether the tests are kept as passed at a commit, left in `tested`,
# as the flake at the commit's own root names them: the keeper's
# record says which folder's flake a check was built from, and a head
# is a tree nothing else here has read, so a check of that name from
# a flake it brings in a folder beside is no pass of the tests.
tested=0
tested_at() {
  tested=0
  if [[ -r "${passed}/$1" ]] &&
    grep -qF "\"check\":\"checks.${system}.${suite}\",\"dir\":null" "${passed}/$1"; then
    tested=1
  fi
}
# A head that only takes back one merge of main's owes no tests
# where that leaves each folder named above as main held it before
# that merge: the tests would run on what main ran them on, and the
# way back from a break isn't to wait 16 minutes on them while main
# stands red. The gate proves it of the head by git's trees, taking
# nothing from the head but which merge its message names:
# - the head is one commit, on a commit the merge before it holds;
# - its message names, as git's revert words it, a merge of two on
#   main's own line;
# - its tree is the one git makes of taking that merge back there,
#   to its first parent, and so holds nothing else;
# - each folder named above is, at the head and in its merge, as the
#   main before the merge taken back held it, so nothing changed
#   there since that the taking back is mixed with;
# - and each is, in its merge, as green holds it, or as main came
#   to hold it somewhere on its own line from the remote's branch
#   green to its tip, the tests kept as passed on exactly that, and
#   hasn't gone back from since; green being a commit of that line,
#   the main every check last passed at, the tests among them.
# The last is what says the tests passed on what it goes back to,
# and `stood_at` below says how it is read.
# Until the second change after this rule, 7 December 2026, the first
# parent of the merge taken back stood for that, a commit that need
# never have been a main or had the tests asked of it: the inner
# merge of a train whose second head undid its first, which landed
# owing none; or the break itself, where the merge taken back had
# taken it back. Each then merged as a way back, untested. The change
# between asked for green's own folders alone, which shut the way
# back wherever another change there had landed since green.
# Any other head pays the tests, and one whose message names what it
# takes back is told in `notes` which of these it fails. Whether a
# head is such a way back is left in `plain`. The checks every merge
# waits for are owed at its tip as at any other. A git that can't
# make the taking back, ending other than in a clash, has said
# nothing, so the gate judges nothing.
plain=0
notes=()
# What the remote's branch green names, left in `green`, and nothing
# where it names no such branch: git lists every branch whose name
# ends in the words asked for, and only the one named so in full is
# green. A git that can't read the remote has said neither, so the
# gate judges nothing.
green=""
green_at() {
  local listed ended=0 at name
  green=""
  listed=$(git ls-remote --exit-code origin refs/heads/green) || ended=$?
  ((ended != 2)) || return 0
  if ((ended != 0)); then
    echo "merge-gate: git couldn't read origin's branch green, ending ${ended} as it" \
      "says above, so the gate judged nothing. Ask once more." >&2
    exit 4
  fi
  while read -r at name; do
    [[ ${name} != refs/heads/green ]] || green=${at}
  done <<< "${listed}"
}
# Where main, on its own line from green to its tip, came to hold the
# folders named above as the commit named does, left in `stood`: the
# commit it last came to them at, where the tests are kept as passed
# on exactly them and main hasn't gone back from them since, and
# nothing otherwise, with why in `unstood`, the commit that is said
# of in `at_which`, and the commit the tests are kept at in
# `ran_where`.
#
# Green's own folders stand whatever main did since: every check
# passed at that main, the tests among them. Any other coming stands
# on a record, read as `tested_at` reads one: the tests kept at a
# commit of its stretch of main's line, the commits that hold the
# folders so from that coming until main next changes them, or at the
# head one of those laid, where that head holds them the same. With
# none kept in its own stretch, a coming rests on the one before it
# to the same folders, where main didn't go back from them between.
# The shape of a merge proves nothing here: until this change's
# second head, 7 December 2026, a merge that held the folders as a
# head that takes nothing back did was read as tested, which the
# inner merge of a train tested at its tip alone never was, nor a
# merge pushed by hand.
#
# Main has gone back from them where a later commit of the line
# holds the folders as one before them did: the inner merge of a
# train whose last head undid it, which landed owing no tests, and
# a merge that broke main and was taken back. So it has where a
# later commit of the line brought a commit that says it takes
# one back, as
# `takes_back` below reads it, left in `gone_by` beside the commit
# of the line that brought it, in `gone_in`, and in `gone_for` the
# commit it counted for where its words name that one only by
# letters another name shares: a break taken back
# with another change beside it left standing leaves folders main
# never held, and until the change after 7 December 2026 that
# reads those words a head that took such a taking back away was
# called plain on the other change's tests, and laid the break
# again. Every later commit of the line is read so, one that left
# the folders as they were among them: until the fifth change that
# reads those words a head that took a break back and laid it
# again went unread, and a later taking back of the laying was
# spared as a change laid since. A change laid after main came to
# them, taken back, took nothing of them, and neither did other
# code. None of these is
# laid again as a way back; laid again with its tests, it counts
# from there. A going back made by hand, with no such words, to
# folders main never held isn't seen.
#
# A git that can't say what a commit holds there, or which commits
# the line is, has said nothing, so the gate judges nothing.
stood=""
unstood=""
at_which=""
ran_where=""
gone_by=""
gone_in=""
gone_for=""
folder=""
folder_at() {
  if ! folder=$(git ls-tree "$1" -- "${suites_for[@]}"); then
    echo "merge-gate: git couldn't read ${suites_for[*]} at ${1:0:12}, failing as it" \
      "says above, so the gate judged nothing. Ask once more." >&2
    exit 4
  fi
}
# Whether commit `$1` changed the folders against its first parent,
# left in `touches`. `$2` says what the commit is where git can't
# say.
touches=0
touched() {
  local code=0
  git diff-tree --quiet --no-commit-id -r --root --diff-merges=first-parent "$1" \
    -- "${suites_for[@]}" || code=$?
  if ((code > 1)); then
    echo "merge-gate: git couldn't say whether ${1:0:12}, $2, changed" \
      "${suites_for[*]}, ending ${code} as it says above, so the gate judged" \
      "nothing. Ask once more." >&2
    exit 4
  fi
  touches=${code}
}
# Whether commit `$2` holds commit `$1`, left in `holds`. `$3` says
# what the first is where git can't say.
holds=0
held_by() {
  local code=0
  git merge-base --is-ancestor "$1" "$2" || code=$?
  if ((code > 1)); then
    echo "merge-gate: git couldn't say whether ${2:0:12} holds ${1:0:12}, $3," \
      "ending ${code} as it says above, so the gate judged nothing. Ask once more." >&2
    exit 4
  fi
  holds=$((code == 0))
}
# What the tree of `$2` holds of the folders beyond the tree of `$1`,
# as git's id of that patch, left in `patch`, and nothing where they
# hold the same there. `$3` says what is asked where git can't say.
# Its id of the patch's letters alone, the spaces left out, is left
# in `coarse`.
patch=""
coarse=""
patch_of() {
  local diff
  if ! diff=$(git diff-tree -p "$1" "$2" -- "${suites_for[@]}") ||
    ! patch=$(git patch-id --verbatim <<< "${diff}") ||
    ! coarse=$(git patch-id --stable <<< "${diff}"); then
    echo "merge-gate: git couldn't say what $3 changed in ${suites_for[*]}," \
      "failing as it says above, so the gate judged nothing. Ask once more." >&2
    exit 4
  fi
  patch=${patch%% *}
  coarse=${coarse%% *}
}
# A commit of the gate's own that holds the folders alone, as commit
# `$1` holds them, left in `alone`: what a merge of three is made of
# with nothing beside the folders to clash in it. It bears no seat's
# name, clock or key, so it is the same commit on every seat. A git
# that fails making it leaves none, and so does one that lays the
# folders out other than as `$1` holds them and ends 0: git passes
# over a name it won't keep in an index, as `.git`, saying so and
# no more, and a folder short of that name would be judged as the
# commit's own. The first commit laid out short so is left in
# `unkept_at`, since asking again lays it out no fuller.
alone=""
unkept_at=""
alone_of() {
  local index=${scratch}/alone tree made laid
  alone=""
  rm -f "${index}"
  # Each entry by its whole name from the top, as an index keeps it:
  # said from the crate's folder, the folders would be laid at the
  # top of the tree made here and read there as no folders at all.
  git ls-tree -r -z --full-name "$1" -- "${suites_for[@]}" > "${scratch}/listed" || return 0
  GIT_INDEX_FILE="${index}" git update-index -z --index-info \
    < "${scratch}/listed" || return 0
  tree=$(GIT_INDEX_FILE="${index}" git write-tree) || return 0
  folder_at "${tree}"
  laid=${folder}
  folder_at "$1"
  if [[ ${laid} != "${folder}" ]]; then
    [[ -n ${unkept_at} ]] || unkept_at=$1
    return 0
  fi
  made=$(GIT_AUTHOR_NAME=merge-gate GIT_AUTHOR_EMAIL=merge-gate@localhost \
    GIT_AUTHOR_DATE=2000-01-01T00:00:00Z GIT_COMMITTER_NAME=merge-gate \
    GIT_COMMITTER_EMAIL=merge-gate@localhost \
    GIT_COMMITTER_DATE=2000-01-01T00:00:00Z \
    git commit-tree --no-gpg-sign -m "the folders alone" "${tree}") || return 0
  alone=${made}
}
# Whether what commit `$2` changed in the folders from `$1`, the
# commit it was made on, when taken out of them as commit `$3` holds
# them, leaves them as commit `$4` holds them: left in `exact`. It is
# taken out as git takes a commit back, by a merge of three: the
# folders as `$3` holds them and as `$1` does, from how `$2` holds
# them, each alone. So a change comes out where the commit made it
# and nowhere else, and one whose lines, or the lines beside them,
# changed since clashes and leaves nothing of the kind. A file is
# never paired with one it was renamed from, no attribute of the
# checkout's or of the seat's own file is read, and every file is
# merged by its lines whatever driver a seat names for files with
# no attribute, so those change no answer; a `merge` attribute in
# the repository's own `info/attributes` is still read, and so is
# what a seat sets of how lines are paired or their ends read:
# `merge.renormalize` with `core.autocrlf` made a clash a clean
# merge in one case tried, so those may change an answer on the
# seat that sets them. A git that fails otherwise has said neither,
# and one that laid a commit's folders out short of a name it
# keeps in no index is said as that, which no asking again mends.
#
# Until the seventh change after 7 December 2026 that reads those
# words the change was taken out as a patch, which git lays
# wherever its lines fit: a copy of a break whose own neighbours
# had changed since came out of the break's place instead, and
# spared it, and a slip whose lines a later commit laid again
# nearer the line its patch names came out of the copy, and
# counted.
exact=0
undoes() {
  local code=0 base ours theirs tree left
  exact=0
  alone_of "$2"
  base=${alone}
  alone_of "$3"
  ours=${alone}
  alone_of "$1"
  theirs=${alone}
  if [[ -n ${unkept_at} ]]; then
    echo "merge-gate: ${unkept_at:0:12} holds a name under ${suites_for[*]} that git" \
      "keeps in no index, as .git, passing it over as it says above, so the gate" \
      "couldn't lay out what ${2:0:12} changed there and judged nothing. Asking" \
      "once more ends the same while a commit the head holds bears such a name." >&2
    exit 4
  fi
  if [[ -z ${base} || -z ${ours} || -z ${theirs} ]]; then
    echo "merge-gate: git couldn't lay out what ${2:0:12} changed in ${suites_for[*]}" \
      "to take it out of them as ${3:0:12} holds them, failing as it says above," \
      "so the gate judged nothing. Ask once more." >&2
    exit 4
  fi
  tree=$(GIT_ATTR_SOURCE="${empty_tree}" GIT_ATTR_NOSYSTEM=1 git \
    -c core.attributesFile=/dev/null -c merge.default=text \
    -c merge.renames=false -c merge.directoryRenames=false \
    merge-tree --write-tree --no-messages \
    --merge-base="${base}" "${ours}" "${theirs}") || code=$?
  if ((code > 1)); then
    echo "merge-gate: git couldn't take what ${2:0:12} changed out of ${suites_for[*]}" \
      "as ${3:0:12} holds them, ending ${code} as it says above, so the gate" \
      "judged nothing. Ask once more." >&2
    exit 4
  fi
  ((code == 0)) || return 0
  folder_at "${tree%%$'\n'*}"
  left=${folder}
  folder_at "$4"
  [[ ${left} != "${folder}" ]] || exact=1
}
# The first parent of commit `$1`, left in `parent`, and nothing
# where it has none.
parent=""
parent_of() {
  local code=0
  parent=$(git rev-parse --verify --quiet "$1^1") || code=$?
  if ((code > 1)); then
    echo "merge-gate: git couldn't say what ${1:0:12} was made on, ending ${code}" \
      "as it says above, so the gate judged nothing. Ask once more." >&2
    exit 4
  fi
  ((code == 0)) || parent=""
}
# The commits the name `$1` names, each on a line of `meant`, where
# `$2` says it takes that name back and `$3` brought `$2`, and in
# `read_as` the one git reads the name as, where it reads it as one.
# A name cut short may be one several commits share, which git
# reads as none: any commit made after a name was cut comes to
# share four letters of it one time in 65536, and on 9 December
# 2026 a commit the gate's own test made did. It may be a branch's
# or a tag's too, which git reads ahead of any sha. So a name short
# of a whole sha names the commit git reads it as and every commit
# that begins with it besides, a tag that does by the commit it
# marks: the break among them is still asked what it changed, and
# a branch or a tag can add a commit and never hide one. A tree or
# a file that begins with it is passed over, asked what it is
# before it is asked for as a commit, so that git says nothing of
# it above a gate that goes on. Of a tree or a file that alone
# begins with it git speaks though asked to be quiet, so what it
# says of a name it reads as no commit is kept from above the
# gate's answer. It is asked once, its words taken with its answer:
# where it fails outright those words are said above the gate's as
# it said them, and where it names a commit the name is its last
# line, whatever it warned of first. Asked a second time to be
# heard, a git that failed the once and answered the next would
# leave the gate pointing above at nothing.
meant=""
read_as=""
names_commits() {
  local code=0 full all each kind
  meant=""
  read_as=""
  all=$(git rev-parse --verify --quiet "$1^{commit}" 2>&1) || code=$?
  if ((code > 1)); then
    [[ -z ${all} ]] || echo "${all}" >&2
    echo "merge-gate: git couldn't say what commit ${1:0:12} names, which" \
      "${2:0:12} says it takes back and ${3:0:12} brought, ending ${code} as" \
      "it says above, so the gate judged nothing. Ask once more." >&2
    exit 4
  fi
  if ((code == 0)); then
    full=${all##*$'\n'}
    if [[ ! ${full} =~ ^[0-9a-f]{40}$ ]]; then
      [[ -z ${all} ]] || echo "${all}" >&2
      echo "merge-gate: git named no commit by ${1:0:12}, which ${2:0:12} says" \
        "it takes back and ${3:0:12} brought, though it ended 0, saying what" \
        "stands above, so the gate judged nothing. Ask once more." >&2
      exit 4
    fi
    meant=${full}$'\n'
    read_as=${full}
  fi
  ((${#1} < 40)) || return 0
  if ! all=$(git rev-parse --disambiguate="$1"); then
    echo "merge-gate: git couldn't list what begins with ${1:0:12}, which" \
      "${2:0:12} says it takes back and ${3:0:12} brought, failing as it says" \
      "above, so the gate judged nothing. Ask once more." >&2
    exit 4
  fi
  while read -r each; do
    [[ -n ${each} ]] || continue
    if ! full=$(git rev-parse --verify "${each}^{}") || ! kind=$(git cat-file -t "${full}"); then
      echo "merge-gate: git couldn't say what ${each:0:12} is, one that" \
        "begins with ${1:0:12}, which ${2:0:12} says it takes back and ${3:0:12}" \
        "brought, failing as it says above, so the gate judged nothing." \
        "Ask once more." >&2
      exit 4
    fi
    [[ ${kind} == commit && ${full} != "${read_as}" ]] || continue
    meant+="${full}"$'\n'
  done <<< "${all}"
}
# Whether a commit `$3` brought onto `$2`, main before it, took back
# something the folders were made of, left in `took`, with the
# commit that says so in `took_by` and, where it counted only for a
# commit its words name by letters another name shares, that commit
# in `took_for`. `$1` is the last main that held the folders asked
# of and `$4` the main they came to stand so at.
#
# A commit it brought that says it takes one back took something
# where a commit it names is one `$1` holds and either of the two
# changed the folders. One that changed them and names none `$1`
# holds took something too, whatever it names, but where `its_own`
# below finds its change there exactly the undoing of one commit
# laid since main came to the folders: such a change, taken back,
# took nothing of them.
#
# A name is read from four of a sha's letters on, as short as git
# cuts one: one this checkout holds no commit for, or a tree or a
# file, names nothing, and one short of a whole sha names the
# commit git reads it as, a branch's or a tag's ahead of a sha's,
# and each commit that begins with it besides, as `names_commits`
# above finds them. Until the second
# change after 7 December 2026 that reads those words any commit
# `$2` held counted, so a change laid after main came to the
# folders, taken back, read as main going back from them, and so
# did other code taken back beside a change there. Until the third
# only the commit named was asked what it changed, so a merge
# taken back to its second parent, or commits taken back as one
# under the oldest's name, took a break out unseen; and a name git
# cut short was passed over. Until the fourth a taking back counted
# only where the commit it names was one `$1` holds, so one that
# took a break out and names a commit main never held, as the tip
# a writer built, a twin, the last of a list or a later change
# taken back with it, was passed over, and so was a name under
# seven letters. Until the fifth the change undone had to be the
# one named, made on `$1` itself, so a head that took back a slip
# of its own counted wherever main had moved by one merge before
# it landed, or its commits had been laid again as a rebase lays
# them, their names in its words no longer its own. Until the
# ninth a name several commits share named nothing, as git reads
# one: a taking back that left the folders to another commit and
# named a break by letters a later commit had come to share was
# passed over. Until the tenth a branch or a tag of the name was
# read in place of the commits that begin with it, so one that
# marked a commit main never held hid a break named by its letters.
took=0
took_by=""
took_for=""
takes_back() {
  local revs rev said taken undid full counts plainly shared
  took=0
  took_by=""
  took_for=""
  if ! revs=$(git rev-list -E --grep='This reverts commit [0-9a-f]{4}' "$2..$3"); then
    echo "merge-gate: git couldn't read what ${3:0:12} brought onto ${2:0:12}," \
      "failing as it says above, so the gate judged nothing. Ask once more." >&2
    exit 4
  fi
  while read -r rev; do
    [[ -n ${rev} ]] || continue
    if ! said=$(git log -1 --no-show-signature --format=%B "${rev}"); then
      echo "merge-gate: git couldn't read what ${rev:0:12} says, which ${3:0:12}" \
        "brought onto ${2:0:12}, failing as it says above, so the gate judged" \
        "nothing. Ask once more." >&2
      exit 4
    fi
    [[ ${said} =~ This\ reverts\ commit\ [0-9a-f]{4} ]] || continue
    touched "${rev}" "a taking back ${3:0:12} brought"
    undid=${touches}
    counts=0
    plainly=0
    shared=""
    while [[ ${said} =~ This\ reverts\ commit\ ([0-9a-f]{4,40}) ]]; do
      taken=${BASH_REMATCH[1]}
      said=${said#*"This reverts commit ${taken}"}
      names_commits "${taken}" "${rev}" "$3"
      while read -r full; do
        [[ -n ${full} ]] || continue
        held_by "${full}" "$1" "which ${3:0:12} brought a taking back of"
        ((holds)) || continue
        if ((!undid)); then
          touched "${full}" "which ${3:0:12} brought a taking back of"
        fi
        ((undid || touches)) || continue
        counts=1
        if [[ ${full} == "${read_as}" ]]; then
          plainly=1
        else
          shared=${full}
        fi
      done <<< "${meant}"
    done
    if ((undid && !counts)); then
      its_own "${rev}" "$1" "$4"
      counts=$((!spared))
    fi
    if ((counts)); then
      took=1
      took_by=${rev}
      took_for=""
      ((plainly)) || took_for=${shared}
    fi
  done <<< "${revs}"
}
# Whether what commit `$1` changed in the folders is exactly the
# undoing of what one commit did there that it holds and `$2`, the
# last main to hold the folders asked of, doesn't, and that was
# made on a commit that holds `$3`, the main they came to stand so
# at: left in `spared`. The two changes are first held against each
# other by git's id of a patch, which is of its lines and the three
# kept either side of them as they stand, and not of where they
# lie; so a slip taken back after the lines beside it changed, in
# their letters or only in their spaces, isn't found, and counts.
# The id left spaces out while the change was taken out as a
# patch, which held the kept lines to their letters and spaces
# itself; a merge of three holds only the lines it changes, and
# would spare a slip whose line two or three off was spaced anew.
#
# That id is blind to place, which can spare as well as count: the
# lines of a break laid a second time elsewhere, between the same
# three lines, have the break's own id. So the commit found must
# also come out of the folders as the taking back's parent holds
# them and leave them as the taking back does, or it spares
# nothing. Until the sixth change after 7 December 2026 that reads
# those words the id alone spared.
#
# The commit found is the oldest `$1` holds, and `$2` doesn't, that
# did there what `$1` undid or what `$1` itself did. Where the
# oldest did what `$1` did, the folders held those lines before any
# commit here laid them: one taken out by hand, laid again, and
# that laying taken back by git's own line took a break out, and
# until the same change the laying spared it. What `$1` did is held
# against a commit by the letters of the two alone, spaces left
# out: from the seventh change after 7 December 2026 that reads
# those words until the eighth it was held as the lines stand, so
# where the line was laid again by hand after one two off was
# spaced anew, the taking out no longer read as the same, and the
# laying taken back was spared.
#
# A commit made on one that doesn't hold `$3` can't be told from a
# twin of a change the folders were made of, or from main merged
# into a head cut before they were, so it spares nothing: a head
# cut before `$3` that takes back a commit of its own there counts.
spared=0
its_own() {
  local undone did lines at on before found="" found_on=""
  spared=0
  parent_of "$1"
  before=${parent}
  [[ -n ${before} ]] || return 0
  patch_of "$1" "${before}" "the taking back ${1:0:12} undid"
  undone=${patch}
  [[ -n ${undone} ]] || return 0
  patch_of "${before}" "$1" "the taking back ${1:0:12}"
  did=${coarse}
  if ! lines=$(git rev-list --topo-order --parents "$1" "^$2"); then
    echo "merge-gate: git couldn't list what ${1:0:12} holds that ${2:0:12}" \
      "doesn't, failing as it says above, so the gate judged nothing. Ask once more." >&2
    exit 4
  fi
  while read -r at on _; do
    [[ -n ${on} && ${at} != "$1" ]] || continue
    patch_of "${on}" "${at}" "${at:0:12}, which ${1:0:12} holds,"
    if [[ ${patch} == "${undone}" ]]; then
      found=${at}
      found_on=${on}
    elif [[ ${coarse} == "${did}" ]]; then
      found=""
    fi
  done <<< "${lines}"
  [[ -n ${found} ]] || return 0
  held_by "$3" "${found_on}" "the main ${suites_for[*]} came to stand so at"
  ((holds)) || return 0
  undoes "${found_on}" "${found}" "${before}" "$1"
  spared=${exact}
}
stood_at() {
  local want line at head i j k to count found left_at=0
  local -a commits heads folders=()
  stood=""
  unstood=""
  at_which=""
  ran_where=""
  gone_by=""
  gone_in=""
  gone_for=""
  folder_at "$1"
  want=${folder}
  if ! line=$(git rev-list --first-parent --reverse --parents "${green}..${main}"); then
    echo "merge-gate: git couldn't read main's own line since green, at" \
      "${green:0:12}, failing as it says above, so the gate judged nothing." \
      "Ask once more." >&2
    exit 4
  fi
  commits=("${green}")
  heads=("")
  while read -r at _ head; do
    [[ -n ${at} ]] || continue
    [[ ${head} != *" "* ]] || head=""
    commits+=("${at}")
    heads+=("${head}")
  done <<< "${line}"
  for at in "${commits[@]}"; do
    folder_at "${at}"
    folders+=("${folder}")
  done
  count=${#commits[@]}
  if [[ ${folders[0]} == "${want}" ]]; then
    stood=${green}
    at_which=${green}
    ran_where=${green}
    return 0
  fi
  for ((i = 1; i < count; i++)); do
    [[ ${folders[i]} == "${want}" && ${folders[i - 1]} != "${want}" ]] || continue
    stood=""
    at_which=${commits[i]}
    to=${i}
    while ((to + 1 < count)) && [[ ${folders[to + 1]} == "${want}" ]]; do
      to=$((to + 1))
    done
    found=""
    for ((j = i; j <= to; j++)); do
      tested_at "${commits[j]}"
      if ((tested)); then
        found=${commits[j]}
        break
      fi
      [[ -n ${heads[j]} ]] || continue
      folder_at "${heads[j]}"
      [[ ${folder} == "${want}" ]] || continue
      tested_at "${heads[j]}"
      if ((tested)); then
        found=${heads[j]}
        break
      fi
    done
    if [[ -n ${found} ]]; then
      ran_where=${found}
    elif ((left_at > 0 && left_at < i)); then
      ran_where=""
    fi
    left_at=0
    gone_by=""
    gone_in=""
    gone_for=""
    if [[ -z ${ran_where} ]]; then
      unstood=unrun
      continue
    fi
    for ((j = to + 1; j < count && left_at == 0; j++)); do
      for ((k = 0; k < i; k++)); do
        [[ ${folders[j]} != "${folders[k]}" ]] || left_at=${j}
      done
      if ((left_at == 0)); then
        takes_back "${commits[to]}" "${commits[j - 1]}" "${commits[j]}" "${commits[i]}"
        if ((took)); then
          left_at=${j}
          gone_by=${took_by}
          gone_in=${commits[j]}
          gone_for=${took_for}
        fi
      fi
    done
    if ((left_at)); then
      unstood=left
    else
      stood=${commits[i]}
    fi
  done
}
way_back() {
  local merge=$1 before=$2 head=$3 said taken line on_line beyond made=0 tree held
  local -a parents its
  plain=0
  said=$(git log -1 --format=%B "${head}")
  if [[ ! ${said} =~ This\ reverts\ commit\ ([0-9a-f]{40}) ]]; then
    if [[ ${said} =~ This\ reverts\ commit\ [0-9a-f]{4} ]]; then
      notes+=("${head:0:12} says it takes one back by a name short of a full sha, which no way back is read by: git -c revert.reference=false revert names it whole")
    fi
    return 0
  fi
  taken=${BASH_REMATCH[1]}
  said="${head:0:12} says it takes back ${taken:0:12},"
  line=$'\n'$(git rev-list --first-parent --parents "${main}")
  on_line="${line}"$'\n'
  line=${line#*$'\n'"${taken} "}
  read -ra parents <<< "${line%%$'\n'*}"
  if ((${#parents[@]} != 2)); then
    notes+=("${said} which is no merge of two on main's own line")
    return 0
  fi
  line=$(git rev-list --parents -n 1 "${head}")
  read -ra its <<< "${line}"
  beyond=$(git rev-list --count "${before}..${head}")
  if ((${#its[@]} != 2 || beyond != 1)); then
    notes+=("${said} and isn't one commit on a commit ${before:0:12} holds")
    return 0
  fi
  tree=$(git merge-tree --write-tree --no-messages --merge-base="${taken}" \
    "${its[1]}" "${parents[0]}") || made=$?
  if ((made > 1)); then
    echo "merge-gate: git couldn't make the taking back of ${taken:0:12} on" \
      "${its[1]:0:12}, ending ${made} as it says above, so the gate judged" \
      "nothing. Ask once more." >&2
    exit 4
  fi
  ((made == 0)) || tree=""
  held=$(git rev-parse "${head}^{tree}")
  if [[ ${tree%%$'\n'*} != "${held}" ]]; then
    notes+=("${said} and holds other than git makes of taking it back on ${its[1]:0:12}")
    return 0
  fi
  changes_suites "${parents[0]}" "${head}"
  ((changed)) || changes_suites "${parents[0]}" "${merge}"
  if ((changed)); then
    notes+=("${said} yet ${suites_for[*]} has changed since ${taken:0:12} landed, so taking it back doesn't leave what main held before it, at ${parents[0]:0:12}")
    return 0
  fi
  green_at
  if [[ -z ${green} ]]; then
    notes+=("${said} yet origin names no branch green, the main the tests last passed at, for it to go back to")
    return 0
  fi
  if [[ ${on_line} != *$'\n'"${green}"[[:space:]]* ]]; then
    notes+=("${said} yet green, at ${green:0:12}, isn't on main's own line")
    return 0
  fi
  stood_at "${merge}"
  if [[ -z ${stood} ]]; then
    said+=" yet that leaves ${suites_for[*]}"
    if [[ ${unstood} == left ]]; then
      said+=" as main held it only where it has gone back from since, last"
      said+=" at ${at_which:0:12},"
      if [[ -n ${gone_by} ]]; then
        said+=" by ${gone_by:0:12}, a taking back ${gone_in:0:12} brought,"
        if [[ -n ${gone_for} ]]; then
          said+=" which names ${gone_for:0:12} by letters another name shares,"
        fi
      fi
      said+=" and what main went back from isn't laid"
      said+=" again without the tests"
    elif [[ ${unstood} == unrun ]]; then
      said+=" as main came to hold it at ${at_which:0:12}, and nothing kept"
      said+=" in ${kept_in} says the tests passed on exactly that, at a"
      said+=" commit of main's line that holds it so or at a head one of"
      said+=" them laid that holds the same, since green, at ${green:0:12}"
    else
      said+=" other than main has held it since green, at ${green:0:12}, the"
      said+=" main the tests last passed at"
    fi
    notes+=("${said}")
    return 0
  fi
  said="merge-gate: ${head:0:12} only takes back ${taken:0:12}, a merge on main's"
  said+=" own line, and leaves ${suites_for[*]} as main held it before that, at"
  said+=" ${parents[0]:0:12}, which is as"
  if [[ ${stood} == "${green}" ]]; then
    said+=" green holds it, at ${green:0:12}, the main that branch says the"
    said+=" tests last passed at"
  else
    said+=" main came to hold it at ${stood:0:12}, where the tests are kept"
    said+=" as passed on exactly that, at ${ran_where:0:12}, and hasn't gone"
    said+=" back from since green, at ${green:0:12}"
  fi
  echo "${said}: so it owes no tests there." >&2
  plain=1
}
# Each commit the tests are owed at and not kept at, left in
# `untested`: none where the tip changes no such folder, nor at a
# head that only takes back a merge of main's, as said above. Kept
# at the tip itself, or at the tip it was, the tests answer for the
# merges under it that hold the folders as that tip does, the ones
# they ran on, and for a tip that is no line of merges; a merge
# under it that holds them otherwise owes the tests at its head as
# under any tip. Until the change of 7 December 2026 that gave the
# way back more than green to go to, they answered for every head
# under the tip, so the inner merge of a train tested at its tip
# alone stood on main's own line with nothing having run on it.
untested=()
no_line=""
owes_tests() {
  local heads line merge before head ran_at=""
  untested=()
  notes=()
  changes_suites "${main}" "${sha}"
  ((changed)) || return 0
  tested_at "${sha}"
  ((!tested)) || ran_at=${sha}
  if [[ -z ${ran_at} && -n ${passed_at} ]]; then
    tested_at "${passed_at}"
    ((!tested)) || ran_at=${passed_at}
  fi
  heads=$(laid "${main}" "${sha}")
  [[ ${heads} != failed ]] || line_unread "${sha}"
  if [[ ${heads} == no ]]; then
    [[ -z ${ran_at} ]] || return 0
    untested=("${sha}")
    no_line=yes
    return 0
  fi
  line=$(git rev-list --first-parent --reverse --parents "${main}..${sha}")
  while read -r merge before head; do
    changes_suites "${before}" "${merge}"
    ((changed)) || continue
    if [[ -n ${ran_at} ]]; then
      changes_suites "${ran_at}" "${merge}"
      ((changed)) || continue
    fi
    tested_at "${head}"
    ((!tested)) || continue
    way_back "${merge}" "${before}" "${head}"
    ((!plain)) || continue
    untested+=("${head}")
    [[ -z ${ran_at} ]] ||
      notes+=("the tests kept at ${ran_at:0:12} ran on ${suites_for[*]} as it holds it, and ${merge:0:12}, which lays ${head:0:12} on main under it, holds it otherwise")
  done <<< "${line}"
}
# What is said of a tip that lacks them: each commit to build them
# at, and the command that does, which a shell runs as it is said.
# The tip itself is named where it is no line of merges, with why, so
# nobody looks for a head whose pass would have answered. A commit
# that holds them only as built from a flake in a folder beside its
# root is told so, where until the third change after 7 December
# 2026 it read as one where they were never built.
#
# What to land once they pass is said as it will then be. Of a tip
# made again that is the tip that passed, if its pass of the checks
# still carries by then, which is held to the tip's own date as to
# its record's: tests started at the head before the tip
# was made end within the thirty minutes a pass carries for, and
# until that third change the gate said flatly that no pass would
# carry by then and sent every such writer to build the checks once
# more. Where the tip made again is no line of merges it names no
# head, and isn't the passed tip made again: it is told so, and to
# make the train again, where it was once told to build the tests at
# itself, which answer nothing of the tip the train makes next.
#
# Which of the paths named it changes is said, and why a change to
# each of those waits: until 9 December 2026 one folder was named,
# and the words said of every tip what is true of that folder alone.
# They are read of the tip against main, where one at least differs
# or no test would be owed.
say_untested() {
  local at each="" builds="" note how at_path brought="" why=""
  for at_path in "${!suites_for[@]}"; do
    changes_suites "${main}" "${sha}" "${suites_for[at_path]}"
    ((changed)) || continue
    brought+="${brought:+ and }${suites_for[at_path]}"
    [[ ${why} == *"${suites_why[at_path]}"* ]] ||
      why+="${why:+ and }${suites_why[at_path]}"
  done
  for at in "${untested[@]}"; do
    each+="${each:+, nor at }${at:0:12}"
    if [[ -r "${passed}/${at}" ]] &&
      grep -qF "\"check\":\"checks.${system}.${suite}\",\"dir\":\"" "${passed}/${at}"; then
      each+=" (kept there only as built from a flake in a folder beside its"
      each+=" root's, which is no pass of them)"
    fi
    builds+="${builds:+ && }nix-offload there ${flake}/${at}"
    builds+=" checks.${system}.${suite}"
  done
  if [[ -n ${no_line} ]]; then
    each+=", the tip itself, which ${not_merges} onto main"
  fi
  how="Build them at a head, whose pass no move of main makes stale, as ${builds}"
  if [[ -n ${passed_at} && -n ${no_line} ]]; then
    how="So ${sha:0:12} isn't ${passed_at:0:12} made again, and names no head"
    how+=" to build them at: make the train again, whose tip is such a line,"
    how+=" and the gate asked of it names each."
  fi
  echo "merge-gate: ${sha:0:12} changes ${brought}, and nothing kept in ${kept_in}" \
    "says checks.${system}.${suite} passed at the head that brings it, ${each}:" \
    "a change there waits for the tests in a debug build, which ${why}." \
    "${how}" >&2
  # Asked only where there is one: a bash older than 4.4, as a Mac's
  # own is, ends on an array that holds nothing where unset names end
  # it, and every refusal here would end 4 there.
  if ((${#notes[@]} > 0)); then
    for note in "${notes[@]}"; do
      echo "merge-gate: ${note}: it owes the tests as any change does." >&2
    done
  fi
  if [[ -n ${passed_at} && -n ${no_line} ]]; then
    return 0
  fi
  # Asked before anything is built at the tip, nothing is there to
  # land again: the train is made once the tests have passed.
  if ((owes)); then
    echo "merge-gate: asked before anything is built at ${sha:0:12}, so no check" \
      "a merge waits for is owed there yet: once the tests pass, make the" \
      "train again and build the checks at its tip." >&2
    return 0
  fi
  if [[ -n ${passed_at} ]]; then
    echo "merge-gate: once they pass there, land ${passed_at} again: it lands where" \
      "it was made, and its pass of the checks last written, no more than" \
      "thirty minutes before. Where either is older by then, make the train" \
      "again, build the checks at its tip and land that." >&2
  else
    echo "merge-gate: once they pass there, land ${sha} again. Where main has moved" \
      "by then, landing it lays its heads onto main again, and names the tip" \
      "to build the checks at where its pass doesn't carry to that." >&2
  fi
}
# What the gate reads of the tip's own record once it merges, kept
# apart while the checks a merge waits for are read of the tip it was.
own=${kept}
# The tests a change under a folder named above waits for are read
# and said before the checks a tip lacks and before whether a pass
# carries, though after every refusal above: until the change after
# 7 December 2026 they were said only once every check a merge waits
# for was kept at the tip, so a writer built those, was told of the
# tests, and built those checks again at a tip made again once the
# tests had passed. A tip made again that owes them ends here, 1:
# whether its pass carries now says nothing of whether it will once
# the tests pass, and until the second change after that day one
# whose pass didn't carry went on to be told to build the checks at
# a tip that may be too old to carry them by then.
owes_tests
if ((${#untested[@]} > 0)); then
  say_untested
  [[ -z ${passed_at} ]] || end_as 1
  ((!owes)) || end_as 1
fi
# Asked only that, the gate ends here, and says what its end is not:
# the words `holds main`, which open every yes to a merge, are never
# said of a tip asked of so.
if ((owes)); then
  echo "merge-gate: ${sha:0:12} owes no tests ${kept_in} lacks, read against" \
    "main at ${main:0:12}: it changes nothing under ${suites_for[*]} there, or" \
    "the tests are kept as passed wherever it does. That is no yes to a" \
    "merge: no count and no check was read, and it is asked of whole as" \
    "it lands."
  end_as 0
fi
if [[ -n ${passed_at} ]]; then
  # Each refusal here ends 3: the pass doesn't carry, and checks built
  # at the tip made again would answer.
  # Where the tip it was left main's line: the first of its own first
  # parents that main's line holds.
  line=$(git rev-list --first-parent "${main}")
  its_line=$(git rev-list --first-parent "${passed_at}")
  was=$(awk 'FNR == NR { on[$0] = 1; next } $0 in on { print; exit }' \
    <(printf '%s\n' "${line}") <(printf '%s\n' "${its_line}"))
  carried=no
  if [[ -n ${was} ]]; then
    carried=$(laid "${was}" "${passed_at}")
  fi
  [[ ${carried} != failed ]] || line_unread "${passed_at}"
  if [[ ${carried} == no ]]; then
    echo "merge-gate: ${passed_at:0:12} ${not_merges}, onto a main of main's own" \
      "line, so no pass at it carries: build the checks at ${sha:0:12}." >&2
    end_as 3
  fi
  if [[ -z ${carried} ]]; then
    echo "merge-gate: ${passed_at:0:12} lays no head onto main's line, so there is" \
      "nothing of it to make again: name the passed tip." >&2
    end_as 3
  fi
  relaid=$(laid "${main}" "${sha}")
  [[ ${relaid} != failed ]] || line_unread "${sha}"
  if [[ ${relaid} == no ]]; then
    echo "merge-gate: ${sha:0:12} ${not_merges}, onto main as it is now," \
      "${main:0:12}, so it isn't ${passed_at:0:12} made again: make the tip again" \
      "and build the checks there." >&2
    end_as 3
  fi
  # The heads of each tip that rides, after the passed tip's own. A
  # tip refused here ends 3 as a pass that doesn't carry does: the
  # landing lays its own heads again without those that ride.
  rode=""
  rode_said=""
  rode_heads=0
  if ((${#rode_tips[@]} > 0)); then
    now=$(date +%s)
    for rode_tip in "${rode_tips[@]}"; do
      word=refs/heads/landing/${rode_tip}
      no_word=0
      listed=$(git ls-remote origin "${word}") || no_word=$?
      if ((no_word != 0)); then
        echo "merge-gate: git couldn't read origin's branch" \
          "landing/${rode_tip:0:12}, ending ${no_word} as it says above, so" \
          "the gate judged nothing. Ask once more." >&2
        exit 4
      fi
      stands=""
      while read -r at name; do
        [[ ${name} != "${word}" ]] || stands=${at}
      done <<< "${listed}"
      if [[ ${stands} != "${rode_tip}" ]]; then
        echo "merge-gate: origin's branch landing/${rode_tip} doesn't" \
          "stand at ${rode_tip:0:12}, so no landing of it is said to have" \
          "begun and" \
          "nothing answers for the heads it laid: lay ${passed_at:0:12}'s" \
          "heads again without them." >&2
        end_as 3
      fi
      its_line=$(git rev-list --first-parent "${rode_tip}")
      rode_on=$(awk 'FNR == NR { on[$0] = 1; next } $0 in on { print; exit }' \
        <(printf '%s\n' "${line}") <(printf '%s\n' "${its_line}"))
      rode_laid=no
      if [[ -n ${rode_on} ]]; then
        rode_laid=$(laid "${rode_on}" "${rode_tip}")
      fi
      [[ ${rode_laid} != failed ]] || line_unread "${rode_tip}"
      if [[ ${rode_laid} == no || -z ${rode_laid} ]]; then
        echo "merge-gate: ${rode_tip:0:12}, named as riding, ${not_merges}," \
          "onto a main of main's own line, or lays no head there, so" \
          "nothing of it rides: lay ${passed_at:0:12}'s heads again without" \
          "it." >&2
        end_as 3
      fi
      made=$(git log -1 --no-show-signature --format=%ct "${rode_tip}")
      since=$((now - made))
      if ((since < 0 || since > 1800)); then
        echo "merge-gate: ${rode_tip:0:12}, named as riding, is dated" \
          "${since} seconds ago, not within the thirty minutes a pass" \
          "carries for," \
          "so its heads ride on no pass: lay ${passed_at:0:12}'s heads again" \
          "without them." >&2
        end_as 3
      fi
      rode_own=$(made_as_one "${rode_on}" "${rode_tip}")
      if [[ -z ${rode_own} ]]; then
        echo "merge-gate: ${rode_tip:0:12}, named as riding, meets main's" \
          "line at ${rode_on:0:12} through a merge that isn't of its own" \
          "making: either main was set back since it was made, and what" \
          "was taken out would ride with its heads, or it is no making" \
          "of a train. Lay ${passed_at:0:12}'s heads again without it." >&2
        end_as 3
      fi
      rode+=$'\n'"${rode_laid}"
      rode_count=$(wc -l <<< "${rode_laid}")
      rode_heads=$((rode_heads + rode_count))
      rode_said+="${rode_said:+, }${rode_tip}"
    done
  fi
  if [[ ${relaid} != "${carried}${rode}" ]]; then
    also=""
    [[ -z ${rode} ]] ||
      also=", and after them those of each tip named as riding, whole,"
    [[ -z ${rode} ]] || also+=" in theirs"
    echo "merge-gate: ${sha:0:12} doesn't lay the heads ${passed_at:0:12} laid, in their" \
      "order${also}, so no pass at one carries to the other:" \
      "build the checks at ${sha:0:12}." >&2
    end_as 3
  fi
  kept=""
  if [[ -r "${passed}/${passed_at}" ]]; then
    kept=$(< "${passed}/${passed_at}")
  fi
  lacking "${checks[@]}"
  build=""
  for check in "${checks[@]}"; do
    build+=" checks.${system}.${check}"
  done
  if ((${#missing[@]} > 0)); then
    echo "merge-gate: nothing kept in ${kept_in} says these passed at ${passed_at:0:12}:" \
      "${missing[*]}. Build the checks a merge waits for at the tip made again, as" \
      "nix-offload there ${flake}/${sha}${build}" >&2
    end_as 3
  fi
  # GNU's stat, then BSD's, as a Mac has.
  written=$(stat -c %Y "${passed}/${passed_at}" 2> /dev/null || stat -f %m "${passed}/${passed_at}")
  now=$(date +%s)
  age=$((now - written))
  if ((age < 0)); then
    echo "merge-gate: what is kept as passed at ${passed_at:0:12} is dated ahead of this" \
      "machine's clock, so nothing says how old that pass is: build the checks" \
      "at ${sha:0:12}." >&2
    end_as 3
  fi
  if ((age > 1800)); then
    echo "merge-gate: what is kept as passed at ${passed_at:0:12} was last written" \
      "${age} seconds ago, more than the thirty minutes a pass carries for: build" \
      "the checks at ${sha:0:12}." >&2
    end_as 3
  fi
  # Any later build at the tip writes its record again, so the tip's
  # own date bounds the pass too: none is older than the tip it is of.
  made=$(git log -1 --no-show-signature --format=%ct "${passed_at}")
  since=$((now - made))
  if ((since < 0 || since > 1800)); then
    echo "merge-gate: ${passed_at:0:12} is dated ${since} seconds ago, not within the" \
      "thirty minutes a pass carries for, whenever its record was last" \
      "written: build the checks at ${sha:0:12}." >&2
    end_as 3
  fi
  heads=$(wc -l <<< "${carried}")
  heads=${heads//[[:space:]]/}
fi

# A suppression line may rise only where a head brings a reader that sees
# more than main's in a Rust file the head leaves as main has it, and only
# by lines that reader counts there and main's doesn't. What that reader
# counts is bounded by the reading a change that loosens the rule waits
# for before it merges (AGENTS.md): one counting a line that turns no
# lint off is a looser rule, which that reading catches, so the gate
# doesn't read the lines itself. That reading
# covers the head's nix/counts.sh and the checks counts-name-their-lines
# and counts-only-fall in its nix/checks.nix, and whatever its flake.nix
# and flake.lock make of them, since those decide what it names. The
# head's reader runs only as counts-name-their-lines, whose output names
# each line it counts; main's reader runs here, as it does below, with
# each risen line put back as main lists it, so no head lists a
# suppression it adds.
# Every check a merge waits for must be kept as passed at the head before
# any rise is judged, since judging one builds from the head's flake.
lacking "${checks[@]}"
if ((${#missing[@]} > 0)); then
  echo "merge-gate: nothing kept in ${kept_in} says these passed at ${sha:0:12}:" \
    "${missing[*]}. Build them at that commit, as nix-offload there" \
    "${flake}/${sha} ${missing[*]}" >&2
  end_as 1
fi
# And the tests a change under a folder named above waits for, said
# above, where a tip made again that lacks them has ended 1 as this
# does: on 3 the train sends its writer to build the checks at the
# tip, which answer nothing here, where the gate's own words name
# what does. Until the change after 7 December 2026 it ended 3.
((${#untested[@]} == 0)) || end_as 1
# What each rise was let through by, said once every other check passes.
let_rise=""
if [[ -n ${rises} ]]; then
  said_rises=$(awk -v list="${suppression_list}" '{ print list ": " $1 " " $3 ", main has " $2 }' \
    <<< "${rises}")
  if [[ ${main_rule} == "${head_rule}" ]]; then
    echo "${said_rises}" >&2
    echo "merge-gate: ${sha:0:12} raises a list that only shrinks, above main's," \
      "with main's own reader: fix the code the line names rather than listing it." >&2
    end_as 1
  fi
  while read -r file _ _; do
    # Git's own name for the key, read with no pathspec magic and unquoted,
    # must be the key: a path through ./ or ../, a doubled slash or a magic
    # word names the file to git but another, or none, to its readers.
    listed=$(git --literal-pathspecs ls-tree -z --full-tree --name-only "${sha}" \
      -- "${below}${file}" | tr -d '\0') || listed=""
    if [[ ${listed} != "${below}${file}" ]]; then
      echo "${said_rises}" >&2
      echo "merge-gate: ${sha:0:12} raises ${file}'s count, naming it other than as git" \
        "does, so it isn't the file its readers count: name it by its path from ${crate:-the top}." >&2
      end_as 1
    fi
    # Each entry as mode and object, read as the key is, so a link or
    # folder named as Rust is no Rust file, and a head that changes either
    # doesn't leave it alone.
    main_blob=$(git --literal-pathspecs ls-tree --format='%(objectmode) %(objectname)' \
      "${main}" -- "${file}")
    head_blob=$(git --literal-pathspecs ls-tree --format='%(objectmode) %(objectname)' \
      "${sha}" -- "${file}")
    if [[ ${file} != *.rs
      || -n ${main_blob} && ${main_blob} != 100644\ * && ${main_blob} != 100755\ * ]]; then
      echo "${said_rises}" >&2
      echo "merge-gate: ${sha:0:12} raises ${file}'s count, and only a Rust file's" \
        "may rise: fix the code rather than listing it." >&2
      end_as 1
    fi
    if [[ -z ${main_blob} || ${main_blob} != "${head_blob}" ]]; then
      echo "${said_rises}" >&2
      echo "merge-gate: ${sha:0:12} raises ${file}'s count but doesn't leave the file as" \
        "main has it, so the rise may hold a lint it turns off itself: fix the code" \
        "rather than listing it." >&2
      end_as 1
    fi
  done <<< "${rises}"
  # MERGE_GATE_BUILD_SECONDS bounds the head's build below, 1800 seconds
  # unless it says otherwise.
  limit=${MERGE_GATE_BUILD_SECONDS:-1800}
  if [[ ! ${limit} =~ ^[1-9][0-9]*$ ]]; then
    echo "merge-gate: MERGE_GATE_BUILD_SECONDS is ${limit}, not a count of seconds" \
      "above 0, so the head's build can't be bounded." >&2
    end_as 1
  fi
  if ! command -v timeout > /dev/null; then
    echo "merge-gate: no timeout command is on this machine's path to bound the build" \
      "of ${sha:0:12}'s reader, so its rise can't be judged: put coreutils' on it." >&2
    end_as 1
  fi
  if ! command -v nix > /dev/null; then
    echo "merge-gate: no nix command is on this machine's path to build ${sha:0:12}'s" \
      "reader, so its rise can't be judged: put nix on it." >&2
    end_as 1
  fi
  # Main's reader judges the head first, below, with each risen file put
  # back at main's count, so a lint the head turns off itself is refused
  # before anything is built from the head.
  awk 'FNR == NR { if (NF) risen[$1] = 1; next } !($1 in risen)' \
    <(printf '%s\n' "${rises}") "${scratch}/tree/${suppression_list}" > "${scratch}/list"
  awk '$2 > 0 { print $1, $2 }' <<< "${rises}" >> "${scratch}/list"
  mv "${scratch}/list" "${scratch}/tree/${suppression_list}"
fi
if ! counted=$(cd "${scratch}/tree" \
  && GIT_DIR="${scratch}/none" bash "${scratch}/counts.sh" 2>&1 < /dev/null); then
  echo "${counted}" >&2
  echo "merge-gate: main's nix/counts.sh refuses ${sha:0:12}; above says why." >&2
  end_as 1
fi
if [[ -n ${rises} ]]; then
  # The head's flake builds its reader only once the keeper kept every
  # check as passed there, above, each built from that flake, so the
  # flake is trusted here as far as those builds of it were. This machine
  # still evaluates it, and builds what it writes, under its own nix
  # settings, so the check runs sandboxed only as they sandbox a build;
  # the flake's own settings are refused. The build says why it failed on
  # its own, as the head's reader, its flake or this machine may be at
  # fault. It's bounded, so a head whose flake never finishes stops the
  # gate rather than the train: nix is killed a minute past the limit if
  # it hasn't stopped. It stays in the gate's own process group, so an
  # interrupt that stops the gate stops it too.
  # The build's path goes to a file, not a pipe, so the gate goes on once
  # timeout returns, whatever nix left running that holds the build's
  # output. Nix's errors go where the gate's go, so as to be seen as they
  # come, and a stray holding those holds only a caller reading them to
  # their end. The train doesn't, but it passes them on, so one reading
  # the train's errors to their end is held.
  status=0
  timeout --foreground --kill-after=60 "${limit}" nix build --no-link --print-out-paths \
    --option accept-flake-config false \
    "git+file://${top}?rev=${sha}#checks.${system}.${lines_check}" \
    < /dev/null > "${scratch}/built" || status=$?
  built=$(< "${scratch}/built")
  if ((status == 124)); then
    echo "merge-gate: ${sha:0:12}'s reader was still building after ${limit} seconds," \
      "so its rise can't be judged: see why its flake takes so long, or raise" \
      "MERGE_GATE_BUILD_SECONDS." >&2
    end_as 1
  fi
  # Timeout passes on the signal that killed nix, so a kill from this
  # machine, as for want of memory, comes back as timeout's own does.
  if ((status == 137)); then
    echo "merge-gate: ${sha:0:12}'s reader was killed, by timeout a minute past" \
      "${limit} seconds or by this machine, so its rise can't be judged: see whether" \
      "this machine ran short of memory, or why its flake takes so long." >&2
    end_as 1
  fi
  if ((status >= 125 && status <= 127)); then
    echo "merge-gate: this machine couldn't start the build of ${sha:0:12}'s reader" \
      "(status ${status}), so its rise can't be judged: timeout or nix says why above." >&2
    end_as 1
  fi
  if ((status != 0)); then
    echo "merge-gate: ${sha:0:12}'s reader couldn't be built here as" \
      "checks.${system}.${lines_check}, so its rise can't be judged. Nix" \
      "says why above: fix the head if its reader or flake fails, or land it from" \
      "a machine that builds ${system}." >&2
    end_as 1
  fi
  # Only a file the build wrote, never a link out of the store.
  if [[ -L ${built} || ! -f ${built} ]]; then
    echo "merge-gate: ${sha:0:12}'s ${lines_check} wrote no file, so its" \
      "rise can't be read." >&2
    end_as 1
  fi
  head_named=$(< "${built}")
  # Read outside any condition, so a reader that fails stops the gate in
  # its own words.
  main_named=$(cd "${scratch}/tree" \
    && GIT_DIR="${scratch}/none" bash "${scratch}/counts.sh" --name-lines < /dev/null)
  unread=$(grep -Evx '[^[:space:]]+ [1-9][0-9]*' <<< "${head_named}"$'\n'"${main_named}" \
    | sed '/^$/d' || true)
  if [[ -n ${unread} ]]; then
    echo "${unread}" >&2
    echo "merge-gate: the readers named these lines as other than PATH LINE, so" \
      "${sha:0:12}'s rise can't be read." >&2
    end_as 1
  fi
  # Each risen file, its counts on main's list and the head's, whether the
  # lines only the head's reader counts there are enough for the rise, how
  # many they are, and each once. For a reader whose names agree with its
  # count they always are, since its kept counts-only-fall holds its count
  # to the head's list and main's reader counted the file at main's. So
  # this only checks that the lines it names beyond main's cover the rise;
  # that reading bounds the rise itself. Awk weighs the rise, as bash's sums
  # wrap past 64 bits and so would let a count that long rise unnamed.
  judged=$(awk '
    FNR == 1 { part++ }
    NF == 0 { next }
    part == 1 { rise[$1] = $2 " " $3; from[$1] = $2; to[$1] = $3; next }
    part == 2 { main[$1 " " $2] = 1; next }
    ($1 in rise) && !(($1 " " $2) in main) && !seen[$1 " " $2]++ {
      only[$1] = only[$1] " " $2
      n[$1]++
    }
    END {
      for (file in rise) {
        fits = n[file] + 0 >= to[file] - from[file] ? "fits" : "short"
        print file, rise[file], fits, n[file] + 0 only[file]
      }
    }
  ' <(printf '%s\n' "${rises}") <(printf '%s\n' "${main_named}") \
    <(printf '%s\n' "${head_named}"))
  while read -r file from to fits count lines; do
    if [[ ${fits} != fits ]]; then
      echo "${said_rises}" >&2
      echo "merge-gate: ${sha:0:12} raises ${file} from ${from} to ${to}, but only" \
        "${count} of the lines its reader counts there are lines main's doesn't." >&2
      end_as 1
    fi
    let_rise+="merge-gate: ${suppression_list} lets ${file} rise from ${from} to ${to}:"
    let_rise+=" ${sha:0:12}'s reader counts lines ${lines} there, and main's doesn't."$'\n'
  done <<< "${judged}"
fi

printf '%s' "${let_rise}"

if [[ -n ${passed_at} ]]; then
  plural=s
  ((heads != 1)) || plural=""
  rides=""
  if ((rode_heads > 0)); then
    rides=" After them it lays ${rode_heads} more, the heads of"
    rides+=" ${#rode_tips[@]} passed tips whose own landings origin says"
    rides+=" have begun, each dated within the thirty minutes a pass"
    rides+=" carries for: ${rode_said}. Their passes are said on origin,"
    rides+=" not kept in ${kept_in}, and none was read here."
  fi
  echo "merge-gate: ${sha:0:12} holds main and is ${passed_at:0:12} made again there:" \
    "the same ${heads} head${plural} in the same order, each merge the tree git" \
    "itself makes, and every check a merge waits for passed at ${passed_at:0:12}, by" \
    "what ${kept_in} kept ${age} seconds ago." \
    "None was built at ${sha:0:12}.${rides}" \
    "No Mac built it: say so in the Validation, and build" \
    "checks.aarch64-darwin.mycelium before a Mac takes it."
  kept=${own}
  lacking "${checks[@]}" "${after[@]}"
  if ((${#missing[@]} > 0)); then
    echo "merge-gate: once it's main, build ${missing[*]} there before a lock or a" \
      "node takes it; merge-gate.sh --after says when they passed."
  fi
  end_as 0
fi
if ((mac)); then
  echo "merge-gate: ${sha:0:12} holds main, every check a merge waits for" \
    "passed there, by what ${kept_in} keeps, and a Mac built it."
else
  echo "merge-gate: ${sha:0:12} holds main and every check a merge waits for" \
    "passed there, by what ${kept_in} keeps. No Mac built it: say so in" \
    "the Validation, and build" \
    "checks.aarch64-darwin.mycelium before a Mac takes it."
fi
lacking "${after[@]}"
if ((${#missing[@]} > 0)); then
  echo "merge-gate: once it's main, build ${missing[*]} there before a lock or a" \
    "node takes it; merge-gate.sh --after says when they passed."
fi
end_as 0
