#!/usr/bin/env bash
# A writer's own run of a head before it lands, on a room lent for
# builds: the lints, the tests and the checks a merge waits for, so a
# red among them is the writer's to find and not main's. Long because
# the hold, the tip's checkout and the steps are one run: the hold is
# taken before a thing is laid and handed closed to each step, and
# the tip's checkout is kept by what the hold names; split, each half
# would name those again.
#
#   writers-gate.sh HEAD [TIP]
#
# HEAD is the head's whole sha; TIP the whole sha of the tip made of it
# on main, where one is made. Run main's own copy, as the merge gate is
# run, in a checkout kept for runs, so the steps and their order are
# main's and what main has learned since the head was cut is asked of
# it. What a step runs of the tree is the head's own: `nix/counts.sh`,
# `nix/tree.sh`, `scripts/red-first.sh` and, with no tip, the list its
# own gate names:
#
#   git fetch -q --no-tags origin +refs/heads/main:refs/remotes/origin/main &&
#     run=$(git show refs/remotes/origin/main:scripts/writers-gate.sh) &&
#     bash -c "${run}" writers-gate.sh HEAD TIP
#
# WHERE THE TESTS RUN. With a tip, cargo's tests run in the tip's
# tree, the head as it lands on main: the library's, the command's
# with every file under tests/, the doc tests, and the last step's
# count of programs. Main may hold a test the head was cut before,
# and only the tip holds both that test and what the head changes.
# Until the change of 10 December 2026 that moved them, the tests ran
# in the head's tree whatever tip was named: a head whose own
# tests/ways.rs held 31 tests passed them, landed as main's 1218th,
# and broke a test main had gained at its 1202nd, which nothing ran
# against it until the set at main did. The tip is laid, detached, in
# a checkout of its own kept beside the target folders, under `gate`
# in CARGO_TARGET_DIR, named `tip-` and a short sum of where the
# run's own checkout lies, which it reads for what git holds: two
# runs in two checkouts told to keep their targets in one folder each
# have a tip's checkout of their own. The tests at a tip are built
# in target folders of that checkout's own, beside it and of the
# same name with `.built`, which nothing at the head and no other
# checkout builds into. Cargo keys a crate by its place in its
# workspace, not by where the checkout lies, and takes a build as
# fresh where no source file is newer than it: built into folders
# another tree builds into, a tip whose files are older than that
# tree's build would have that tree's programs run as its own. Git moves it from one run's tip to the next's, so a file the
# two share keeps its date and cargo builds only what differs, and
# what a run left there, changed or untracked, is removed first. One
# run with a tip at a time holds the run's own checkout, by a lock
# on `writers-gate.held` in that checkout's git folder, wherever
# either keeps its targets: taken before the head is laid, kept
# until the run ends and handed to no program a step starts, so one
# a test left running holds nothing. A fetch is handed it closed as
# well: git may leave a fetch's tidying running, which until the
# change after 10 December 2026's sixth could so hold a checkout past
# its run's end. What else is no step is handed it and ends with the
# ask: each asking of git but a fetch, of main's gate, of `nix log`
# and the Mac's own of nix. The file is opened without emptying it,
# and a link or a pipe of that name is refused: a pipe's open would
# wait without end, and did until the change after 10 December
# 2026's fifth. A
# second run with a tip in the same checkout would lay its head and
# its tip from under the first one's steps, so it ends `no-tip`
# before it lays either or runs a step, and is laid again; a run
# with no tip takes no hold and lays its head as it always did,
# under a run with a tip too. Two checkouts that keep their targets
# in one folder still share the head's folders there, clippy's, the
# Mac's and a no-tip run's tests', where cargo may take one's build
# as the other's as it could before this; a land is judged by
# neither, its clippy being the tip's check in nix's sandbox. The
# tip must hold the head, and the log says how far it holds main and
# how many commits main as fetched has gained since: a tip made on
# an older main tests the head on that one, and is not refused for
# it. A tip that doesn't hold the head ends the run 1, and one
# that can't be had or laid ends it `no-tip`, before a lint or a test
# is run for the one and before a test for the other. With no tip the
# tests run at the head, the log says that what main gained since the
# head was cut is not run against it, and such a run lands nothing.
# The lints, the counts, clippy and red-first read the head either
# way, and so do the tests in nix's sandbox where they are owed.
#
# It lays HEAD in the checkout it stands in, detached, so it refuses a
# checkout standing on a branch at any other commit: that one is
# somebody's work. WRITERS_GATE_FROM names where it fetches from, a
# remote or an address, `origin` unless set. What it says is laid under
# the folder WRITERS_GATE_OUT names, or one under TMPDIR named for the
# head: the log, `gate-HEAD8.log`, with each step's rc, seconds and
# end in the order the steps ended; each step's words in a file of its
# own; the keeper's record of what passed at the tip and at the head,
# unchanged, with its sum; and `rc`, with `rc.txt` saying the same.
# It ends 0 where every step did, 1 where one didn't, where main
# couldn't be fetched, where the head, its base or main's gate
# couldn't be read, or where the tip couldn't be had or laid or
# doesn't hold the head, 2 where it was asked for nothing it could
# run, or where git's list of its own names is empty or holds a
# line that is no name of git's.
#
# THE STEPS. The quick lints come first, one after another: rustfmt,
# `nix/counts.sh`, `nix/tree.sh` and rumdl. Where one is red nothing
# else is run. Then, beside one another and each on a target folder
# of its own under CARGO_TARGET_DIR: clippy; `scripts/red-first.sh`
# over what the head adds; a type-check for a Mac; the library's own
# tests; and the command's tests with every file under tests/ and the
# doc tests after them, the tests in the tip's tree where a tip is
# named. Beside those, in nix's sandbox:
#
# - with a tip, the checks a merge waits for, as main's gate names
#   them, at the tip, so the keeper keeps them as passed there and the
#   gate can read them;
# - with no tip, the checks the head's OWN gate names, but clippy and
#   the Mac's type-check, which cargo runs here, at the head. A head
#   cut before a check joined main's list holds no such check in its
#   flake, and asked for it nix ends in seconds having built nothing.
#   Where the head's gate can't say its list, main's is asked;
# - at the head, the tests in a debug build, where the merge gate owes
#   them: where the head changes `src/share`, `src/node/hub.rs`,
#   `tests/hubs.rs` or `tests/realm`, and where a line the head adds to
#   a test names a file nix's sandbox doesn't hold or runs git. The run
#   reads both by itself and says what it read either way.
#
# Its last step counts the test programs that said a result against the
# ones cargo lists, so a program dropped is a red.
#
# THE MAC'S TYPE-CHECK is `cargo check` of the library, the command,
# every test program and the benches for aarch64-apple-darwin, on
# Linux. Nothing is linked, no test is run and no C is compiled, so
# what passed it is type-checked for a Mac and never built for one.
# With a tip, where main's gate names `mycelium-type-checks-for-a-mac`
# among the checks a merge waits for, that check does it at the tip and
# this step says so in one line and isn't run. Where main's gate
# doesn't, the step reads the tip's tree, laid beside the checkout,
# since that tree is what lands. With no tip it reads the head. The
# Mac's standard library is read out of the Mac's own rustc of the
# nixpkgs the tree locks, fetched from the cache and never run. Where
# the cache lacks it, where the tip's tree can't be laid, or where the
# dev shell's own rustc doesn't say where its library is, the step is
# NOT RUN, says so in a line opening `MAC NOT RUN`, and the run goes on
# without it: that is a fault of the room and no red of the head. One
# build script asks a C compiler for the Mac's NEON code, and two
# programs that only write an empty file stand where it asks for a
# compiler and an archiver: a type-check reads the work of neither.
#
# WHAT IT CAN'T SEE. Nix runs the tests with git, openssh and
# util-linux alone on its path, a home it can't write, no node's socket
# and no network, where this run has the dev shell's programs and the
# room's home; so a test leaning on either passes here and may fail at
# main. Of the checks left for main only the tests in a debug build
# are ever built here, and only where owed: the release build, the
# build as shipped and the build that needs no libraries are main's
# set's to find. A tip made again as it lands, on a main that moved
# since this run, has cargo's type-check alone: a test main gained
# between this run's tip and the landing is not run against the head
# until main's set, for at most as long as a pass carries. And the
# tests in a debug build, where owed, are built at the head, so they
# hold no test main gained since it was cut. The head's lists are
# counted by the head's own
# `nix/counts.sh`, where the merge gate counts them by main's. A head
# that changes Cargo.lock always names a tip, since only
# the build in nix reads the hash of what is fetched. And the tests
# under tests/ run while the library's test program still builds beside
# them, so a test holding a bar of time may fail here and nowhere else.
set -uo pipefail
# What git reads from the shell that asked this in place of the
# folder it is asked in, or of the settings its files hold, is taken
# from it: with GIT_DIR or one of its kin set, each asking of git
# here, those that move the tip's checkout among them, would be
# answered for another repository, and a setting handed as to a
# hook's child could name a folder of hooks, whose programs would
# run at each laying of a checkout here. (Git reads no work tree
# from a handed setting, which this said until the change after 10
# December 2026's sixth.) Git itself lists the names that are one
# repository's own, so a name it learns later is set aside as well:
# until the change after 10 December 2026's fifth six were named
# here by hand, and a shell's grafts, its shallow file, its replaced
# objects and the settings it hands went through. GIT_NAMESPACE is
# not on git's list and turns what an address that is a folder
# answers, so it goes with them, and objects are read as they are,
# none replaced. The six named by hand go with them too, whatever
# git lists, and a line of its list that is no name of git's ends
# the run: nothing is unset on such a word. The settings file an
# account signs in by, GIT_CONFIG_GLOBAL, is left: it is the
# account's own, and a room's seats fetch by it.
git_named=
git_own=$(git rev-parse --local-env-vars 2> /dev/null) || git_own=
if [[ -z ${git_own} ]]; then
  echo "writers-gate.sh: git doesn't list the names it reads a repository by, so none" \
    "can be set aside and nothing is run" >&2
  exit 2
