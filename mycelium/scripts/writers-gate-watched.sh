# shellcheck shell=bash
# The writers' gate's watch of a step of tests: how one is run in a
# group of its own, with the folder for temporary files a link to a
# folder, and ended where it falls silent. The gate reads it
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
# short, since a case's socket lies under it. The log says the link
# and where it leads, so a step that ran under none is seen.
tests() {
  local name=$1 target=$2 code=0 began=${SECONDS} ended run eye slow led tmp=${TMPDIR:-/tmp}
  shift 2
  rm -f "${out}/${name}.silent" "${out}/${name}.threads"
  if led=$(mktemp -d "${tmp}/wgXXXX" 2>> "${out}/said.tmp") &&
    ln -s "${led}" "${led}l" 2>> "${out}/said.tmp"; then
    tmp=${led}l
    echo "the step ${name} runs with the folder for temporary files a link, ${tmp}, which" \
      "leads to ${led}" >> "${L}"
  else
    echo "the step ${name} runs with the folder for temporary files it was handed, ${tmp}:" \
      "no link to a folder could be made under it" >> "${L}"
  fi
  set -m
  CARGO_TARGET_DIR=${target} TMPDIR=${tmp} "$@" > "${out}/${name}.out" 2>&1 < /dev/null &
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
  [[ -z ${led} ]] || rm -rf "${led}" "${led}l"
  ended=$(date -u +%T)
  echo "${name}-rc=${code} seconds=$((SECONDS - began)) ended ${ended}" >> "${L}"
  return "${code}"
}
# The last line: a copy that ends before it is not the whole watch.
watch_held "${H}"
