# shellcheck shell=bash
# The hand-off of the daemon's controllers to its builds
# (builds-share-cores.sh, $1), run as it ships over a stand-in for the
# daemon's unit's group in a folder of the test's own, where each write is
# appended as the kernel takes it: before the daemon starts it takes back
# each controller the group hands on and only those, and ends 1 saying
# why where it can't; after, it waits for the daemon to leave the group
# and only then hands on cpu, io, memory and pids, says what the group
# hands on, and ends 0 saying why where the daemon never leaves or the
# group refuses; and it refuses a word it doesn't know.
set -euo pipefail
handOff=$1
here=$(pwd)
group=${here}/nix-daemon.service
fail() {
  printf 'a-build-has-a-share-of-its-own: %s\n' "$1" >&2
  [[ -z "${2:-}" ]] || printf '%s\n' "$2" >&2
  exit 1
}
# A stand-in group handing on $1 and holding the processes $2.
stand_in() {
  rm -rf "${group}"
  mkdir -p "${group}"
  printf '%s' "$1" >"${group}/cgroup.subtree_control"
  printf '%s' "$2" >"${group}/cgroup.procs"
}
# Fails unless the group's cgroup.subtree_control reads $1.
written() {
  local now
  now=$(<"${group}/cgroup.subtree_control")
  [[ "${now}" == "$1" ]] || fail "$2" "${now}"
}

stand_in 'cpu io memory pids' 1234
bash "${handOff}" take-back "${group}" 2>"${here}/said" || fail "couldn't take back four"
written $'cpu io memory pids-cpu\n-io\n-memory\n-pids' "took back other than the four"

stand_in 'memory' 1234
bash "${handOff}" take-back "${group}" 2>/dev/null || fail "couldn't take back memory"
written $'memory-memory' "took back other than memory alone"

stand_in '' ''
bash "${handOff}" take-back "${group}" 2>/dev/null || fail "couldn't take back none"
written '' "took back what nothing handed on"

stand_in 'cpu' ''
chmod 0444 "${group}/cgroup.subtree_control"
if bash "${handOff}" take-back "${group}" 2>"${here}/said"; then
  fail "ended 0 though the group wouldn't take cpu back"
fi
[[ "$(<"${here}/said")" == *"wouldn't take back cpu, so the daemon can't start in it" ]] ||
  fail "refused without saying why" "$(<"${here}/said")"

# The daemon leaves its unit's group half a second after the hand-on
# starts, and nothing is handed on before.
stand_in '' 1234
(
  # The stand-in daemon's time to move aside, inside the 5 s hand-on waits.
  sleep 0.5
  [[ -z "$(<"${group}/cgroup.subtree_control")" ]] || touch "${here}/early"
  : >"${group}/cgroup.procs"
) &
bash "${handOff}" hand-on "${group}" 50 2>"${here}/said" || fail "hand-on ended other than 0"
wait
[[ ! -e "${here}/early" ]] || fail "handed on before the daemon left its group"
written $'+cpu\n+io\n+memory\n+pids' "handed on other than the four"
expected="builds-share-cores: each build has a share of its own: ${group} hands on"
[[ "$(<"${here}/said")" == "${expected} '+cpu"* ]] ||
  fail "said other than what it handed on" "$(<"${here}/said")"

stand_in '' 1234
bash "${handOff}" hand-on "${group}" 3 2>"${here}/said" || fail "ended 1 for a daemon kept in"
written '' "handed on while the daemon held the group"
[[ "$(<"${here}/said")" == *"never moved out of ${group}, so builds share its cores by thread" ]] ||
  fail "didn't say the daemon never moved" "$(<"${here}/said")"

stand_in '' ''
chmod 0444 "${group}/cgroup.subtree_control"
bash "${handOff}" hand-on "${group}" 3 2>"${here}/said" || fail "ended 1 for a refusing group"
[[ "$(<"${here}/said")" == *"wouldn't hand on cpu io memory pids; it hands on ''" ]] ||
  fail "didn't say what the group refused" "$(<"${here}/said")"

if bash "${handOff}" hand-over "${group}" 2>"${here}/said"; then
  fail "took a word it doesn't know"
fi
[[ "$(<"${here}/said")" == *"'hand-over' is neither take-back nor hand-on" ]] ||
  fail "refused a word without saying why" "$(<"${here}/said")"