fi
by_hand=$'GIT_NAMESPACE\nGIT_DIR\nGIT_WORK_TREE\nGIT_INDEX_FILE\nGIT_OBJECT_DIRECTORY'
by_hand+=$'\nGIT_ALTERNATE_OBJECT_DIRECTORIES\nGIT_COMMON_DIR'
while IFS= read -r name; do
  [[ -n ${name} ]] || continue
  if [[ ! ${name} =~ ^GIT_[A-Z0-9_]+$ ]]; then
    echo "writers-gate.sh: git lists ${name:0:80} among the names it reads a repository by," \
      "which is no name of its own: nothing is unset on that word and nothing is run" >&2
    exit 2
  fi
  [[ -z ${!name+set} || ${name} == GIT_NO_REPLACE_OBJECTS ]] || git_named+=" ${name}"
  unset "${name}"
done <<< "${git_own}"$'\n'"${by_hand}"
export GIT_NO_REPLACE_OBJECTS=1

usage() {
  echo "writers-gate: $1" >&2
  echo "usage: writers-gate.sh HEAD [TIP], each a whole sha" >&2
  exit 2
}
(($# == 1 || $# == 2)) || usage "it takes a head and, where one is made, its tip"
H=$1
TIP=${2:-none}
[[ ${H} =~ ^[0-9a-f]{40}$ ]] || usage "${H} isn't a whole sha"
[[ ${TIP} == none || ${TIP} =~ ^[0-9a-f]{40}$ ]] || usage "${TIP} isn't a whole sha"
work=$(git rev-parse --show-toplevel 2> /dev/null) || usage "it's run inside a checkout"
# The crate's folder, said from the checkout's top with no slash at
# either end: nothing while the crate is the whole repository, and the
# one word here that changes when it lies under a folder of a larger
# one. The run works from that folder of the checkout, and the tests
# from that folder of the tip's, so each path below is said from it.
crate=mycelium
crate_at=${work}${crate:+/${crate}}
# The repository's address, which a commit's checks are asked of by.
flake=github:Jitsusama/core.nix
# The dev shell each step of cargo's and each lint runs in, as the
# flake at the top of the checkout it stands in names it: nothing
# where it is the flake's own. A step names no flake where the shell
# is the flake's own, as it always has, and the one found from where
# it stands, with the shell's name, where it isn't.
shell=mycelium
dev=(nix develop)
[[ -z ${shell} ]] || dev+=(".#${shell}")
from=${WRITERS_GATE_FROM:-origin}
out=${WRITERS_GATE_OUT:-${TMPDIR:-/tmp}/writers-gate-${H:0:8}}
mkdir -p "${out}" || usage "${out} can't be made"
out=$(cd "${out}" && pwd) || usage "${out} can't be read"
L=${out}/gate-${H:0:8}.log
# When this run began, to say the head's age by: how long a head
# waits for its gate is counted nowhere else.
began_at=$(date -u +%s)
aged=
{
  date -u +%FT%TZ
  uname -n
  nproc
  uptime
} > "${L}" 2>&1
# What the shell that asked this names for the run's steps is said
# where it names anything: where main is fetched from, where that
# isn't origin, and the program red-first runs as cargo, where the
# name isn't empty, which red-first reads as none. Until the change
# after 10 December 2026's fourth neither stood in the log, so a
# head read against another place's main, or tested by another
# program, showed nowhere.
# An address is said without whoever it names before its host, who
# may be a key: a log is carried to other rooms. `apart` reads one
# by its shape, as git does, into `bare`, what is said of it, and
# what is left out of every line: `key`, with its `@`; `plain`, the
# same with its percent signs read as git reads them; `more` and
# `past`, tails of a key that git may say apart; and, where it is not said
# at all, `unsaid`, the address whole, and `also`, the address as
# git says it once it has cut what it reads as a key.
# - `NAME::rest` is handed to git's helper NAME, which reads the
#   rest as it likes: said as handed where no `@` stands in the
#   rest, and not said where one does.
# - `http`, `https`, `ftp` and `ftps`: the host is read where curl
#   reads it, after the last `@` before the first slash, question
#   mark or hash. Where an `@` stands past that and before the
#   first slash, git and curl read two hosts, and a key that holds
#   a question mark or a hash can't be told from none: not said.
# - `ssh://`, `git+ssh://` and `ssh+git://`: git hands ssh what
#   stands before the first slash, and ssh reads its host after the
#   last `@` there, but for two things. Git reads a percent sign
#   and the two letters after it as one letter before it looks for
#   anything, so where one stands anywhere the host may be
#   another: not said. And git looks for the first `@` with a
#   bracket after it, or a bracket that opens the address, over
#   the whole of it, and asks the host in those brackets, whatever
#   follows their close: not said where a bracket stands before
#   an `@` in the host, where one opens there and closes past the
#   first slash, or where an `@` and then a bracket stand past it.
# - any other `scheme://` names nobody before its host, or is a
#   helper's: not said where an `@` or a percent sign stands
#   before its first slash.
# - `who@host:path`, ssh's short form, which git reads where a
#   colon stands and no slash before it: the host after the last
#   `@` before the first colon. Where no `@` stands before that
#   colon and one stands past it, git asks the host before the
#   colon, and what follows may be a key: not said. Brackets are
#   read as in ssh's schemes, but that the host runs on to the
#   close of a bracket that opens it, a colon in it or none, so
#   that an address of numbers in brackets is said from its host.
# - anything else, a folder or a name, is said as handed.
# A key in a path or after a question mark is still said as handed.
# Until the change after 10 December 2026's sixth an address with a
# key was said as handed; until the one after its seventh only
# `scheme://` was read, by curl's reading whatever the scheme.
apart() {
  local whole=$1 kind rest host at
  bare=${whole}
  key=
  plain=
  more=
  past=
  unsaid=
  also=
  if [[ ${whole} =~ ^([A-Za-z0-9][A-Za-z0-9+.-]*)::(.*)$ ]]; then
    rest=${BASH_REMATCH[2]}
    if [[ ${rest} == *@* ]]; then
      bare="an address not said: an @ stands in what git hands its helper ${BASH_REMATCH[1]}"
      key=${rest%@*}@
      unsaid=${whole}
    fi
  elif [[ ${whole} =~ ^([A-Za-z0-9][A-Za-z0-9+.-]*)://(.*)$ ]]; then
    kind=${BASH_REMATCH[1]}
    rest=${BASH_REMATCH[2]}
    case ${kind} in
      http | https | ftp | ftps) host=${rest%%[/?#]*} ;;
      *) host=${rest%%/*} ;;
    esac
    rest=${rest:${#host}}
    [[ ${host} != *@* ]] || key=${host%@*}@
    bare=${kind}://${host##*@}${rest}
    case ${kind} in
      http | https | ftp | ftps)
        if [[ ${rest%%/*} == *@* ]]; then
          bare="an address not said: an @ stands past its host's end"
          host+=${rest%%/*}
          key=${host%@*}@
          unsaid=${whole}
          also=${kind}://${host##*@}${rest#"${rest%%/*}"}
        fi
        ;;
      ssh | git+ssh | ssh+git)
        if [[ ${host} == *%* ]]; then
          bare="an address not said: a percent sign stands before its host's end"
          unsaid=${whole}
        elif [[ ${host} == *[][]*@* ]]; then
          bare="an address not said: a bracket stands before an @ in its host"
          [[ ${host} != *@\[* ]] || more=${host%%@\[*}@
          unsaid=${whole}
        elif [[ ${host##*@} == \[* && ${host##*@} != *\]* ]]; then
          bare="an address not said: a bracket is open at its host's end"
          unsaid=${whole}
        elif [[ ${rest} == *@\[* ]]; then
          bare="an address not said: an @ stands before a bracket past its host's end"
          at=${whole#*://}
          key=${at%%@\[*}@
          unsaid=${whole}
        elif [[ ${rest} == *%* ]]; then
          bare="an address not said: a percent sign stands past its host's end"
          unsaid=${whole}
        fi
        ;;
      *)
        if [[ ${host} == *[@%]* ]]; then
          bare="an address not said: an @ or a percent sign stands before its host's end"
          unsaid=${whole}
        fi
        ;;
    esac
  elif [[ ${whole} == *:* && ${whole%%:*} != */* ]]; then
    host=${whole%%:*}
    rest=${whole#*:}
    if [[ ${host##*@} == \[* && ${host##*@} != *\]* && ${rest} == *\]*:* ]]; then
      at=${rest#*\]}
      host+=:${rest%%\]*}\]${at%%:*}
      rest=${at#*:}
    fi
    if [[ ${host} != *@* && ${rest} == *@* ]]; then
      bare="an address not said: an @ stands past its host's end"
      key=${whole%@*}@
      more=${rest%@*}@
      unsaid=${whole}
    elif [[ ${host} == *[][]*@* ]]; then
      bare="an address not said: a bracket stands before an @ in its host"
      key=${host%@*}@
      [[ ${host} != *@\[* ]] || more=${host%%@\[*}@
      unsaid=${whole}
    elif [[ ${rest} == *@\[* ]]; then
      bare="an address not said: an @ stands before a bracket past its host's end"
      key=${whole%%@\[*}@
      unsaid=${whole}
    else
      [[ ${host} != *@* ]] || key=${host%@*}@
      bare=${host##*@}:${rest}
    fi
  fi
  if [[ ${key} == *%* ]]; then
    plain=$(printf '%b' "${key//%/\\x}" 2> /dev/null) || plain=
    [[ ${plain} != */* ]] || past=${plain#*/}
  fi
  [[ ${key} != @ ]] || key=
  [[ ${plain} != @ ]] || plain=
  [[ ${more} != @ ]] || more=
  [[ ${past} != @ ]] || past=
}
apart "${from}"
named=${bare:0:200}
key_named=${key}
plain_named=${plain}
more_named=${more}
past_named=${past}
unsaid_named=${unsaid}
also_named=${also}
if [[ ${from} != origin ]]; then
  echo "WRITERS_GATE_FROM names ${named}: main is fetched from there" >> "${L}"
fi
# What git itself says as it is asked of an address, or for a
# fetch, reaches the log without what is left out above, the
# longest first so that none hides a part of another, with an
# address that isn't said named as one wherever git says it whole,
# and without whoever stands before a host in any `scheme://`:
# git leaves out an address's key as far as its first `@`, so the
# tail of a key that holds one stood in the log until the change
# after 10 December 2026's seventh, and a shell that had git trace
# its askings laid a handed address there whole. Git's words are
# kept in a file beside the log until they are read, as they stood
# in the log itself before, and not in a pipe, which a program git
# left running could hold open without end. The sieve reads bytes,
# not letters, so a word of git's that is no text in this shell's
# tongue is sieved all the same, and one a sed can't read is left
# out with a line that says so: nothing git says ends a run.
within() {
  LC_ALL=C sed -E -e 's~((ssh|git\+ssh|ssh\+git)://)[^/[:space:]]*@~\1~g' \
    -e 's~([A-Za-z][A-Za-z0-9+.-]*://)[^/?#[:space:]]*@~\1~g'
}
sieved() {
  local words cut one at
  local -a cuts
  words=$(< "${out}/fetch-$$.words") 2> /dev/null || words=
  rm -f "${out}/fetch-$$.words"
  for cut in "${unsaid_named}" "${unsaid_read}" "${also_named}" "${also_read}"; do
    [[ -z ${cut} ]] || words=${words//"${cut}"/an address not said}
  done
  cuts=("${key_named}" "${plain_named}" "${more_named}" "${past_named}"
    "${key_read}" "${plain_read}" "${more_read}" "${past_read}")
  for _ in 0 1 2 3 4 5 6 7; do
    cut=
    for at in 0 1 2 3 4 5 6 7; do
      one=${cuts[at]}
      [[ ${#one} -le ${#cut} ]] || cut=${one}
    done
    [[ -n ${cut} ]] || break
    words=${words//"${cut}"/}
    for at in 0 1 2 3 4 5 6 7; do
      [[ ${cuts[at]} != "${cut}" ]] || cuts[at]=
    done
  done
  [[ -z ${words} ]] || printf '%s\n' "${words}" | within >> "${L}" ||
    echo "what git said here couldn't be sieved of a key, so it is left out" >> "${L}"
}
# The address itself is said as git reads it, whatever names it:
# what `origin` or a name handed stands for is the checkout's and
# the account's settings' to say, one that rewrites another among
# them, and until the change after 10 December 2026's sixth a main
# fetched from another repository by such a setting showed nowhere.
# Where git can't say it, the line says that: until the change after
# 10 December 2026's seventh it said main was fetched from nothing.
key_read=
plain_read=
more_read=
past_read=
unsaid_read=
also_read=
reads=$(git ls-remote --get-url "${from}" 2> "${out}/fetch-$$.words") || reads=
if [[ -z ${reads} ]]; then
  reads="an address git couldn't say"
else
  apart "${reads}"
  reads=${bare:0:200}
  key_read=${key}
  plain_read=${plain}
  more_read=${more}
  past_read=${past}
  unsaid_read=${unsaid}
  also_read=${also}
fi
sieved
echo "main is fetched from ${reads}, as git reads ${named} by this checkout's" \
  "and this account's settings" >> "${L}"
if [[ -n ${RED_FIRST_CARGO:-} ]]; then
  echo "RED_FIRST_CARGO names ${RED_FIRST_CARGO:0:200}: red-first runs that as cargo" >> "${L}"
fi
if [[ -n ${git_named} ]]; then
  echo "set where this was asked, and unset here:${git_named}: git answers for the" \
    "checkout this is run in, by the settings its files hold" >> "${L}"
fi
# RED_FIRST_MAIN is the word of whoever runs red-first, and a gate's
# run hands it none: red-first reads main as this run fetches it. A
# shell that held one where this was asked, a room's or a writer's,
# would have had the head read against a line of its own naming,
# with nothing in the log to show it.
if [[ -n ${RED_FIRST_MAIN+set} ]]; then
  echo "RED_FIRST_MAIN was set where this was asked, to «${RED_FIRST_MAIN:0:200}», and is" \
    "unset here: red-first reads main as fetched" >> "${L}"
  unset RED_FIRST_MAIN
fi
# A folder used before says nothing of that run while this one runs.
rm -f "${out}/rc" "${out}/rc.txt" "${out}"/at-tip-*.log "${out}"/at-head-*.log \
  "${out}"/fetch-*.words
end() {
  {
    date -u +%FT%TZ
    uptime
    echo "seconds=${SECONDS}"
    [[ -z ${aged} ]] || echo "head-age=${aged}"
    echo "rc=$1"
  } >> "${L}" 2>&1
  echo "rc=$1" > "${out}/rc"
  echo "rc=$1" > "${out}/rc.txt"
  echo "writers-gate: rc=$1, said in ${L}"
}
cd "${crate_at}" || {
  echo "${crate_at} couldn't be entered${crate:+: this checkout holds no ${crate}, where" \
    "the crate lies, as it stands before the head is laid}, so nothing was run" >> "${L}"
  end no-tree
  exit 1
}
stands=$(git rev-parse HEAD 2> /dev/null) || stands=
if on=$(git symbolic-ref -q --short HEAD) && [[ ${stands} != "${H}" ]]; then
  echo "writers-gate: ${work} stands on ${on}, which isn't ${H:0:12}; the run" \
    "lays the head there, detached, so run it in a checkout kept for runs" >&2
  end on-a-branch
  exit 2
fi
# Four target folders under the one named, since two cargos on one
# folder wait on each other's lock. Each is kept from run to run;
# red-first keeps main's build in a place of its own under the one it
# is handed, held by a lock, so a run beside this one takes the next.
K=${CARGO_TARGET_DIR:-${out}/target}/gate
mkdir -p "${K}"
# The dev shell's cargo is cargo itself here: the run is on a lent room
# already.
export WORK_RUNS_ELSEWHERE=1
# What git says of a fetch is sieved as above. A tidying git leaves
# running after one says what it says to a file that is gone by
# then, where until the change after 10 December 2026's seventh it
# could lay a line in the log past the run's end.
fetched() {
  local code=0
  git fetch -q --no-tags "${from}" "$@" \
    > "${out}/fetch-$$.words" 2>&1 9>&- || code=$?
  sieved
  return "${code}"
}
# A main that can't be fetched is read by nothing: until the change
# after 10 December 2026's fourth the run went on with whatever main
# the checkout last held, and red-first read the head against that.
fetched +refs/heads/main:refs/remotes/origin/main || {
  echo "main can't be fetched from ${named}, so nothing here says what main holds" >> "${L}"
  end no-main
  exit 1
}
# A commit the checkout holds, fetched by its sha where it doesn't.
# Git's word that it isn't there yet is kept from the log: until the
# change of 10 December 2026 that moved the tests it stood there as
# `fatal: Not a valid object name`, once for each asking, which
# judged nothing and read as a fault to whoever was sent the log.
had() {
  git cat-file -e "$1^{commit}" 2> /dev/null || fetched "$1"
}
lay() {
  local sha=$1 at
  had "${sha}"
  at=$(git rev-parse HEAD)
  [[ ${at} == "${sha}" ]] || git checkout -q --detach "${sha}" >> "${L}" 2>&1
  at=$(git rev-parse HEAD)
  [[ ${at} == "${sha}" ]]
}
gate=$(git show refs/remotes/origin/main:./scripts/merge-gate.sh 2>> "${L}") || {
  end no-gate
  exit 1
}
# One step on the target folder named: its words in a file of its own;
# its rc, seconds and end in the log.
step() {
  local name=$1 target=$2 code=0 began=${SECONDS} ended
  shift 2
  CARGO_TARGET_DIR=${target} "$@" > "${out}/${name}.out" 2>&1 9>&- || code=$?
  ended=$(date -u +%T)
  echo "${name}-rc=${code} seconds=$((SECONDS - began)) ended ${ended}" >> "${L}"
  return "${code}"
}
# Checks by name at one commit, built in nix's sandbox on this room, so
# the keeper keeps them as passed there. Where nix-offload ends red and
# its words name no check that failed, as where the address can't hand
# the commit over, nothing is built from the checkout, where no pass
# is kept, and it says so. What failed is asked of nix, its words kept.
built() {
  local sha=$1 log=$2 code=0 drv said failed
  shift 2
  nix-offload there --here --keep-going "${flake}/${sha}" "$@" \
    >> "${log}" 2>&1 9>&- || code=$?
  if ((code != 0)) && ! grep -q 'Cannot build\|test result' "${log}"; then
    echo "nix-offload ended ${code} at ${flake}/${sha} and named no check that failed: ${log##*/} keeps its words. This run is red, and nothing is built from this checkout in its place, where the keeper keeps no pass. If its words say nix can't have the commit, push ${sha} to a branch of its own, never main, of the repository that flake names, then run this again." |
      tee -a "${log}" >> "${L}"
  fi
  if ((code != 0)); then
    failed=$(sed -n "s/^error: Cannot build '\(.*\.drv\)'.*/\1/p" "${log}" | sort -u)
    while read -r drv; do
      [[ -n ${drv} ]] || continue
      echo "failed-log ${drv}" >> "${log}"
      said=$(nix log "${drv}" 2>&1) || echo "failed-log: nix log ended $?" >> "${log}"
      grep -E ' \.\.\. FAILED$|panicked at|error: test failed|targets? failed|^test result: FAILED|^FAIL ' <<< "${said}" |
        cut -c1-300 >> "${log}"
    done <<< "${failed}"
  fi
  return "${code}"
}
beside() {
  local name=$1 code=0 began=${SECONDS} ended
  shift
  "$@" || code=$?
  ended=$(date -u +%FT%TZ)
  echo "${name}-rc=${code} seconds=$((SECONDS - began)) ended ${ended}" >> "${L}"
  return "${code}"
}
# The keeper's record at one commit, brought out unchanged, its time kept.
record() {
  local sha=$1 sum=$2 kept changed
  for kept in /var/lib/nix-offload-passed "${XDG_STATE_HOME:-${HOME}/.local/state}/nix-offload/passed"; do
    if [[ -e ${kept}/${sha} ]]; then
      cp -p "${kept}/${sha}" "${out}/passed-${sha}"
      sha256sum "${out}/passed-${sha}" | cut -d' ' -f1 > "${out}/${sum}"
      changed=$(date -u -r "${kept}/${sha}" +%FT%TZ)
      echo "passed-from ${kept}/${sha}, last changed ${changed}" >> "${L}"
    fi
  done
}
# The Rust files of the head's diff that hold tests: each under tests/,
# each in a tests folder or named tests.rs under src/, and any other
# under src/ that holds a test module of its own. The module's mark
# is looked for letter for letter: until the change after 10 December
# 2026's sixth it was a pattern, which a checkout or an account whose
# settings name another way of reading patterns for git's grep
# matched to no line, so a src file's own tests were passed over.
test_files() {
  local base=$1 sha=$2 f changed
  changed=$(git diff --relative --name-only --diff-filter=d "${base}" "${sha}" -- tests src)
  while read -r f; do
    case ${f} in
      *.rs) ;;
      *) continue ;;
    esac
    case ${f} in
      tests/* | src/tests/* | src/*/tests/* | src/tests.rs | src/*/tests.rs) echo "${f}" ;;
      src/*) ! git grep -q -F '#[cfg(test)]' "${sha}" -- "${f}" || echo "${f}" ;;
      *) ;;
    esac
  done <<< "${changed}"
}
# The lines the head adds to those files that name a file nix's sandbox
# doesn't hold, or run git: the first three. A comment's line reads no
# file and isn't counted, nor is a name that only ends in .git, as an
# address of a repository does.
outside() {
  local base=$1 sha=$2 f files
  files=$(test_files "${base}" "${sha}")
  while read -r f; do
    [[ -n ${f} ]] || continue
    git diff -U0 "${base}" "${sha}" -- "${f}" | grep '^+[^+]' | grep -v '^+[[:space:]]*//' |
      grep -E 'README\.md|AGENTS\.md|RETRIES\.md|scripts/|(^|[^a-z])nix/|flake\.nix|flake\.lock|(^|[^A-Za-z0-9_])\.git|Command::new\("git"\)|CARGO_MANIFEST_DIR' |
      sed "s|^|${f}: |"
  done <<< "${files}" | cut -c1-200 | sed -n '1,3p'
}
# Whether main's gate names the Mac's type-check among the checks a
# merge waits for.
mac_waits() {
  local asks
  asks=$(bash -c "${gate}" merge-gate.sh --asks 2>> "${L}") || return 1
  grep -q 'mycelium-type-checks-for-a-mac$' <<< "${asks}"
}
# Where the gate whose words are given names checks of a larger
# repository's own among those a merge waits for, the ones that read
# the crate's folder, how many of the count given they are is said
# apart from the crate's own. A gate that names none says nothing, and
# neither does one from before a gate was asked for them: its refusal
# of the asking is kept from the log, and one that answers with its
# whole list, as a gate would that reads no word after the first, has
# not said which are which. Nor is anything said of an answer with a
# line that has no check's shape: the words may be a head's own, and
# the log takes none of them it can't read as names.
apart() {
  local words=$1 all=$2 named count
  named=$(bash -c "${words}" merge-gate.sh --asks --around 2> /dev/null) || named=
  count=$(grep -c . <<< "${named}") || count=0
  if ((count > 0 && count < all)) &&
    ! grep -qv '^checks\.x86_64-linux\.[a-z0-9-][a-z0-9-]*$' <<< "${named}"; then
    echo "of those ${all}, $((all - count)) are the crate's own and ${count} the repository's" \
      "around it that read the crate's folder: ${named//$'\n'/ }" >> "${L}"
  fi
}
tp=
hp=
# Started once the lints have passed, beside red-first and the tests:
# the checks a merge waits for at the tip; and at the head, as one
# build so the keeper's record of the head is written by one hand,
# those the head's own gate names where no tip is made and the tests
# in nix's sandbox where the merge gate owes them.
after_lints() {
  local sha=$1 base=$2 asks left owed named its own mains kept
  local -a waits heads=()
  asks=$(bash -c "${gate}" merge-gate.sh --asks) || return 1
  mapfile -t waits <<< "${asks}"
  if [[ ${TIP} != none ]]; then
    had "${TIP}"
    echo "the ${#waits[@]} checks a merge waits for, as main's gate names them, at the tip ${TIP}: ${waits[*]}" >> "${L}"
    apart "${gate}" "${#waits[@]}"
    beside at-tip built "${TIP}" "${out}/at-tip-${TIP:0:8}.log" "${waits[@]}" &
    tp=$!
  else
    # At a head the head's own gate names what its flake holds: main's
    # list may name a check that joined it after the head was cut.
    its=$(git show "${sha}:./scripts/merge-gate.sh" 2>> "${L}") || its=
    own=
    [[ -z ${its} ]] || own=$(bash -s -- --asks <<< "${its}" 2>> "${L}") || own=
    if [[ -n ${own} ]] && ! grep -qv '^checks\.x86_64-linux\.[a-z0-9-][a-z0-9-]*$' <<< "${own}"; then
      mapfile -t waits <<< "${own}"
      mains=$(grep -c . <<< "${asks}")
      echo "no tip is named, so the head's own gate is asked what a merge waits for: ${#waits[@]} checks (main's gate names ${mains})" >> "${L}"
      apart "${its}" "${#waits[@]}"
    else
      echo "no tip is named and the head's own gate did not say its list, so main's is asked of the head" >> "${L}"
    fi
    kept=$(printf '%s\n' "${waits[@]}" | grep -v 'mycelium-passes-clippy$\|mycelium-type-checks-for-a-mac$')
    [[ -z ${kept} ]] || mapfile -t heads <<< "${kept}"
    echo "those but clippy and the Mac's type-check, which cargo runs here, are built at the head: ${heads[*]}" >> "${L}"
  fi
  owed=$(git diff --relative --name-only "${base}" "${sha}" -- src/share src/node/hub.rs tests/hubs.rs tests/realm | sed -n '1,3p')
  named=$(outside "${base}" "${sha}")
  if [[ -n ${owed} ]]; then
    echo "the head changes ${owed//$'\n'/ }, which main's gate holds to the tests in a debug build" >> "${L}"
  else
    echo "the head changes nothing under src/share, src/node/hub.rs, tests/hubs.rs or tests/realm" >> "${L}"
  fi
  if [[ -n ${named} ]]; then
    echo "the head adds test lines that name a file nix's sandbox does not hold, or run git:" >> "${L}"
    echo "${named}" >> "${L}"
  else
    echo "the head adds no test line that names a file nix's sandbox does not hold or runs git (a comment's line not counted)" >> "${L}"
  fi
  if [[ -n ${owed} || -n ${named} ]]; then
    left=$(bash -c "${gate}" merge-gate.sh --asks --after | grep 'mycelium-tests-pass-in-dev$') || return 1
    echo "so ${left} is built at the head" >> "${L}"
    heads+=("${left}")
  else
    echo "so the tests in nix's sandbox are not owed at the head and are not run" >> "${L}"
  fi
  if ((${#heads[@]})); then
    beside at-head built "${sha}" "${out}/at-head-${sha:0:8}.log" "${heads[@]}" &
    hp=$!
  fi
}
# Why the Mac's type-check wasn't run, said as no red.
mac_not_run() {
  echo "MAC NOT RUN: $1, so $2 is NOT type-checked for a Mac on Linux and the run goes on without it; no red by it." >> "${L}"
}
# What lands type-checked for a Mac, on a kept folder of its own: the
# made tip's tree where a tip is named, laid whole beside the checkout,
# and the head where none is. Run beside the others alone, so what it
# exports and where it stands stay its own.
mac() {
  local code=0 path host each name sys=${out}/mac src=${crate_at} laid=${K}/mac-src
  local shell_of=. what="the head"
  if [[ ${TIP} != none ]] && mac_waits; then
    echo "mac: a tip is named and main's gate names checks.x86_64-linux.mycelium-type-checks-for-a-mac among those built at it, so the tip ${TIP:0:12} is type-checked for a Mac on Linux by that check and this step is not run; its rc is the tip's checks' rc" >> "${L}"
    return 0
  fi
  if [[ ${TIP} != none ]]; then
    src=${laid}${crate:+/${crate}}
    shell_of=path:${laid}
    what="the tip ${TIP:0:12} (the head as it lands on main)"
    had "${TIP}"
    rm -rf "${laid}"
    mkdir -p "${laid}"
    # Each file is dated as it is laid, so cargo reads every one of the
    # tip's own as changed and none as built by an earlier run. The
    # tree is laid whole, asked from the checkout's top: from a folder
    # below it git would lay that folder alone, with no flake to name
    # a shell by.
    git -C "${work}" archive "${TIP}" 2>> "${L}" | tar -xm -C "${laid}" 2>> "${L}" ||
      rm -f "${src}/Cargo.toml"
    if [[ ! -f ${src}/Cargo.toml ]]; then
      mac_not_run "the tip's tree could not be laid beside the checkout" "${what}"
      return 0
    fi
  fi
  cd "${src}" || return 1
  path=$(nix eval --raw --inputs-from "${shell_of}" nixpkgs#legacyPackages.aarch64-darwin.rustc.unwrapped.outPath 2>> "${L}") || path=
  if [[ -n ${path} && ! -d ${path}/lib/rustlib/aarch64-apple-darwin/lib ]]; then
    nix-store --realise "${path}" > "${out}/mac-fetch.out" 2>&1 ||
      nix copy --from https://cache.nixos.org "${path}" >> "${out}/mac-fetch.out" 2>&1
  fi
  if [[ -z ${path} || ! -d ${path}/lib/rustlib/aarch64-apple-darwin/lib ]]; then
    mac_not_run "the cache lacks the Mac's rustc path (${path:-none named by the nixpkgs it locks})" "${what}"
    return 0
  fi
  host=$(nix develop "${shell_of}${shell:+#${shell}}" -c rustc --print sysroot 2>> "${L}") || host=
  if [[ -z ${host} || ! -d ${host}/lib/rustlib ]]; then
    mac_not_run "the dev shell's own rustc did not say where its library is (${host:-nothing said})" "${what}"
    return 0
  fi
  rm -rf "${sys}"
  mkdir -p "${sys}/root/lib/rustlib" "${sys}/no-sdk"
  ln -s "${path}/lib/rustlib/aarch64-apple-darwin" "${sys}/root/lib/rustlib/aarch64-apple-darwin"
  for each in "${host}"/lib/rustlib/*; do
    name=${each##*/}
    [[ -e ${sys}/root/lib/rustlib/${name} ]] || ln -s "${each}" "${sys}/root/lib/rustlib/${name}"
  done
  cat > "${sys}/check.sh" << 'EOS'
#!/usr/bin/env bash
export RUSTFLAGS="${RUSTFLAGS:-} --sysroot ${MAC_SYSROOT}"
exec cargo check --locked --keep-going --target aarch64-apple-darwin --all-targets
EOS
  cat > "${sys}/no-cc" << 'EOS'
#!/usr/bin/env bash
out=
while (($#)); do
  case $1 in
    -o)
      out=$2
      shift
      ;;
    -o*) out=${1#-o} ;;
    *) ;;
  esac
  shift
done
[[ -z ${out} ]] || : > "${out}"
exit 0
EOS
  cat > "${sys}/no-ar" << 'EOS'
#!/usr/bin/env bash
[[ $# -lt 2 ]] || : > "$2"
exit 0
EOS
  chmod +x "${sys}/no-cc" "${sys}/no-ar"
  export MAC_SYSROOT=${sys}/root SDKROOT=${sys}/no-sdk
  export CC_aarch64_apple_darwin=${sys}/no-cc AR_aarch64_apple_darwin=${sys}/no-ar
  step mac "${K}/mac" nix develop "${shell_of}${shell:+#${shell}}" -c bash "${sys}/check.sh" ||
    code=$?
  if ((code == 0)); then
    echo "mac: ${what} is type-checked for a Mac on Linux: the library, the command, the tests and the benches for aarch64-apple-darwin; nothing linked, no test run" >> "${L}"
  else
    echo "MAC IS RED: ${what} does not type-check for a Mac (aarch64-apple-darwin); what it says first:" >> "${L}"
    grep -E '^error|^ +--> ' "${out}/mac.out" | cut -c1-200 | sed -n '1,12p' >> "${L}"
  fi
  return "${code}"
}
# Where cargo's tests run: the head, in the checkout, until a tip is
# laid. And where they are built: under the run's target folders,
# until a tip's checkout names folders of its own.
tests_at=${crate_at}
tests_keep=${K}
# The checkout kept for the tip, moved to it: it reads the run's
# checkout for what git holds, since one kept from an earlier run may
# have been made of a checkout that is gone; each file that differs
# is written and whatever else lies there, ignored or not, removed.
# A folder that is no checkout of its own, as one inside the run's
# when the target folders lie there, is never moved: git asked there
# would move the run's own. Nor is one whose `.git` is a link, or a
# file naming another repository's: git asked there would move that.
tip_moved() {
  local at=$1 objects=$2 top
  top=$(git -C "${at}" rev-parse --show-toplevel 2> /dev/null) || return 1
  [[ ${top} == "${at}" ]] || return 1
  [[ -d ${at}/.git && ! -L ${at}/.git ]] || return 1
  printf '%s\n' "${objects}" > "${at}/.git/objects/info/alternates" || return 1
  git -C "${at}" checkout -q -f --detach "${TIP}" || return 1
  git -C "${at}" clean -q -f -f -d -x
}
# Where the tip's checkout is kept, named for the run's own, and the
# file a run with a tip holds the run's own checkout by, in that
# checkout's git folder, opened here as descriptor 9 and never
# emptied: it stays open for as long as this shell or one of its own
# runs, and each program a step starts is handed it closed. A link
# of that name is not opened: the run would hold what it names. Nor
# is a pipe: its open waits for a reader that never comes.
tip_at=
unheld=
hold_tip() {
  local named held
  unheld="sha256sum gave no name for the tip's checkout"
  named=$(printf '%s' "${work}" | sha256sum) || return 1
  unheld="the targets' folder ${K} can't be entered, where the tip's checkout is kept"
  tip_at=$(cd "${K}" && pwd -P)/tip-${named:0:12} || return 1
  unheld="git names no git folder for ${work}, where the file it is held by lies"
  held=$(git -C "${work}" rev-parse --absolute-git-dir 2>> "${L}") || return 1
  held+=/writers-gate.held
  unheld="${held}, which a run with a tip holds this checkout by, is a link"
  [[ ! -L ${held} ]] || return 1
  unheld="${held}, which a run with a tip holds this checkout by, is a pipe"
  [[ ! -p ${held} ]] || return 1
  unheld="${held}, which a run with a tip holds this checkout by, can't be opened"
  { exec 9>> "${held}"; } 2>> "${L}"
}
# The tip laid for the tests, in the checkout kept for it or, where
# that can't be moved to it, in one made anew. The run holds its own
# checkout by then, and so the tip's, which no other checkout names.
lay_tip() {
  local at=${tip_at} objects left stands
  objects=$(git rev-parse --path-format=absolute --git-path objects 2>> "${L}") || return 1
  if ! tip_moved "${at}" "${objects}" >> "${L}" 2>&1; then
    rm -rf "${at}" >> "${L}" 2>&1
    git clone -q --shared --no-checkout "${work}" "${at}" >> "${L}" 2>&1 || return 1
    tip_moved "${at}" "${objects}" >> "${L}" 2>&1 || return 1
  fi
  stands=$(git -C "${at}" rev-parse HEAD 2>> "${L}") || return 1
  [[ ${stands} == "${TIP}" ]] || return 1
  left=$(git -C "${at}" status --short 2>> "${L}" | grep -c .)
  echo "the tip's checkout ${at} holds ${left} files changed or untracked as the tests begin" >> "${L}"
  tests_at=${at}${crate:+/${crate}}
  tests_keep=${at}.built
}
# A step of the tests, run where the tests run.
tests() {
  cd "${tests_at}" || return 1
  "$@"
}
# One half of the tests, built and then run.
half() {
  local name=$1 target=$2 code=0
  shift 2
  step "${name}-build" "${target}" "${dev[@]}" -c cargo test --locked --no-run "$@" || code=1
  step "${name}" "${target}" "${dev[@]}" -c cargo test --locked --no-fail-fast "$@" || code=1
  return "${code}"
}
rest() {
  local code=0
  half rest "${tests_keep}/rest" --bins --test '*' || code=1
  step doc "${tests_keep}/rest" "${dev[@]}" -c cargo test --locked --no-fail-fast --doc || code=1
  return "${code}"
}
# A run with a tip holds its own checkout before it lays anything:
# one that finds it held lays nothing and runs no step. What stopped
# the hold is said as it was: until the change after 10 December
# 2026's fifth every way of it was said as the file's.
if [[ ${TIP} != none ]]; then
  hold_tip || {
    echo "TIP NOT LAID: the tip ${TIP:0:12} was not laid, since ${unheld}:" \
      "nothing is laid and no step run" >> "${L}"
    end no-tip
    exit 1
  }
  flock -n 9 2>> "${L}" || {
    echo "this checkout ${work} is held by another run with a tip, whose head this one" \
      "would lay from under its steps, or this room has no flock to hold it with: nothing" \
      "is laid and no step is run; lay this run again" >> "${L}"
    end no-tip
    exit 1
  }
fi
lay "${H}" || {
  end no-commit
  exit 1
}
base=$(git merge-base refs/remotes/origin/main HEAD) || {
  end no-base
  exit 1
}
echo "head ${H} base ${base} tip ${TIP} targets under ${K}" >> "${L}"
# The head's age as this run began, by its last commit's own date: a
# date a writer set by hand, or a clock that is wrong, says what it
# says, and a date git can't read says nothing. A date after the
# run began is said and gives no `head-age`, which a count would
# take for an age. A signature is not asked for: an account that
# shows them would have git say one before the date.
if made=$(git log -1 --no-show-signature --format=%ct "${H}" 2>> "${L}") &&
  [[ ${made} =~ ^[0-9]+$ ]]; then
  aged=$((began_at - made))
  dated=$(TZ=UTC0 git log -1 --no-show-signature --date=format-local:%FT%TZ --format=%cd "${H}" \
    2>> "${L}")
  if ((aged < 0)); then
    echo "the head's last commit is dated ${dated}, $((-aged)) seconds after this run began:" \
      "its date or this machine's clock is wrong" >> "${L}"
    aged=
  else
    echo "the head's last commit is dated ${dated}, ${aged} seconds before this run began" >> "${L}"
  fi
fi
# A tip is the head as it lands, so it holds the head: the tests run
# at any other would say nothing of this head, and its checks are
# another head's.
if [[ ${TIP} != none ]]; then
  had "${TIP}" || {
    echo "the tip ${TIP} can't be had from ${named}, so nothing is run at it" >> "${L}"
    end no-tip
    exit 1
  }
  git merge-base --is-ancestor "${H}" "${TIP}" 2>> "${L}" || {
    echo "TIP IS RED: the tip ${TIP:0:12} doesn't hold the head ${H:0:12}, so nothing run" \
      "at it would say anything of the head: name the tip made of this head" >> "${L}"
    end 1
    exit 1
  }
fi
# What an earlier run left in the checkout is there for this one.
left_there=$(git status --short)
left_count=$(grep -c . <<< "${left_there}")
{
  echo "the checkout holds ${left_count} files changed or untracked as the run begins"
  cut -c1-120 <<< "${left_there}" | sed -n '1,5p'
  git log -1 --format='signed %G? %ae' HEAD
} >> "${L}" 2>&1
# The quick lints come first and one after another: where one is red
# nothing else is run, so a lint's fault is never said after the tests.
lint=0
step fmt "${K}/lint" "${dev[@]}" -c cargo fmt --check || lint=1
step counts "${K}/lint" bash nix/counts.sh || lint=1
step tree "${K}/lint" bash nix/tree.sh || lint=1
step rumdl "${K}/lint" "${dev[@]}" -c rumdl check . || lint=1
if ((lint)); then
  echo "a quick lint is red, so clippy, red-first, the Mac's type-check, the tests and the checks in nix were not run" >> "${L}"
  end 1
  exit 1
fi
bad=0
if [[ ${TIP} != none ]]; then
  lay_tip || {
    echo "TIP NOT LAID: the tip ${TIP:0:12} could not be laid in a checkout of its own under" \
      "${K}, so no test was run at what lands: the quick lints ran, nothing after" >> "${L}"
    end no-tip
    exit 1
  }
  echo "the tests run at the tip ${TIP}, the head as it lands on main: the library's, the" \
    "command's with every file under tests/, the doc tests and the count of programs" >> "${L}"
  held_main=$(git merge-base "${TIP}" refs/remotes/origin/main 2>> "${L}") || held_main=unread
  behind=$(git rev-list --count "${held_main}..refs/remotes/origin/main" 2>> "${L}") ||
    behind=unread
  echo "the tip holds main as far as ${held_main:0:12}, ${behind} behind main as fetched: what" \
    "main gained after that is not run against the head" >> "${L}"
else
  echo "no tip is named, so the tests run at the head ${H:0:12}: what main gained since" \
    "${base:0:12} is not run against it, and a run with no tip lands nothing" >> "${L}"
fi
after_lints "${H}" "${base}" || bad=1
step clippy "${K}/lint" "${dev[@]}" -c cargo clippy --all-targets -- -D warnings &
cp=$!
step red-first "${K}/rf" "${dev[@]}" -c bash scripts/red-first.sh "${base}" "${H}" &
rp=$!
mac &
mp=$!
tests half lib "${tests_keep}/lib" --lib &
lp=$!
tests rest &
op=$!
# Clippy ends first of these and its line stands in the log before the
# tests' lines; the rest run on, so one run says the lint and the tests.
wait "${cp}" || {
  bad=1
  echo "CLIPPY IS RED: mend the lint first; the tests' lines follow" >> "${L}"
}
wait "${rp}" || bad=1
wait "${mp}" || bad=1
wait "${lp}" || bad=1
wait "${op}" || bad=1
# Red-first's word of why a head that says it reverts wasn't read as
# one that only takes main back comes before its last line, and is
# kept here with it: the log is what a writer and a reader are sent.
# It is the line that opens with red-first's own words, whatever a
# shell's hook said of them before it. So are the lines that say a
# name the plain reading alone has, which red-first doesn't judge,
# and a file its reader lost its place in, the first forty of each:
# until the change after 10 December 2026's fifth nothing said a
# test hidden from red-first, and here they are what a writer and a
# reader weigh before a land.
{
  grep -m 1 "^red-first: HEAD isn't read as one that only takes main back" "${out}/red-first.out" |
    cut -c1-400
  grep ' is named by the plain reading alone$' "${out}/red-first.out" |
    cut -c1-300 | sed -n '1,40p'
  grep '^red-first: .* is read here with no place kept in it' "${out}/red-first.out" |
    cut -c1-300 | sed -n '1,40p'
  grep -v '^warning\|Compiling\|Finished\|Running\|^$' "${out}/red-first.out" |
    tail -n 1 | cut -c1-300
  grep -hE ' \.\.\. FAILED$|panicked at' "${out}/lib.out" "${out}/rest.out" "${out}/doc.out" |
    cut -c1-300 | sed -n '1,40p'
} >> "${L}"
# A case red-first says only changed file is asked of no run by it:
# its own words are the same, and what stands over them where it
# arrives isn't read there, as a module the build leaves out or a
# file no `mod` names. So each is looked for where the tests ran: a
# line of cargo's that says a test of that name passed. One that no
# line says so is a red, the first forty named, and so is one cargo
# ignored there, named apart: both of red-first's readings can miss
# an `#[ignore]` laid over a case as it moves, and a case that ran
# nowhere is one that stopped running, whatever was read. Until the
# change after the one that said a case moved, an ignored case was
# taken as one that ran, on the word that its kept words would have
# it so, which nothing looked at. So a case that is ignored as it
# stands moves in no head this passes: the tree held none on 11
# December 2026. A test of the same name in
# another module stands in for it; and a case built for another
# system alone is said by no line here, so a head that moves one is
# a red. Until the change after the one of 11 December 2026 that
# read a test under a comment's line, red-first said no case moved.
moved_said='^moved, the same words in another file: '
moved_count=$(grep -c "${moved_said}" "${out}/red-first.out" 2>> "${L}")
[[ ${moved_count} =~ ^[0-9]+$ ]] || moved_count=0
if ((moved_count > 0)); then
  moved_unrun=$(awk -v first="${out}/red-first.out" -v said="${moved_said}" '
    FILENAME == first {
      if (sub(said, "")) want[$0] = 1
      next
    }
    /^test / && / \.\.\. ok$/ {
      name = $2
      sub(/^.*::/, "", name)
      delete want[name]
      next
    }
    /^test / && / \.\.\. ignored(, .*)?$/ {
      name = $2
      sub(/^.*::/, "", name)
      quiet[name] = 1
    }
    END { for (name in want) print ((name in quiet) ? "I" : "U") "\t" name }
  ' "${out}/red-first.out" "${out}/lib.out" "${out}/rest.out" | sort)
  moved_quiet=$(awk -F '\t' '$1 == "I" { print $2 }' <<< "${moved_unrun}")
  moved_unrun=$(awk -F '\t' '$1 == "U" { print $2 }' <<< "${moved_unrun}")
  if [[ -n ${moved_unrun} ]]; then
    unrun_count=$(grep -c . <<< "${moved_unrun}")
    unrun_named=$(sed -n '1,40p' <<< "${moved_unrun}")
    echo "MOVED IS RED: ${unrun_count} of the ${moved_count} cases that only changed file," \
      "by red-first's word, passed in no test program where the tests ran:" \
      "${unrun_named//$'\n'/ }" >> "${L}"
    bad=1
  fi
  if [[ -n ${moved_quiet} ]]; then
    quiet_count=$(grep -c . <<< "${moved_quiet}")
    quiet_named=$(sed -n '1,40p' <<< "${moved_quiet}")
    echo "MOVED IS RED: ${quiet_count} of the ${moved_count} cases that only changed file," \
      "by red-first's word, were ignored where the tests ran and passed nowhere:" \
      "${quiet_named//$'\n'/ }" >> "${L}"
    bad=1
  fi
  if [[ -z ${moved_unrun}${moved_quiet} ]]; then
    echo "moved: ${moved_count} cases only changed file, by red-first's word, and a test of" \
      "each name passed where the tests ran" >> "${L}"
  fi
fi
# The last step: every test program cargo lists said a result. Cargo
# lists the library, the command and each file under tests/, asked
# where the tests ran, since the tip may hold a program the head
# doesn't; the doc tests are one more.
kinds=$(tests "${dev[@]}" -c cargo metadata --no-deps --format-version 1 2>> "${L}" 9>&-)
listed=$(grep -o '"kind":\["\(lib\|bin\|test\)"\]' <<< "${kinds}" | grep -c .)
listed=$((listed + 1))
said=$(cat "${out}/lib.out" "${out}/rest.out" "${out}/doc.out" | grep -c '^test result:')
awk -v said="${said}" -v listed="${listed}" '/^test result:/ { p += $4; f += $6 }
  END { printf "tests: programs %d of %d listed, passed %d, failed %d\n", said, listed, p, f }' \
  "${out}/lib.out" "${out}/rest.out" "${out}/doc.out" >> "${L}"
if [[ ${said} != "${listed}" ]]; then
  echo "COUNT IS RED: ${said} test programs said a result and cargo lists ${listed}" >> "${L}"
  bad=1
fi
[[ -z ${tp} ]] || wait "${tp}" || bad=1
[[ -z ${hp} ]] || wait "${hp}" || bad=1
if [[ -n ${tp} ]]; then
  cannot=$(grep -c 'Cannot build' "${out}/at-tip-${TIP:0:8}.log")
  echo "at the tip: Cannot build said ${cannot} times" >> "${L}"
  record "${TIP}" passed-sum
fi
if [[ -n ${hp} ]]; then
  cannot=$(grep -c 'Cannot build' "${out}/at-head-${H:0:8}.log")
  echo "at the head: Cannot build said ${cannot} times" >> "${L}"
  record "${H}" passed-head-sum
fi
end "${bad}"
[[ ${bad} == 0 ]]
