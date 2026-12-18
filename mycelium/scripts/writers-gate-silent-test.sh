#!/usr/bin/env bash
# The writers' gate's cases of a step of tests that says nothing: a
# step whose words stop for the bound is ended with its process group
# and is red, its log names each test cargo said ran long that never
# ended and where each thread's state is kept, and the steps beside
# it end as they would; a program the step started in a group of its
# own is not ended; a step longer than the bound that is never as
# long silent is left to end; the bound can be named shorter and
# never longer; a step of tests runs with the folder for temporary
# files a link to a folder, said in the log and gone at its end,
# under the folder handed where that leads no further than a case's
# socket binds under and under /tmp where it does, said too; and a
# watch on main that runs no step passes no head.
# The rest of the gate's cases are in writers-gate-test.sh, which is
# long.
#
#   writers-gate-silent-test.sh RUN
set -euo pipefail

usage="writers-gate-silent-test.sh RUN"
gate=$(realpath "${1:?Name the run: ${usage}}")
# shellcheck source=scripts/gate-test-kit.sh
source "$(dirname "${BASH_SOURCE[0]}")/gate-test-kit.sh"
# shellcheck source=scripts/writers-gate-stand-ins.sh
source "$(dirname "${BASH_SOURCE[0]}")/writers-gate-stand-ins.sh"

# Cargo stood in for once more, where a case orders the library's
# tests: with `paced` among the orders they say a line a second for
# six seconds, say nothing for six more and then end as the stand-in
# under this one would, and with `stays` they say what that file
# holds and never end, a program under them staying too, its number
# kept in `stayed`, and one in a group of its own, its number kept in
# `apart`. Every other call is the stand-in's own.
mv "${work}/bin/cargo" "${work}/bin/cargo-as-ordered"
cat > "${work}/bin/cargo" << EOF
#!${BASH}
if [[ \$* == *--lib && \$* != *--no-run* ]]; then
  if [[ -f \${STUB}/paced ]]; then
    for nth in 1 2 3 4 5 6; do
      echo "test paced::case_\${nth} ... ok"
      sleep 1
    done
    # A quiet shorter than the bound the case names, before the end.
    sleep 6
  fi
  if [[ -f \${STUB}/stays ]]; then
    cat "\${STUB}/stays"
    sleep infinity &
    echo \$! > "\${STUB}/stayed"
    set -m
    sleep infinity &
    echo \$! > "\${STUB}/apart"
    set +m
    wait
  fi
fi
exec "${work}/bin/cargo-as-ordered" "\$@"
EOF
chmod +x "${work}/bin/cargo"

# The repository: a main whose red-first judges nothing, and a head
# cut on it that changes the library.
topic_on_main
head=$(git rev-parse topic)

