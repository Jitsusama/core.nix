#!/usr/bin/env bash
# One queue for every page-building run of this cell, holding them to AT_MOST at once and
# starting none while the machine's one-minute load is at LOAD_MAX or over. It replaces
# page_queue.sh, two of which raced: each passed the count, waited out the load, and then
# both started, so five ran at once for a while. Here one process does every start, and
# the count and the load are read together, twice, ten seconds apart, before a start.
#
# Each line of the list:
#   <brief> <arm> <n> <port> [page_run.py's own flags]         one run
#   duo <brief> <words arm> <layout arm> <n> <port>             a page by two models: the
#       first writes ./words.md (run <brief>-<words arm>-<n>), the second builds the page
#       from it alone (run <brief>-<layout arm>-<n>); the pair holds one place throughout.
# A run with both metrics.json and a `done` file is passed over, so the queue is taken up
# again by running it once more. RESERVE_FOR names a run an earlier queue still has to
# start: one place is kept for it until its folder appears.
set -o nounset
S=<workspaces>/QEST-20261218-A04Z5U
at_most=${AT_MOST:-4}
list=$1
mkdir -p "$S/p3/logs"

finished() { [[ -f "$S/p3/runs/$1/done" && -f "$S/p3/runs/$1/metrics.json" ]]; }

room() {
  local cap=${at_most}
  if [[ -n ${RESERVE_FOR:-} && ! -d "$S/p3/runs/${RESERVE_FOR}" ]] && pgrep -f 'rig/page_queue\.sh' > /dev/null; then
    cap=$((at_most - 1))
  fi
  # A place is one unit this queue started and still holds (a duo waiting on the keys between its
  # words and its page among them) and, counted apart, every page_run.py on the machine.
  (( $(jobs -rp | wc -l) < cap )) && (( $(pgrep -fc 'rig/page_run\.py') < cap )) && (( $(cut -d. -f1 /proc/loadavg) < ${LOAD_MAX:-40} ))
}

# No page is built before the keys it will be read against are fixed (comm/keys/FINAL is
# written by hand once they are): a words run may go ahead, a page may not.
wait_for_keys() {
  until [[ -f "$S/comm/keys/FINAL" ]]; do sleep 20; done
}

wait_for_room() {
  while true; do
    if room; then
      sleep 10
      room && return
    fi
    sleep 20
  done
}

one() { # <brief> <arm> <n> <port> [flags]
  local run=$1-$2-$3
  python3 "$S/rig/page_run.py" "$S/p3" "$@" > "$S/p3/logs/${run}.log" 2>&1
  echo "$(date -u +%H:%M:%SZ) $(tail -n 1 "$S/p3/logs/${run}.log")"
}

while read -r first rest; do
  [[ -z ${first} || ${first} == \#* ]] && continue
  if [[ ${first} == duo ]]; then
    read -r brief words layout n port <<< "${rest}"
    finished "${brief}-${layout}-${n}" && { echo "${brief}-${layout}-${n}: already done"; continue; }
    wait_for_room
    echo "$(date -u +%H:%M:%SZ) start duo ${brief} ${words} then ${layout} ${n}"
    # The words ask goes by the words arm: fableWL is told a length, fableWG writes the glance and the skim layer first.
    wask=words
    [[ ${words} == *WL ]] && wask=wordsL
    [[ ${words} == *WG ]] && wask=wordsG
    ( finished "${brief}-${words}-${n}" || one "${brief}" "${words}" "${n}" "${port}" --ask "${wask}"
      if [[ -s "$S/p3/runs/${brief}-${words}-${n}/work/words.md" ]]; then
        wait_for_keys
        one "${brief}" "${layout}" "${n}" "$((port + 1))" --ask layout --words-from "${brief}-${words}-${n}"
      else
        echo "$(date -u +%H:%M:%SZ) ${brief}-${words}-${n} wrote no words.md; no page built from it"
      fi ) &
  else
    read -r arm n port flags <<< "${rest}"
    run=${first}-${arm}-${n}
    finished "${run}" && { echo "${run}: already done"; continue; }
    pgrep -f "rig/page_run\.py .* ${first} ${arm} ${n} " > /dev/null && { echo "${run}: running"; continue; }
    wait_for_keys
    wait_for_room
    echo "$(date -u +%H:%M:%SZ) start ${run}"
    # shellcheck disable=SC2086
    ( one "${first}" "${arm}" "${n}" "${port}" ${flags} ) &
  fi
  sleep 8
done < "$list"
wait
echo "=== queue done $(date -u +%FT%TZ)"
