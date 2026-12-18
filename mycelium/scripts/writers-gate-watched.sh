# shellcheck shell=bash
# The writers' gate's watch of a step of tests: how one is run in a
# group of its own, with the folder for temporary files a link to a
# folder and each test program standing as a build of the tests
# under nix has one stand, and ended where it falls silent. The gate
# reads it
# from origin's main, as the gate itself is read, once it holds the
# head, its log, the folder its steps say their words in, the bound
# a silent step is ended at and this machine's name, and
# `watch_held`, which the last line here tells the head: so the
# watch a head's tests run under is main's and never the head's own
# copy. It sets none of those.

: "${H:?writers-gate.sh reads this once it holds a head}" "${L:?}" "${out:?}" "${quiet:?}"
: "${here?}"
# The gate's own setting, said to a reader of this file alone.
set -uo pipefail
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
# The program cargo runs each test program of a step through, written
# into the folder named, which the step's path opens with: cargo's
# word for a runner is cut at each space, so it carries this
# program's name and no path. A build of the crate's tests under nix
# hands a test program the home named, which nothing can open, and
# on Linux bars it from gaining privileges, so a case that reads its
# home or starts a program that would gain some is red in such a
# build and was green here. So on Linux this runs itself again under
# `setpriv --no-new-privs`, then keeps in a line of the file
# WRITERS_GATE_STOOD names what the kernel says bars it, takes that
# name from what the test program is handed, and becomes the test
# program with the home changed. With no setpriv it keeps that and
# runs nothing. A Mac has no such bar, and the home alone changes.
# The kernel's word is a line of /proc/self/status, read up to five
# times: on 18 December 2026 one program of 142 on a loaded machine
# read none, was kept as `unread`, and the step was red as if it
# ran unbarred, every test green. A program that needed a second
# read keeps how many it took in a line of its own.
runner() {
  mkdir -p "$1" || return 1
  {
    printf '#!%s\nhome=%q\n' "${BASH}" "$2"
    cat << 'RUNNER'
stood=${WRITERS_GATE_STOOD:?the watch of a step of tests names where this is kept}
bar=none
if [[ ${1-} == --barred ]]; then
  shift
  bar=unread
  for reads in 1 2 3 4 5; do
    while read -r key value _; do
      [[ ${key} != NoNewPrivs: ]] || bar=${value}
    done < /proc/self/status
    [[ ${bar} == unread ]] || break
  done
  ((reads == 1)) || echo "read ${reads} times ${1##*/}" >> "${stood}"
elif [[ ${OSTYPE} == linux* ]]; then
  if ! command -v setpriv > /dev/null; then
    echo "lacks setpriv" >> "${stood}"
    echo "writers-gate-as-built: no setpriv is on the path, so ${1##*/} is not run" >&2
    exit 127
  fi
  exec setpriv --no-new-privs "$0" --barred "$@"
fi
unset WRITERS_GATE_STOOD
echo "ran barred ${bar} ${1##*/}" >> "${stood}"
export HOME=${home}
exec "$@"
RUNNER
  } > "$1/writers-gate-as-built" && chmod +x "$1/writers-gate-as-built"
}
# One step of tests, watched, in a group of its own. A test asleep
# for good says nothing and would hold the machine until its log was
# read, so a step whose words stop for the bound is ended with its
# group and is red, its log naming each test cargo said ran long that
# never ended. A process a test started in a group of its own stays.
# The step's folder for temporary files is a link to a folder, both
# made under the one the run was handed and gone at the step's end: a
# case that awaits a temporary folder's path as it is named, where
# the code says it as it leads, is red here, and not first on a
# machine that hands its sessions a linked one. The link's name is
# short, since a case's socket lies under it, and so is where it
# leads, since the code binds a socket where its folder leads: a
# path binds within 103 bytes on a Mac, the step's link takes 8 of
# them, the dev shell's and a case's own under it 28, and a case's
# socket lies some 24 below its own, which leaves the folder handed
# 43. One that leads further, as a link a session is handed does to
# a folder deep in its account's, would leave cases no head moved
# red for the machine alone, so the step's folder and link are then
# made under /tmp, and under the one handed only where /tmp takes
# none. The log says the link and where it leads, and why it lies
# under /tmp where it does, so a step that ran under none is seen.
# Each test program of the step runs through `runner` above, named to
# cargo for each machine the crate's flake builds on: cargo and the
# dev shell keep this machine's home, which their caches lie under.
# The step's line in the log says how many programs ran so, and the
# step is red by a line that opens `BUILT IS RED` where the home
# stands on this machine, where no setpriv was found, where a
# program could not read whether it was barred, where one ran
# unbarred, or where fewer ran so than said a result:
# a cargo that took its runner by another name ran them as they were.
# A result said after `running 0 tests` is counted as no program's:
# rustdoc says one where the doc tests hold no test, and runs none.
tests() {
  local name=$1 target=$2 code=0 began=${SECONDS} ended run eye slow led tmp=${TMPDIR:-/tmp}
  local within place leads far room=43
  local home=/homeless-shelter by=${out}/${name}.by stood=${out}/${name}.stood runs ran said
  shift 2
  rm -rf "${out}/${name}.silent" "${out}/${name}.threads" "${stood}" "${by}"
  if [[ -e ${home} ]]; then
    : > "${out}/${name}.out"
    echo "BUILT IS RED: ${here} holds ${home}, the home a build of the tests under nix hands" \
      "each test program because nothing can open it, so no test program here would stand as" \
      "one does in such a build, and the step ${name} was not run. Take ${home} off ${here}," \
      "or lend the run another machine, and ask this run again." >> "${L}"
    ended=$(date -u +%T)
    echo "${name}-rc=1 seconds=0 ended ${ended}" >> "${L}"
    return 1
  fi
  runs=writers-gate-as-built
  runner "${by}" "${home}" 2>> "${out}/said.tmp" || runs="no-runner-could-be-written-under-${name}"
  leads=$(cd "${tmp}" 2>> "${out}/said.tmp" && pwd -P) || leads=${tmp}
  far=$(printf %s "${leads}" | wc -c) || far=0
  far=$((far))
  within=("${tmp}")
  if ((far > room)); then
    within=(/tmp "${tmp}")
    echo "the folder for temporary files the step ${name} was handed, ${tmp}, leads to" \
      "${leads}, ${far} bytes where a case's socket still binds under one of ${room}, so the" \
      "step's own is made under /tmp, or under the one handed where /tmp takes none" >> "${L}"
  fi
  led=
  for place in "${within[@]}"; do
    if led=$(mktemp -d "${place}/wgXXXX" 2>> "${out}/said.tmp") &&
      ln -s "${led}" "${led}l" 2>> "${out}/said.tmp"; then
      break
    fi
    [[ -z ${led} ]] || rm -rf "${led}"
    led=
  done
  if [[ -n ${led} ]]; then
    tmp=${led}l
    echo "the step ${name} runs with the folder for temporary files a link, ${tmp}, which" \
      "leads to ${led}" >> "${L}"
  else
    echo "the step ${name} runs with the folder for temporary files it was handed, ${tmp}:" \
      "no link to a folder could be made under it" >> "${L}"
  fi
  set -m
  CARGO_TARGET_DIR=${target} TMPDIR=${tmp} PATH=${by}:${PATH} WRITERS_GATE_STOOD=${stood} \
    CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUNNER=${runs} \
    CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER=${runs} \
    CARGO_TARGET_AARCH64_APPLE_DARWIN_RUNNER=${runs} \
    "$@" > "${out}/${name}.out" 2>&1 < /dev/null &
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
    ran=$(grep -c '^ran ' "${stood}" 2> /dev/null) || ran=${ran:-0}
    said=$(awk '/^running / { none = ($2 == 0) }
      /^test result:/ { if (!none) n++; none = 0 }
      END { print n + 0 }' "${out}/${name}.out") || said=0
    if grep -q '^lacks setpriv$' "${stood}" 2> /dev/null; then
      echo "BUILT IS RED: the step ${name} found no setpriv on the path its test programs are" \
        "run with, so none could be barred from gaining privileges, as a build of the tests" \
        "under nix bars each, and those were not run. The crate's dev shell on main holds" \
        "util-linux, which has it: make the head again on main, or lay util-linux on ${here}," \
        "and ask this run again." >> "${L}"
      code=1
    elif [[ ${OSTYPE} == linux* ]] && grep -q '^ran barred unread ' "${stood}" 2> /dev/null; then
      echo "BUILT IS RED: a test program of the step ${name} ran under setpriv --no-new-privs" \
        "and read no NoNewPrivs line in /proc/self/status in five reads, so whether the" \
        "kernel barred it from gaining privileges, as a build of the tests under nix bars" \
        "each, is not known. That is ${here}'s and no fault of the head: ask this run again." \
        "What each program stood as is kept in ${stood}: say it, with that file and the" \
        "machine's load, to whoever keeps main's merge rules." >> "${L}"
      code=1
    elif [[ ${OSTYPE} == linux* ]] &&
      grep -Eq '^ran barred ([^1]|1[^ ])' "${stood}" 2> /dev/null; then
      echo "BUILT IS RED: a test program of the step ${name} ran under setpriv --no-new-privs" \
        "and the kernel said it was not barred from gaining privileges, as a build of the" \
        "tests under nix bars each, so a case green here judges nothing of such a build. What" \
        "each program stood as is kept in ${stood}: say it, with that file, to whoever keeps" \
        "main's merge rules." >> "${L}"
      code=1
    elif ((ran < said)); then
      echo "BUILT IS RED: ${said} test programs of the step ${name} said a result and ${ran}" \
        "of them ran through the runner the step named to cargo, so the rest ran with this" \
        "machine's home and unbarred, where a build of the tests under nix hands each a home" \
        "nothing can open: cargo here builds for a machine the watch names no runner for, or" \
        "takes its runner from elsewhere. \`cargo -vV\` in the crate's dev shell says the" \
        "machine as \`host\`: say it, with ${stood}, to whoever keeps main's merge" \
        "rules." >> "${L}"
      code=1
    elif [[ ${OSTYPE} == linux* ]]; then
      echo "test programs the step ${name} ran as a build of the tests under nix runs one," \
        "with the home ${home}, which nothing can open, and barred from gaining privileges:" \
        "${ran}" >> "${L}"
    else
      echo "test programs the step ${name} ran with the home ${home}, which nothing can open," \
        "as a build of the tests under nix hands one, and barred from nothing, as a machine" \
        "that is no Linux bars none: ${ran}" >> "${L}"
    fi
  fi
  rm -rf "${by}"
  [[ -z ${led} ]] || rm -rf "${led}" "${led}l"
  ended=$(date -u +%T)
  echo "${name}-rc=${code} seconds=$((SECONDS - began)) ended ${ended}" >> "${L}"
  return "${code}"
}
# The last line: a copy that ends before it is not the whole watch.
watch_held "${H}"