# The run of the head under the bound named, with the orders a case
# laid before it: `code` is how it ended, `log` its log, `steps` each
# step's end in it, and `ended` what its rc file says.
ran() {
  rm -rf "${work}/run" "${work}/out"
  git clone -q "${work}/origin" "${work}/run" 2> /dev/null
  git -C "${work}/run" checkout -q --detach
  code=0
  cd "${work}/run"
  WRITERS_GATE_QUIET=$1 WRITERS_GATE_OUT="${work}/out" CARGO_TARGET_DIR="${work}/target" \
    bash "${gate}" "${head}" > "${work}/said" 2>&1 || code=$?
  cd "${work}"
  log=$(< "${work}/out/gate-${head:0:8}.log")
  steps=$(grep -o '^[a-z-]*-rc=[0-9]*' <<< "${log}" | LC_ALL=C sort | tr '\n' ' ') || steps=
  ended="no rc file"
  [[ ! -f ${work}/out/rc ]] || ended=$(< "${work}/out/rc")
}
every="doc-rc=0 lib-build-rc=0 lib-rc=0 red-first-rc=0 rest-build-rc=0 rest-rc=0 "
# The link the last run's log says the step named ran under and the
# folder it led to, as `link` and `led`, each empty where it says
# none.
linked() {
  local said
  said=$(sed -n "s/^the step $1 runs with the folder for temporary files a link, //p" <<< "${log}")
  link=${said%%, which leads to *}
  led=${said##*, which leads to }
}
# Whether what `linked` read last is gone, the link and the folder.
gone() {
  if [[ -z ${link} || -e ${link} || -L ${link} || -e ${led} ]]; then
    echo "FAIL $1: the link «${link}» or the folder «${led}» it led to is not named, or" \
      "stands yet" >&2
    failed=1
  fi
}

# A step that says nothing for the bound.
orders
printf '%s\n' "running 4 tests" "test stays::done ... ok" \
  "test stays::waiting has been running for over 60 seconds" \
  "test stays::slow has been running for over 60 seconds" \
  "test stays::slow ... ok" \
  "test stays::asleep has been running for over 60 seconds" > "${STUB}/stays"
ran 2
ends 1 "doc-rc=0 lib-build-rc=0 lib-rc=1 red-first-rc=0 rest-build-rc=0 rest-rc=0 " \
  "a step of tests that says nothing for the bound is red, and the steps beside it end as they would"
silent=$(grep '^SILENT IS RED: ' <<< "${log}" | sed 's/ for [0-9][0-9]* seconds, / for N seconds, /') ||
  silent=
meant="SILENT IS RED: the step lib said nothing for N seconds, so it and its process group were"
meant+=" ended and the run is red. A process a test started in a group of its own was not ended"
meant+=" and stays on $(uname -n). Tests cargo said had run for over 60 seconds and never said"
meant+=" ended: stays::asleep stays::waiting. What each thread of the step waited in as it stood"
meant+=" is kept in ${work}/out/lib.threads. A test named here that hangs when it is run alone at"
meant+=" main is main's fault and not this head's: say it, with that file, to whoever keeps"
meant+=" main's merge rules, and ask this run again."
if [[ ${silent} != "${meant}" ]]; then
  echo "FAIL the log says the silent step whole, and names the tests that never ended and no" \
    "other: ${silent}" >&2
  failed=1
fi
# The program under the step is gone once whatever took it in has
# read its end, which is looked for until it has.
stayed=$(< "${STUB}/stayed")
for _ in 1 2 3 4 5 6 7 8 9 10; do
  kill -0 "${stayed}" 2> /dev/null || break
  sleep 1
done
if kill -0 "${stayed}" 2> /dev/null; then
  echo "FAIL a program in a silent step's group is ended with it: ${stayed} still runs" >&2
  failed=1
fi
# The one in a group of its own is not: the gate's line says so, and
# this case ends it.
apart=$(< "${STUB}/apart")
if ! kill "${apart}" 2> /dev/null; then
  echo "FAIL a program a silent step started in a group of its own was ended, or never" \
    "ran, where the gate says such a one stays: ${apart}" >&2
  failed=1
fi
linked lib
gone "a step ended for its silence leaves no folder for temporary files behind"
threads=$(< "${work}/out/lib.threads")
if [[ -d /proc/self/task ]]; then
  if [[ $'\n'"${threads}" != *$'\n'"${stayed} "*" S (sleeping) "* ]]; then
    echo "FAIL the threads kept name the program under the step, asleep: ${threads}" >&2
    failed=1
  fi
elif [[ ${threads} != "this machine has no /proc, so no thread's state was read" ]]; then
  echo "FAIL a machine with no /proc says no thread's state was read: ${threads}" >&2
  failed=1
fi

# A step longer than the bound that is never as long silent: the
# bound is of the time since its last word, not of the step.
orders
: > "${STUB}/paced"
ran 10
ends 0 "${every}" "a step longer than the bound and never silent for it is left to end"
took=$(sed -n 's/^lib-rc=0 seconds=\([0-9]*\) .*/\1/p' <<< "${log}")
if [[ ${log} == *"SILENT IS RED"* || -e ${work}/out/lib.silent || ${took:-0} -le 10 ]]; then
  echo "FAIL a step that outlasts the bound and is never silent for it is named no silence:" \
    "it took ${took:-no} seconds, and its log: ${log}" >&2
  failed=1
fi
if [[ ${log} != *$'\n'"a step of tests that says nothing for 10 seconds is ended and is red"$'\n'* ]]; then
  echo "FAIL the log says the bound the run holds a step of tests to: ${log}" >&2
  failed=1
fi

# A step of tests runs with the folder for temporary files a link to
# a folder, both under the one the run was handed, so a case that
# awaits a temporary folder's path as it is named, where the code
# says it as it leads, is red here; a build runs with the one handed.
# The log says each link and where it leads, and both are gone once
# the step ends, red or well. The folder handed here leads 43 bytes
# far, the furthest a step's own is still made under: `near` is a
# folder short enough as it leads to hold one, this suite's own where
# that is and one under /tmp where it isn't, and `long` a folder's
# name that makes its path under `near` as many bytes as asked.
near=$(cd "${work}" && pwd -P)
if ((${#near} > 30)); then
  near=$(mktemp -d /tmp/wgcXXXX)
  near=$(cd "${near}" && pwd -P)
  trap 'rm -rf "${work}" "${near}"' EXIT
fi
long() {
  printf "%$(($1 - ${#near} - 1))s" '' | tr ' ' h
}
# Whether each step of tests of the last run ran under a link the log
# says, it and where it leads under the folder named and gone since,
# and each build with the folder for temporary files the run was
# handed, named second as the stand-in for cargo keeps it: `handed`
# and it, or `linked`, it and where it leads where it is a link.
linked_under() {
  local under=$1/ handed=$2 why=$3 step builds built
  for step in lib rest doc; do
    linked "${step}"
    if [[ ${link%/*}/ != "${under}" || ${led%/*}/ != "${under}" || ${link} == "${led}" ]]; then
      echo "FAIL ${why}: the log says the link the step ${step} ran under and where it leads," \
        "both under ${under}: «${link}» to «${led}», and its log: ${log}" >&2
      failed=1
    fi
    if ! grep -q "^linked ${link} ${led} test " "${STUB}/cargo-tmp"; then
      echo "FAIL ${why}: the step ${step} ran with the folder for temporary files that link," \
        "which led to a folder as it ran: $(< "${STUB}/cargo-tmp")" >&2
      failed=1
    fi
    gone "${why}: the step ${step} leaves no folder for temporary files behind"
  done
  builds=$(grep -c "^${handed} test .*--no-run" "${STUB}/cargo-tmp") || builds=0
  built=$(grep -c -- '--no-run' "${STUB}/cargo-tmp") || built=0
  if [[ ${builds} != 2 || ${built} != 2 ]]; then
    echo "FAIL ${why}: each build runs with the folder for temporary files the run was" \
      "handed, and no link: $(< "${STUB}/cargo-tmp")" >&2
    failed=1
  fi
}
# The line of the log that says a step's folder is made under /tmp,
# for the step named, the folder handed, where it leads and how far.
further() {
  echo "the folder for temporary files the step $1 was handed, $2, leads to $3, $4 bytes" \
    "where a case's socket still binds under one of 43, so the step's own is made under" \
    "/tmp, or under the one handed where /tmp takes none"
}
orders
echo 1 > "${STUB}/rc-lib"
handed=${near}/$(long 43)
mkdir "${handed}"
TMPDIR="${handed}" ran ''
ends 1 "doc-rc=0 lib-build-rc=0 lib-rc=1 red-first-rc=0 rest-build-rc=0 rest-rc=0 " \
  "a red step of tests under a linked folder for temporary files is red, and the rest end"
linked_under "${handed}" "handed ${handed}" "a folder handed that leads 43 bytes far"
if [[ ${log} == *"so the step's own is made under /tmp"* ]]; then
  echo "FAIL a folder handed that leads 43 bytes far is said to hold the step's own: ${log}" >&2
  failed=1
fi

# A folder handed that leads a byte further, though its own name is
# short, as a link a session is handed is: a socket under where it
# leads binds nowhere, so a case no head moved would be red for the
# machine alone. The step's folder and link are made under /tmp, the
# log says why, and nothing is left there or under the one handed.
orders
far=${near}/$(long 44)
mkdir "${far}"
ln -s "${far}" "${near}/far"
TMPDIR="${near}/far" ran ''
ends 0 "${every}" "a run handed a folder for temporary files that leads far passes"
linked_under /tmp "linked ${near}/far ${far}" "a folder handed that leads 44 bytes far"
for step in lib rest doc; do
  why=$(further "${step}" "${near}/far" "${far}" 44)
  logged holds "${why}" "the step ${step} says why its folder for temporary files lies under /tmp"
done
left=$(ls -A "${far}")
if [[ -n ${left} ]]; then
  echo "FAIL a step whose folder lies under /tmp leaves nothing under the one handed:" \
    "${left}" >&2
  failed=1
fi

# Where /tmp takes no folder, the step's is made under the one
# handed, far as it leads, and the log says both. Mktemp is stood in
# for here alone: asked for a folder under /tmp it makes none.
mktemp=$(command -v mktemp)
cat > "${work}/bin/mktemp" << EOF
#!${BASH}
if [[ \${!#} == /tmp/wgXXXX ]]; then
  echo "mktemp: /tmp takes no folder" >&2
  exit 1
fi
exec "${mktemp}" "\$@"
EOF
chmod +x "${work}/bin/mktemp"
orders
TMPDIR="${near}/far" ran ''
rm "${work}/bin/mktemp"
ends 0 "${every}" "a run handed a folder that leads far, where /tmp takes none, passes"
linked_under "${near}/far" "linked ${near}/far ${far}" \
  "a folder handed that leads far where /tmp takes none"
why=$(further lib "${near}/far" "${far}" 44)
logged holds "${why}" \
  "the step lib says its folder for temporary files was asked for under /tmp first"

# The bound named longer, or as no count of seconds, or not at all.
for asked in 601 0 ''; do
  orders
  ran "${asked}"
  ends 0 "${every}" "a run under the bound «${asked}» passes"
  if [[ ${log} != *$'\n'"a step of tests that says nothing for 600 seconds is ended and is red"$'\n'* ]]; then
    echo "FAIL a bound named as «${asked}» leaves the run its own, 600 seconds: ${log}" >&2
    failed=1
  fi
done

# A watch on main that ends in its last word and defines no `tests`
# is whole as the run reads it, and is run as it stands. No head
# passes under it: bash finds no such function at any step of tests,
# so none ends 0, no test program says a result, and the run that
# passed on the main before it is red.
into "${work}/origin"
printf '%s\n' "watch_held \"\${H}\"" > scripts/writers-gate-watched.sh
git add scripts
commit "a main whose watch of a step defines no tests" > /dev/null
orders
ran ''
ends 1 "lib-build-rc=0 red-first-rc=0 rest-build-rc=0 " \
  "a watch on main that defines no tests passes no head, and no step of tests ends"
if [[ $(< "${work}/said") != *"tests: command not found"* ]]; then
  echo "FAIL what bash said of the step it couldn't run is said: $(< "${work}/said")" >&2
  failed=1
fi
finish
