# shellcheck shell=bash
# The ceiling on a session's cores (sessions-share-cores.sh, $1), run as
# it ships into a folder of the test's own: at half of 96 cores it gives
# each session and each run 4800% and nothing else, at half of 1 core
# 50%, with no cores named it reads nproc's, and a share or a core count
# it can't take ends it 1 with no drop-in written, and a ceiling laid
# before it left as it was.
set -euo pipefail
ceiling=$1
here=$(pwd)
fail() {
  printf 'a-session-takes-half-the-cores: %s\n' "$1" >&2
  [[ -z "${2:-}" ]] || printf '%s\n' "$2" >&2
  exit 1
}
# The drop-in the ceiling wrote for the scopes named $1, or nothing.
read_cap() {
  local file=${here}/user/$1.scope.d/50-cores.conf
  [[ -f "${file}" ]] || return 0
  printf '%s\n' "$(<"${file}")"
}
# Fails unless both scopes' drop-ins say CPUQuota=$1%, each the only
# file in its folder.
holds() {
  local scope cap files
  for scope in mycelium-pi- mycelium-run-; do
    cap=$(read_cap "${scope}")
    [[ "${cap}" == $'[Scope]\nCPUQuota='"$1"'%' ]] ||
      fail "$2: ${scope} scopes are held otherwise than to $1%" "${cap}"
    files=$(ls -A "${here}/user/${scope}.scope.d")
    [[ "${files}" == 50-cores.conf ]] || fail "$2: ${scope} scopes' folder holds more" "${files}"
  done
}

bash "${ceiling}" "${here}/user" 50 96 2>"${here}/said" || fail "refused half of 96 cores"
holds 4800 "half of 96 cores"
said=$(<"${here}/said")
ceilingSaid="sessions-share-cores: each session and each run may take 4800% of a core's time,"
[[ "${said}" == "${ceilingSaid} 50% of 96 cores" ]] ||
  fail "said other than the ceiling it set" "${said}"

rm -rf "${here}/user"
bash "${ceiling}" "${here}/user" 50 1 2>/dev/null || fail "refused half of one core"
holds 50 "half of one core"

rm -rf "${here}/user"
bash "${ceiling}" "${here}/user" 50 2>/dev/null || fail "refused the cores nproc reads"
all=$(nproc --all)
holds "$((all * 50))" "nproc's cores"

# Each refusal leaves the ceiling laid before it as it was.
rm -rf "${here}/user"
bash "${ceiling}" "${here}/user" 50 8 2>/dev/null || fail "refused half of 8 cores"
shares=(0 101 50 50 50 50 5x)
cores=(96 96 0 096 x '' 96)
for i in "${!shares[@]}"; do
  words="${shares[i]} and '${cores[i]}'"
  if bash "${ceiling}" "${here}/user" "${shares[i]}" "${cores[i]}" 2>"${here}/said"; then
    fail "took a share and cores of ${words}"
  fi
  holds 400 "after a refusal of ${words}"
  said=$(<"${here}/said")
  [[ "${said}" == 'sessions-share-cores: '*', so no ceiling is set' ]] ||
    fail "refused ${words} without saying why" "${said}"
done
