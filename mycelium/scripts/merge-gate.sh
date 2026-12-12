#!/usr/bin/env bash
set -euo pipefail
chosen=""
scratch=""
ended=0
trap '
  ended=$?
  set +e
  [[ -z ${scratch} ]] || rm -rf "${scratch}"
  if [[ -z ${chosen} ]] && ((ended == 0 || ended == 1)); then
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
# What the crate's checks are, whether a main may be taken, and whether
# a commit keeps the counts that only fall. It stands before no merge:
# AGENTS.md tells the road a head lands by. Long because it is read
# whole, as one file of main's, before any of it runs: what it judges
# by in a second file would be one more a head could bring.
#
#   merge-gate.sh --after SHA
#   merge-gate.sh --lists SHA
#   merge-gate.sh --asks
#   merge-gate.sh --asks --after
#   merge-gate.sh --asks --around
#
# A merge waits for the checks that prove the join; scripts/README.md
# says what each took, and when it came to wait for it. The other tests
# a change can break are its writer's to run before it merges; the
# debug build's run of them all is left for main with the release
# builds, and --after says whether main at SHA may be taken, by a lock
# in core.nix or by a node: SHA is on main, and every Linux check
# passed there, those left for main among them, by the lists the gate
# at SHA itself names where it can say them (as said where a landing
# is judged, below) and by the lists here otherwise. Nothing takes a
# main before that, and a check red there is mended by the next change
# or reverts the change it names. The yes is for SHA and all it held,
# so it covers every landing before it, and SHA must be on main's own
# line, its first parents: a head a merge put under main isn't and
# gets none. That line is what the gate can read, not where main
# stood: merges pushed together leave all but the last on it where
# main never stood, and each holds what the yes says only if the
# checks were built there. Ask main's own copy, from the crate's
# folder, so the gate that judges is main's, and so that a copy git
# can't show asks nothing, where a pipe into bash would end well
# having said nothing:
#
#   git fetch -q --no-tags origin +refs/heads/main:refs/remotes/origin/main &&
#     gate=$(git show refs/remotes/origin/main:./scripts/merge-gate.sh) &&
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
# is needed and isn't enough, being as true of a head a merge put under
# main. A set red at a main holding several landings names none of
# them green: the merges on main's line since the main that last
# passed, in order, are whose it may be, and whoever landed second of
# two that broke together mends it in its next change. Where that
# doesn't say which, build the set at each main between, oldest first,
# to find the landing that broke; a change that can't be mended at
# once is reverted. A set red on one test alone, which then passes run
# alone many times at that main, is built once more there before it is
# laid to any change: the tests in a debug build race under load, and
# here they build beside the release builds.
#
# --asks names each check a merge waits for by its whole name, a line
# each, and --asks --after each one left for main, reading no checkout,
# so whatever builds a head or a main asks the gate rather than keep a
# list of its own to fall behind. A list with nothing in it is refused,
# so an end that names nothing is never taken for nothing to build.
# --asks --around names, of the checks a merge waits for, those that
# are a larger repository's own and read the crate's folder, so a
# reader can count them apart from the crate's; they are in what
# --asks alone says too, and where there are none it says nothing and
# ends well, the one list here that may be empty. Main is fetched
# first, and the names go on as lines, which a Mac's zsh passes on as
# bash does where an unquoted word would stay whole there:
#
#   git fetch -q --no-tags origin +refs/heads/main:refs/remotes/origin/main &&
#     gate=$(git show refs/remotes/origin/main:./scripts/merge-gate.sh) &&
#     asks=$(bash -c "${gate}" merge-gate.sh --asks) &&
#     flake=$(sed -n 's/^flake=//p' <<< "${gate}") &&
#     printf '%s\n' "${asks}" | xargs nix-offload there "${flake}/SHA"
#
# Its end is no yes: only a line the gate says of a commit is one.
#
# --lists asks of SHA, a commit that holds main as it is now, whether
# it keeps the counts that only fall (nix/counts.sh) by main's copy of
# that rule; what must hold is said where it is read, below. A head
# is judged by asking it of the commit its merge onto main would make,
# so what is judged is main as it would be. It reads no pass, and
# builds no check but the one a risen count is judged by. Its yes is
# the line it says, and is no yes to a merge. Main's own copy judges,
# so a branch can't loosen the gate it's judged by, read whole before
# any of it runs, so a copy git can't show judges nothing rather than
# end well having said nothing. Main is fetched into the name its copy
# is read from: a checkout set to fetch another branch alone writes it
# nowhere otherwise, and runs the copy it last had:
#
#   git fetch -q --no-tags origin +refs/heads/main:refs/remotes/origin/main &&
#     gate=$(git show refs/remotes/origin/main:./scripts/merge-gate.sh) &&
#     bash -c "${gate}" merge-gate.sh --lists SHA
#
# What counts as passed is what nix-offload's keeper kept: the keeper
# alone writes a pass, in its folder where the machine runs a keeper,
# else in the account's own. Where MERGE_GATE_PASSED names a folder,
# one named as nothing being none, that folder is read in place of
# either, for all --after asks and for whether a Mac built it. Each
# yes to a landing names the folder it read, the name said on one line
# (`%q`), and a folder named is said to be named ahead of whatever the
# gate goes on to say. One is named by this gate's tests, and for a
# pass carried home from the room whose keeper wrote it, that file
# brought unchanged, to a folder of the asking account's own. That
# only the keeper's word is read there rests on the writer: such a
# file the gate can't tell from one made by hand, as it can't in the
# account's own folder on a machine with no keeper, and the terms it
# is carried on are AGENTS.md's. A Mac's build is said, never asked:
# where no Mac answered, the yes says so, and a Mac builds it before a
# Mac takes it (AGENTS.md).

