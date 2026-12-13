#!/usr/bin/env bash
# A writer's own run of a head before it merges, on a machine lent for
# builds: the address its commits bear, red-first over what it adds
# and cargo's tests, so a red among them is the writer's to find and
# not main's.
#
#   writers-gate.sh HEAD
#
# HEAD is the head's whole sha. Run main's own copy, in a checkout kept
# for runs, so the steps and their order are main's and what main has
# learned since the head was cut is asked of it. What a step runs of the
# tree is the head's own, `scripts/red-first.sh` among it:
#
#   git fetch -q --no-tags origin +refs/heads/main:refs/remotes/origin/main &&
#     run=$(git show refs/remotes/origin/main:mycelium/scripts/writers-gate.sh) &&
#     bash -c "${run}" writers-gate.sh HEAD
#
# It lays HEAD in the checkout it stands in, detached, so it refuses a
# checkout standing on a branch at any other commit: that one is
# somebody's work. WRITERS_GATE_FROM names where it fetches from, a
# remote or an address, `origin` unless set. What it says is laid under
# the folder WRITERS_GATE_OUT names, or one under TMPDIR named for the
# head: the log, `gate-HEAD8.log`, with each step's rc, seconds and end
# in the order the steps ended; each step's words in a file of its own;
# and `rc`, with `rc.txt` saying the same. It ends 0 where every step
# did, 1 where one didn't, where main couldn't be fetched, where the
# head or its base couldn't be read, or where the head's address is red,
# 2 where it was asked for nothing it could run, where it can't name its
# own text, as a run read from stdin can't, or where git's list of its
# own names is empty or holds a line that is no name of git's.
#
# THE STEPS. First what the head's `scripts/red-first.sh --pins` reads
# ahead of any build, where its copy has the word: a no ends the run,
# nothing built, in a line that opens `AHEAD IS RED`. Then, beside one
# another, each on a target folder of its own under CARGO_TARGET_DIR
# and each at the head, in the checkout:
# `scripts/red-first.sh` over what the head adds; the library's own
# tests; and the command's tests with every file under tests/ and the
# doc tests after them. Its last step counts the test programs that
# said a result against the ones cargo lists, so a program dropped is
# a red. A step of tests whose words stop for ten minutes is ended,
# its process group with it, and is red by a line that opens `SILENT
# IS RED`; WRITERS_GATE_QUIET names a shorter bound, in seconds. A half
# whose build ended well and said no line of the crate compiled built
# nothing of this tree, and is red by a line that opens `STALE IS RED`.
#
# THE ADDRESS, WHAT IT LEAVES and WHAT IT CAN'T SEE: its row in
# scripts/README.md.
set -uo pipefail
# What git reads from the shell that asked this in place of the folder
# it is asked in, or of the settings its files hold, is taken from it:
# with GIT_DIR or one of its kin set, each asking of git here would be
# answered for another repository, and a setting handed as to a hook's
# child could name a folder of hooks, whose programs would run at each
# laying of a checkout here. (Git reads no work tree from a handed
# setting.) Git itself lists the names that are one repository's own, so
# a name it learns later is set aside as well: a list kept here by hand
# alone would let through a shell's grafts, its shallow file, its
# replaced objects and the settings it hands. GIT_NAMESPACE is not on
# git's list and turns what an address that is a folder answers, so it
# goes with them, and objects are read as they are, none replaced. Six
# names are said by hand and go with them too, whatever git lists, and a
# line of its list that is no name of git's ends the run: nothing is
# unset on such a word. The settings file an account signs in by,
# GIT_CONFIG_GLOBAL, is left: it is the account's own, and a machine's
# sessions fetch by it.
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
  echo "usage: writers-gate.sh HEAD, a whole sha" >&2
  exit 2
}
(($# == 1)) || usage "it takes a head and nothing else"
H=$1
[[ ${H} =~ ^[0-9a-f]{40}$ ]] || usage "${H} isn't a whole sha"
work=$(git rev-parse --show-toplevel 2> /dev/null) || usage "it's run inside a checkout"
# The crate's folder, said from the checkout's top with no slash at
# either end: nothing while the crate is the whole repository, and the
# one word here that changes when it lies under a folder of a larger
# one. The run works from that folder, so each path below is said from it.
crate=mycelium
crate_at=${work}${crate:+/${crate}}
# The dev shell each step runs in, as the flake at the top of the
# checkout it stands in names it: nothing where it is the flake's own,
# and a step then names no flake; where it isn't, a step names the
# flake found from where it stands, with the shell's name.
shell=mycelium
dev=(nix develop)
[[ -z ${shell} ]] || dev+=(".#${shell}")
# Which text this run is, as git names a file's content, read before
# the run moves from the folder it was asked in. The steps and their
# order are main's only where main's copy ran, so whatever takes the
# run as a pass holds this name against main's. Asked as a string,
# the text is the file less the last newline, which a shell drops as
# it reads one, so it is put back; asked as a file, the file is read.
# Read from stdin the run has neither, and a run that can't name its
# text is taken as nobody's pass, so it is refused before a step runs.
if [[ -n ${BASH_EXECUTION_STRING:-} ]]; then
  program=$(printf '%s\n' "${BASH_EXECUTION_STRING}" | git hash-object --stdin 2> /dev/null) ||
    program=
else
  program=$(git hash-object --no-filters -- "${BASH_SOURCE[0]:-}" 2> /dev/null) || program=
fi
[[ -n ${program} ]] ||
  usage "this run can't read which copy of the gate it is, as one read from stdin can't, and a run that names no copy is taken as no pass; ask main's as a string: \`bash -c \"\$(git show refs/remotes/origin/main:${crate:+${crate}/}scripts/writers-gate.sh)\" writers-gate.sh ${H}\`"
from=${WRITERS_GATE_FROM:-origin}
out=${WRITERS_GATE_OUT:-${TMPDIR:-/tmp}/writers-gate-${H:0:8}}
mkdir -p "${out}" || usage "${out} can't be made"
out=$(cd "${out}" && pwd) || usage "${out} can't be read"
L=${out}/gate-${H:0:8}.log
# When and where this run began: a head's wait is counted nowhere else.
began_at=$(date -u +%s)
here=$(uname -n 2> /dev/null) || here=${HOSTNAME}
aged=
{
  date -u +%FT%TZ
  echo "${here}"
  nproc
  uptime
} > "${L}" 2>&1
# What the shell that asked this names for the run's steps is said where
# it names anything: where main is fetched from, where that isn't
# origin, and the program red-first runs as cargo, where the name isn't
# empty, which red-first reads as none: a head read against another
# place's main, or tested by another program, shows nowhere else.
# An address is said without whoever it names before its host, who
# may be a key: a log is carried to other machines. `apart` reads one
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
# What git itself says as it is asked of an address, or for a fetch,
# reaches the log without what is left out above, the longest first so
# that none hides a part of another, with an address that isn't said
# named as one wherever git says it whole, and without whoever stands
# before a host in any `scheme://`: git leaves out an address's key only
# as far as its first `@`, so the tail of a key that holds one would
# stand in the log, and a shell that has git trace its askings would lay
# a handed address there whole. Git's words are kept in a file beside
# the log until they are read, and not in a pipe, which a program git
# left running could hold open without end. The sieve reads bytes, not
# letters, so a word of git's that is no text in this shell's tongue is
# sieved all the same, and one a sed can't read is left out with a line
# that says so: nothing git says ends a run.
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
# them, so a main fetched from another repository by such a setting
# shows here. Where git can't say it, the line says that, and not
# that main was fetched from nothing.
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
# shell that held one where this was asked, a machine's or a writer's,
# would have had the head read against a line of its own naming,
# with nothing in the log to show it.
if [[ -n ${RED_FIRST_MAIN+set} ]]; then
  echo "RED_FIRST_MAIN was set where this was asked, to «${RED_FIRST_MAIN:0:200}», and is" \
    "unset here: red-first reads main as fetched" >> "${L}"
  unset RED_FIRST_MAIN
fi
# A folder used before says nothing of that run while this one runs.
rm -f "${out}/rc" "${out}/rc.txt" "${out}"/fetch-*.words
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
# Three target folders under the one named, since two cargos on one
# folder wait on each other's lock. Each is kept from run to run;
# red-first keeps main's build in a place of its own under the one it
# is handed, held by a lock, so a run beside this one takes the next.
K=${CARGO_TARGET_DIR:-${out}/target}/gate
mkdir -p "${K}"
# The dev shell's cargo is cargo itself here: a lent machine runs this.
# And cargo says each line of a build plain, hushed by no shell's word.
export WORK_RUNS_ELSEWHERE=1 CARGO_TERM_QUIET=false CARGO_TERM_COLOR=never
# What git says of a fetch is sieved as above. A tidying that git
# leaves running after one says what it says to a file that is gone
# by then, so it lays no line in the log past the run's end.
fetched() {
  local code=0
  git fetch -q --no-tags "${from}" "$@" \
    > "${out}/fetch-$$.words" 2>&1 || code=$?
  sieved
  return "${code}"
}
# A main that can't be fetched is read by nothing: a run that went
# on with whatever main the checkout last held would have red-first
# read the head against that.
fetched +refs/heads/main:refs/remotes/origin/main || {
  echo "main can't be fetched from ${named}, so nothing here says what main holds" >> "${L}"
  end no-main
  exit 1
}
# A commit the checkout holds, fetched by its sha where it doesn't.
# Git's word that it isn't there yet is kept from the log: `fatal:
# Not a valid object name`, once for each asking, judges nothing and
# reads as a fault to whoever is sent the log.
had() {
  git cat-file -e "$1^{commit}" 2> /dev/null || fetched "$1"
}
lay() {
  local sha=$1 at
  had "${sha}" || return 1
  at=$(git rev-parse HEAD)
  [[ ${at} == "${sha}" ]] || git checkout -q --detach "${sha}" >> "${L}" 2>&1
  at=$(git rev-parse HEAD)
  [[ ${at} == "${sha}" ]]
}
# One step on the target folder named: its words in a file of its own;
# its rc, seconds and end in the log.
step() {
  local name=$1 target=$2 code=0 began=${SECONDS} ended
  shift 2
  CARGO_TARGET_DIR=${target} "$@" > "${out}/${name}.out" 2>&1 || code=$?
  ended=$(date -u +%T)
  echo "${name}-rc=${code} seconds=$((SECONDS - began)) ended ${ended}" >> "${L}"
  return "${code}"
}
# Each thread of each program in the group named, as it stands: the
# program's number, the thread's name, its state and what the kernel
# says it waits in, `0` where it waits in nothing. A machine with no
# /proc, as a Mac, has that said in their place.
threads() {
  local stat held task state
  [[ -d /proc/self/task ]] || {
    echo "this machine has no /proc, so no thread's state was read"
    return 0
  }
  for stat in /proc/[0-9]*/stat; do
    held=$(< "${stat}") || continue
    read -r _ _ held _ <<< "${held##*) }"
    [[ ${held} == "$1" ]] || continue
    for task in "${stat%/stat}"/task/*; do
      state=$(sed -n 's/^State:[[:space:]]*//p' "${task}/status") || continue
      echo "${stat:6:-5} $(< "${task}/comm") ${state} $(< "${task}/wchan")"
    done
  done
}
# The watch of one step of tests: once the step's words have not
# grown for the bound, it keeps what each thread of the step's group
# waits in beside those words, and ends the group.
watch() {
  local name=$1 group=$2 size=-1 now since=${SECONDS}
  while sleep "$((quiet < 60 ? 1 : 15))"; do
    now=$(wc -c < "${out}/${name}.out")
    if [[ ${now} != "${size}" ]]; then
      size=${now} since=${SECONDS}
      continue
    fi
    ((SECONDS - since >= quiet)) || continue
    echo "$((SECONDS - since))" > "${out}/${name}.silent"
    threads "${group}" > "${out}/${name}.threads" 2> /dev/null
    kill -TERM -- "-${group}" 2> /dev/null
    sleep 2
    kill -KILL -- "-${group}" 2> /dev/null
    return 0
  done
}
# One step of tests, watched, in a group of its own. A test asleep
# for good says nothing and would hold the machine until its log was
# read, so a step whose words stop for the bound is ended with its
# group and is red, its log naming each test cargo said ran long that
# never ended. A process a test started in a group of its own stays.
tests() {
  local name=$1 target=$2 code=0 began=${SECONDS} ended run eye slow
  shift 2
  rm -f "${out}/${name}.silent" "${out}/${name}.threads"
  set -m
  CARGO_TARGET_DIR=${target} "$@" > "${out}/${name}.out" 2>&1 < /dev/null &
  run=$!
  watch "${name}" "${run}" > /dev/null 2>&1 &
  eye=$!
  set +m
  wait "${run}" 2> /dev/null || code=$?
  if [[ -e ${out}/${name}.silent ]]; then
    wait "${eye}"
    code=1
    slow=$(awk '
      /^test .* has been running for over 60 seconds$/ { slow[$2] = 1 }
      /^test .* \.\.\. / { delete slow[$2] }
      END { for (name in slow) print name }
    ' "${out}/${name}.out" | sort | paste -sd ' ' -)
    echo "SILENT IS RED: the step ${name} said nothing for $(< "${out}/${name}.silent") seconds," \
      "so it and its process group were ended and the run is red. A process a test started in" \
      "a group of its own was not ended and stays on ${here}. Tests cargo said had run for" \
      "over 60 seconds and never said ended: ${slow:-none}. What each thread of the step" \
      "waited in as it stood is kept in ${out}/${name}.threads. A test named here that hangs" \
      "when it is run alone at main is main's fault and not this head's: say it, with that" \
      "file, to whoever keeps main's merge rules, and ask this run again." >> "${L}"
  else
    kill -- "-${eye}" 2> /dev/null
    wait "${eye}" 2> /dev/null
  fi
  ended=$(date -u +%T)
  echo "${name}-rc=${code} seconds=$((SECONDS - began)) ended ${ended}" >> "${L}"
  return "${code}"
}
# One half of the tests, built and then run. A build that ended well
# and said no line of the crate compiled ran tests it never built.
half() {
  local name=$1 target=$2 code=0
  shift 2
  step "${name}-build" "${target}" "${dev[@]}" -c cargo test --locked --no-run "$@" || code=1
  if ((!code)) && ! grep -q '^ *Compiling mycelium v' "${out}/${name}-build.out"; then
    echo "STALE IS RED: the step ${name}-build ended well and cargo said no line «Compiling" \
      "mycelium v» in it, so this run built nothing of this tree: the test programs under" \
      "${target} are from an earlier build, of this tree or of another, which cargo holds fresh" \
      "while no file here is newer than they are, so what the tests of this half say may be" \
      "another tree's, and the run is red. Lay the tree again in a fresh clone cut once the lock" \
      "on that folder is held, or name by CARGO_TARGET_DIR a folder no other run builds in, and" \
      "ask this run again." >> "${L}"
    code=1
  fi
  tests "${name}" "${target}" "${dev[@]}" -c cargo test --locked --no-fail-fast "$@" || code=1
  return "${code}"
}
rest() {
  local code=0
  half rest "${K}/rest" --bins --test '*' || code=1
  tests doc "${K}/rest" "${dev[@]}" -c cargo test --locked --no-fail-fast --doc || code=1
  return "${code}"
}
lay "${H}" || {
  echo "the head ${H} can't be had from ${named}, or can't be laid in this checkout, so" \
    "nothing is run" >> "${L}"
  end no-commit
  exit 1
}
base=$(git merge-base refs/remotes/origin/main HEAD) || {
  end no-base
  exit 1
}
# Whatever takes this run as a pass reads the head and the base from this
# line, so its words stay, `tip none` among them: no run names a tip.
echo "head ${H} base ${base} tip none targets under ${K}" >> "${L}"
echo "program ${program}" >> "${L}"
# The bound a shell names is taken where it is shorter, never longer.
quiet=600
if [[ ${WRITERS_GATE_QUIET-} =~ ^[1-9][0-9]{0,2}$ ]] && ((WRITERS_GATE_QUIET < quiet)); then
  quiet=${WRITERS_GATE_QUIET}
fi
echo "a step of tests that says nothing for ${quiet} seconds is ended and is red" >> "${L}"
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
# The one address the head's commits bear is main's own, or nothing
# is run: main's host merges a head's commits as they are written,
# and nothing after this run reads them. Main's own stands in most
# of the author's and committer's fields of the last 200 commits
# under origin's main that are not merges, read each run and written
# nowhere, so no address stands in this file and none in a line
# that judges one. An address is compared as written. Fewer than 20
# such commits, or no address in more than half of their fields, is
# said as unable to tell and passed on no guess. What git says where
# it can't read either stands in the log above the line that ends
# the run. Each field of the head's is read behind a letter, so one
# that is empty is still a line: a head whose commits bear no address
# is refused, not read as a head that brings no commit.
count_call="git log --no-merges -200 --format='%ae%n%ce' refs/remotes/origin/main"
count_call+=" | sort | uniq -c | sort -rn"
names_call="git log --format='%h %ae %ce' ${base}..${H}"
address_red() {
  echo "ADDRESS IS RED: $*" >> "${L}"
  end 1
  exit 1
}
bears=$(git log --no-show-signature --format='a%ae%nc%ce' "${base}..${H}" 2>> "${L}") ||
  address_red "git could not read the commits of ${H:0:12} over main, so nothing reads what" \
    "address they bear and nothing was run; what git said stands above this line." \
    "\`${names_call}\` in this checkout says it again: mend what it names, then run this again."
if [[ -z ${bears} ]]; then
  echo "the head brings no commit over main, so it bears no address to judge" >> "${L}"
else
  brought=$(($(grep -c '' <<< "${bears}") / 2))
  ! grep -qx '[ac]' <<< "${bears}" ||
    address_red "a commit of ${H:0:12} bears no address, as its author's or as its committer's," \
      "and main takes a head under one. \`${names_call}\` names each commit's, and" \
      "\`${count_call}\` counts main's, its first line the one main bears. Nothing was run:" \
      "write the head's commits again under that one, then run this again."
  bears=$(cut -c2- <<< "${bears}" | sort -u)
  [[ ${bears} != *$'\n'* ]] ||
    address_red "the commits of ${H:0:12} bear more than one address, author's and committer's" \
      "together, and main takes a head under one. \`${names_call}\` names each commit's, and" \
      "\`${count_call}\` counts main's, its first line the one main bears. Nothing was run:" \
      "write the head's commits again under that one, then run this again."
  mains=$(git log --no-show-signature --no-merges -200 --format='%ae%n%ce' \
    refs/remotes/origin/main 2>> "${L}") ||
    address_red "git could not read the last commits under origin's main, so nothing reads" \
      "what address they bear and nothing was run; what git said stands above this line." \
      "\`${count_call}\` in this checkout says it again: mend what it names, then run this again."
  fields=$(grep -c . <<< "${mains}") || fields=0
  ((fields >= 40)) ||
    address_red "this run can't tell which address main bears: $((fields / 2)) commits that are" \
      "not merges stand under origin's main, and it takes 20 to tell. Nothing is passed on a" \
      "guess and nothing was run: \`${count_call}\` counts what stands, and whoever keeps" \
      "main's merge rules says which address a head is written under."
  most=$(sort <<< "${mains}" | uniq -c | sort -rn | sed -n '1p')
  read -r most_in mains_own <<< "${most}"
  ((most_in * 2 > fields)) ||
    address_red "this run can't tell which address main bears: of the last $((fields / 2))" \
      "commits under origin's main that are not merges, no one address stands in more than" \
      "half of the author's and committer's fields. Nothing is passed on a guess and nothing" \
      "was run: \`${count_call}\` counts them, and whoever keeps main's merge rules says which" \
      "address a head is written under."
  [[ ${bears} == "${mains_own}" ]] ||
    address_red "the commits of ${H:0:12} bear another address than main's own, which is the" \
      "one most of the last 200 commits under origin's main that are not merges bear, author's" \
      "and committer's each counted. \`${names_call}\` names each commit's, and" \
      "\`${count_call}\` counts main's, its first line the one main bears. Nothing was run:" \
      "write the head's commits again under that one, then run this again."
  brings="${brought} commits bear"
  ((brought != 1)) || brings="one commit bears"
  echo "the head's ${brings} the one address main does" >> "${L}"
fi
# What an earlier run left in the checkout is there for this one.
left_there=$(git status --short)
left_count=$(grep -c . <<< "${left_there}")
{
  echo "the checkout holds ${left_count} files changed or untracked as the run begins"
  cut -c1-120 <<< "${left_there}" | sed -n '1,5p'
  git log -1 --format='signed %G? %ae' HEAD
} >> "${L}" 2>&1
# Ahead of any build: a head's copy that lacks the word is asked nothing.
if grep -q -e '--pins BASE HEAD' scripts/red-first.sh 2>> "${L}" &&
  ! step pins "${K}/rf" "${dev[@]}" -c bash scripts/red-first.sh --pins "${base}" "${H}"; then
  grep -v '^warning\|^$' "${out}/pins.out" | cut -c1-900 | sed -n '1,40p' >> "${L}"
  echo "AHEAD IS RED: red-first, asked what it reads ahead of a build, ended in the words above," \
    "as its whole run would: no code was built. Mend what they say, then run this again." >> "${L}"
  end 1
  exit 1
fi
bad=0
echo "the tests run at the head ${H:0:12}: what main gained since ${base:0:12} is not run" \
  "against it" >> "${L}"
step red-first "${K}/rf" "${dev[@]}" -c bash scripts/red-first.sh "${base}" "${H}" &
rp=$!
half lib "${K}/lib" --lib &
lp=$!
rest &
op=$!
wait "${rp}" || bad=1
wait "${lp}" || bad=1
wait "${op}" || bad=1
# Red-first's word of why a head that says it reverts wasn't read as
# one that only takes main back comes before its last line, and is
# kept here with it: the log is what a writer and a reader are sent.
# It is the line that opens with red-first's own words, whatever a
# shell's hook said of them before it. So are the lines that say a
# name the plain reading alone has, which red-first doesn't judge,
# and a file its reader lost its place in, the first forty of each:
# nothing else says a test hidden from red-first, and these are what
# a writer and a reader weigh before a merge.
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
# A case red-first says only changed file is asked of no run by it: its
# own words are the same, and what stands over them where it arrives
# isn't read there, as a module the build leaves out or a file no `mod`
# names. So each is looked for where the tests ran: a line of cargo's
# that says a test of that name passed. One that no line says so is a
# red, the first forty named, and so is one cargo ignored there, named
# apart: both of red-first's readings can miss an `#[ignore]` laid over
# a case as it moves, and a case that ran nowhere is one that stopped
# running, whatever was read. Nothing looks at whether a case's kept
# words would have it ignored, so an ignored case is never taken as one
# that ran, and a case that is ignored as it stands moves in no head
# this passes. A test of the same name in another module stands in for
# it; and a case built for another system alone is said by no line here,
# so a head that moves one is a red.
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
# The last step: every test program cargo lists said a result: the
# library, the command and each file under tests/, the doc tests one more.
kinds=$("${dev[@]}" -c cargo metadata --no-deps --format-version 1 2>> "${L}")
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
end "${bad}"
[[ ${bad} == 0 ]]