# How the gate ends is its answer to whatever asked, so an end it
# didn't choose is never read as one it did: 0 is its yes and 1 its
# refusal, each reached through end_as. A command failing under it,
# or a copy of it cut short, ends 0 or 1 as well, having judged
# nothing. Such an end is made 4 and says so, by the trap set in the
# gate's first lines; any other is left as it came, under the words of
# whatever ended it. The trap stops heeding what fails under it, since
# a remover that failed there would end the gate 1, a yes among them.
# A copy cut short above the trap, or an empty one, still ends well:
# the yes is the line the gate says.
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
# What the shell that asks holds for git that changes an answer here
# is set aside: told to stop a star at a folder's edge, or to match a
# path whatever its case, git refused a file the gate reads and the
# gate ended as git did.
unset GIT_GLOB_PATHSPECS GIT_ICASE_PATHSPECS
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
usage="Name the commit by its whole sha: merge-gate.sh --after SHA, or merge-gate.sh --lists SHA"
usage+="; or ask for the checks by name, and no commit: merge-gate.sh --asks, or"
usage+=" merge-gate.sh --asks --after, or merge-gate.sh --asks --around"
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
# Whether the counts that only fall are asked of the commit, by
# main's rule; asked of a commit alone, never of a landing.
lists=0
if ((!asks && !after_landing)) && [[ ${1:-} == --lists ]]; then
  lists=1
  shift
fi
if ((asks)); then
  if (($# != 0)) || ((around_alone && after_landing)); then
    echo "merge-gate: ${usage}" >&2
    end_as 1
  fi
elif ((!after_landing && !lists)) || (($# != 1)) || [[ ! $1 =~ ^[0-9a-f]{40}$ ]]; then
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
crate=mycelium
# The same folder with the slash a path said from the top needs after
# it, and nothing where the crate is the top.
below=${crate:+${crate}/}
# The flake a writer is told to build a check from, a commit's sha
# after it.
flake=github:Jitsusama/core.nix
system=x86_64-linux
# Every check the flake has on Linux is in one of these two lists; nix/checks.nix
# fails when they and the flake's part ways. These a merge waits for.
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
  protocol-reads-as-one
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
ahead=mycelium-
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
around=(
  mycelium-link-key-reaches-what-core-names
  mycelium-changes-reader-makes-its-rounds
  mycelium-takes-the-changes-reader-s-words
  mycelium-table-names-mycelium-s-own-sources
  mycelium-kit-builds-here
  mycelium-begins-none-after-a-boot-beside-the-shell
  mycelium-carry-guards-match-its-lock
  a-reopen-reads-its-lock-s-words
  a-secret-ask-is-spelt-as-its-node-spells-it
  pineapple-reads-an-ending-as-its-node-gives-it
)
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
# third change after 7 December 2026 the gate there read a head that
# held main as one that didn't. It judges nothing in one.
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
# What the keeper kept as passed at the commit, and which of the checks
# named aren't among it, left in missing. A check counts only as built
# from the flake at the commit's root: the keeper's record says which
# folder's flake a check was built from, a line for each check as
# {"check":"checks.x86_64-linux.NAME","dir":null}, and a commit may
# bring a flake in a folder beside that names a check as it likes and
# builds nothing.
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
# Whether a Mac built it, said as a landing ends.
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
  # Every main is on main's line of first parents, and a head a merge
  # put under main, a merge's second parent, isn't. The line holds
  # merges main never stood at too, so the yes names the line rather
  # than where main stood.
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
  # built there to pass it. Until the change after 10 December 2026's
  # first the lists here judged every landing, and from the merge that
  # made a twelfth check wait no main before it could be taken by
  # main's own gate. A landing whose tree holds no gate, or a gate from
  # before one answered --asks, or one that answers with anything but
  # checks named whole, or names a check both as one a merge waits for
  # and as one left for main, is judged by the lists here, whole. Its
  # gate is run only here, once the landing is found on main's own line
  # above, and only where its words ask whether it was asked for its
  # lists: one from before that reads `--asks` as the commit to judge
  # and fetches for it. Where a landing's own lists lack a name the
  # lists here hold, the yes names it, so a check taken out of a gate's
  # lists reads as one in every yes from then on.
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
if ((!held)); then
  echo "merge-gate: ${sha:0:12} doesn't hold main as it is now, ${main:0:12}," \
    "so its lists can't be read against main's. Ask of the commit that" \
    "merges it onto main, or of the head made again there." >&2
  end_as 1
fi

# The counts that only fall (nix/counts.sh), judged by main's copy of the
# rule over the head's own tree, each of the head's lists only shrinking
# against main's but by the lines a sharper reader it brings sees on main,
# as said below, so a head can neither loosen the rule it's judged by nor
# list its own new entry; a looser rule it brings judges only the heads
# after it, as a change to the rule, read before it merges. Main must
# have the rule, since a head's own copy would judge the head by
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
rises=""
# A tree git can't write out is the head's to mend, and no asking
# again would change it, only where git writes main's own out beside
# it: a disk that is full or a scratch folder gone fails for both and
# says nothing of the head, nor does a git a signal stopped. Until
# the change after 7 December 2026 the gate ended there as git did,
# and until the one after that it refused the head whatever had
# failed.
write_out "${sha}" index tree
head_unwritten=${unwritten}
if ((head_unwritten > 128)); then
  echo "merge-gate: git was stopped writing ${sha:0:12}'s tree out, ending" \
    "${head_unwritten}, so the gate judged nothing. Ask once more." >&2
  exit 4
fi
write_out "${main}" main-index main-tree
if ((unwritten && head_unwritten)); then
  echo "merge-gate: git can't write ${sha:0:12}'s tree out, nor main's own," \
    "${main:0:12}, beside it, as it says above: that is this machine's to" \
    "mend, the folder its scratch is made in first, and says nothing of" \
    "the head, so the gate judged nothing." >&2
  exit 4
fi
if ((unwritten)); then
  echo "merge-gate: git can't write main's tree, ${main:0:12}, out beside" \
    "${sha:0:12}'s, as it says above, so the gate judged nothing. Ask once more." >&2
  exit 4
fi
if ((head_unwritten)); then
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
git show "${main}:./${rule}" > "${scratch}/counts.sh"
# What main's rule says of the head's tree against main's, asked by one
# of its words, left in `said`; where it can't say, the head is refused
# for what went unsaid.
ask_rule() {
  local unsaid=0
  said=$(cd "${scratch}/tree" && GIT_DIR="${scratch}/none" bash "${scratch}/counts.sh" \
    "$1" "${scratch}/main-tree" 2>&1 < /dev/null) || unsaid=$?
  if ((unsaid)); then
    echo "${said}" >&2
    echo "merge-gate: main's ${rule} can't say $2," \
      "ending ${unsaid} as it says above, so it doesn't merge." >&2
    end_as 1
  fi
}
if [[ ! ${head_rule} =~ ${as_file} ]]; then
  echo "merge-gate: ${sha:0:12} doesn't keep ${rule} as a file, so main would" \
    "have nothing to judge the next head by: keep the rule." >&2
  end_as 1
fi
# Each of the head's lists against main's, by main's rule, which reads
# them so of any tree: a line main lacks or counts lower raises the
# list, and one the rule would misread is refused as it stands. Until
# the change after 12 December 2026 a program of the gate's own did,
# kept like the rule's reading by hand. Main's entry is read outside any
# condition, as the rule's is; one that isn't a file is no list.
for list in nix/long-files-waiting.txt nix/suppressions-waiting.txt; do
  main_entry=$(git ls-tree "${main}" -- "${list}")
  if [[ ! ${main_entry} =~ ${as_file} && -f ${scratch}/main-tree/${list} ]]; then
    rm "${scratch}/main-tree/${list}"
  fi
done
ask_rule --name-raised "what ${sha:0:12} adds to a list"
rises=$(sed -n 's/^rise //p' <<< "${said}")
raised=$(sed '/^$/d; /^rise /d' <<< "${said}")
if [[ -n ${raised} ]]; then
  echo "${raised}" >&2
  echo "merge-gate: ${sha:0:12} raises a list that only shrinks, above main's:" \
    "fix the code the line names rather than listing it." >&2
  end_as 1
fi
# No code file past 800 lines grows and none arrives, whatever it says
# of its length: main's rule names each the head holds longer than
# main's tree does, so a head moves out what it adds.
ask_rule --name-grown "which long files ${sha:0:12} lengthens"
if [[ -n ${said} ]]; then
  echo "${said}" >&2
  echo "merge-gate: ${sha:0:12} lengthens a code file past 800 lines, or brings one:" \
    "above, each with its lines on main before and at ${sha:0:12} after. Move at least" \
    "after less before lines out of each, into a file of its own, in a refactor" \
    "commit of this head: none grows, whatever it says of why it is long." >&2
  end_as 1
fi
# The one list a count in may rise, as said below.
suppression_list=nix/suppressions-waiting.txt

# A suppression line may rise only where a head brings a reader that sees
# more than main's in a Rust file the head leaves as main has it, and only
# by lines that reader counts there and main's doesn't. What that reader
# counts is bounded by the reading a change that loosens the rule waits
# for before it merges (AGENTS.md): one counting a line that turns no
# lint off is a looser rule, which that reading catches, so the gate
# doesn't read the lines itself. That reading covers the head's
# nix/counts.sh and the checks counts-name-their-lines
# and counts-only-fall in its nix/checks.nix, and whatever its flake.nix
# and flake.lock make of them, since those decide what it names. The
# head's reader runs only as counts-name-their-lines, whose output names
# each line it counts; main's reader runs here, as it does below, with
# each risen line put back as main lists it, so no head lists a
# suppression it adds.
# What each rise was let through by, said ahead of the yes.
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
  # This machine evaluates the head's flake, and builds what it writes,
  # under its own nix settings, so the check runs sandboxed only as they
  # sandbox a build; the flake's own settings are refused. The build says
  # why it failed on its own, as the head's reader, its flake or this
  # machine may be at fault. It's bounded, so a head whose flake never
  # finishes stops the gate rather than whatever asked: nix is killed a
  # minute past the limit if it hasn't stopped. It stays in the gate's
  # own process group, so an interrupt that stops the gate stops it too.
  # The build's path goes to a file, not a pipe, so the gate goes on once
  # timeout returns, whatever nix left running that holds the build's
  # output. Nix's errors go where the gate's go, so as to be seen as they
  # come, and a stray holding those holds only a caller reading them to
  # their end.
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
      "says why above: fix the head if its reader or flake fails, or ask from" \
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

echo "merge-gate: ${sha:0:12} holds main and keeps the counts that only fall, by" \
  "main's ${rule}: no list that only shrinks gains a" \
  "line${let_rise:+ but by the rises said above}, and no code file past 800" \
  "lines grows or arrives. That is no yes to a merge."
end_as 0
