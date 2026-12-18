#!/usr/bin/env bash
# Proves the dev shell's cargo (cargo-for-agents.sh): an agent's, from pi
# in a terminal or a session in the shared pi host, goes through
# `nix-offload cargo`, naming cargo itself and keeping each word whole,
# while a person's, one already running on a lent builder, one beside no
# nix-offload and one beside a nix-offload too old to know `cargo` run
# cargo itself. Each stand-in says the words it was given, one a line. On
# a machine that says it sends its builds away, an agent's cargo that is
# cargo itself after all says so and why, and a person's says nothing.
#
#   cargo-for-agents-test.sh SHIM CARGO
set -euo pipefail

shim=$1
cargo=$2

# A nix-offload that knows cargo runs what it's named when given no
# words, and an older one refuses the subcommand, as it refuses any word
# it doesn't know.
knowing=$(mktemp -d)
cat >"${knowing}/nix-offload" <<EOF
#!${BASH}
if [ "\$1" != cargo ] || [ "\$2" != --cargo ] || [ "\$4" != -- ]; then exit 64; fi
if [ "\$#" = 4 ]; then exec "\$3"; fi
printf '%s\n' nix-offload "\$@"
EOF
older=$(mktemp -d)
printf '#!%s\necho "nix-offload: --rate takes a price" >&2\nexit 64\n' "${BASH}" \
  >"${older}/nix-offload"
chmod +x "${knowing}/nix-offload" "${older}/nix-offload"

expect() {
  local what=$1 wanted=$2
  shift 2
  local said code=0
  said=$("$@") || code=$?
  if ((code != 0)); then
    printf '%s: the shim exited %s, saying:\n%s\n' "${what}" "${code}" "${said}" >&2
    exit 1
  fi
  if [[ "${said}" != "${wanted}" ]]; then
    printf '%s, but it said:\n%s\nwhere it should have said:\n%s\n' \
      "${what}" "${said}" "${wanted}" >&2
    exit 1
  fi
}

expect "an agent's cargo didn't go through nix-offload" \
  "$(printf '%s\n' nix-offload cargo --cargo "${cargo}" -- test 'a b')" \
  env -i PATH="${knowing}" PI_CODING_AGENT=1 "${shim}" test 'a b'

# Until 18 December only PI_CODING_AGENT counted, so a hosted session's
# cargo compiled where it was asked with no word.
expect "a hosted session's cargo didn't go through nix-offload" \
  "$(printf '%s\n' nix-offload cargo --cargo "${cargo}" -- test 'a b')" \
  env -i PATH="${knowing}" PI_SESSION_ID=x "${shim}" test 'a b'

expect "a cargo with the session's variable set empty didn't run cargo itself" \
  "$(printf '%s\n' cargo test)" \
  env -i PATH="${knowing}" PI_SESSION_ID= "${shim}" test

expect "a person's cargo didn't run cargo itself" \
  "$(printf '%s\n' cargo test 'a b')" \
  env -i PATH="${knowing}" "${shim}" test 'a b'

expect "an agent's cargo on a lent builder didn't run cargo itself" \
  "$(printf '%s\n' cargo test)" \
  env -i PATH="${knowing}" PI_CODING_AGENT=1 WORK_RUNS_ELSEWHERE=1 "${shim}" test

expect "an agent's cargo without nix-offload didn't run cargo itself" \
  "$(printf '%s\n' cargo test)" \
  env -i PATH=/var/empty PI_CODING_AGENT=1 "${shim}" test

expect "an agent's cargo beside a nix-offload too old for it didn't run cargo itself" \
  "$(printf '%s\n' cargo test)" \
  env -i PATH="${older}" PI_CODING_AGENT=1 "${shim}" test

# What the shim itself says, apart from what cargo does.
aloud() {
  local what=$1 wanted=$2
  shift 2
  local said
  said=$("$@" 2>&1 >/dev/null)
  if [[ "${said}" != "${wanted}" ]]; then
    printf '%s, but it said:\n%s\nwhere it should have said:\n%s\n' \
      "${what}" "${said}" "${wanted}" >&2
    exit 1
  fi
}

# A machine that says it sends its builds away, by a file that is there,
# and one that says so by a link whose end is gone.
away=$(mktemp -d)
mkdir -p "${away}/.config/nix-offload"
echo '{}' >"${away}/.config/nix-offload/sends-away"
gone=$(mktemp -d)
mkdir -p "${gone}/nix-offload"
ln -s "${gone}/nowhere" "${gone}/nix-offload/sends-away"
said="nix-offload: cargo runs on this machine, which sends its builds away, since"

aloud "a cargo marked as sent here compiled unsaid on a machine that sends its builds away" \
  "${said} it is marked as a run sent here" \
  env -i PATH="${knowing}" HOME="${away}" PI_SESSION_ID=x WORK_RUNS_ELSEWHERE=1 "${shim}" test

aloud "a cargo without nix-offload compiled unsaid on a machine that sends its builds away" \
  "${said} no nix-offload on the path knows cargo" \
  env -i PATH=/var/empty HOME="${away}" PI_CODING_AGENT=1 "${shim}" test

aloud "a machine whose file is a link gone wrong didn't count as sending its builds away" \
  "${said} no nix-offload on the path knows cargo" \
  env -i PATH=/var/empty HOME=/var/empty XDG_CONFIG_HOME="${gone}" PI_CODING_AGENT=1 "${shim}" test

aloud "a person's cargo was said on a machine that sends its builds away" "" \
  env -i PATH="${knowing}" HOME="${away}" "${shim}" test

aloud "an agent's cargo sent through nix-offload was said to run here" "" \
  env -i PATH="${knowing}" HOME="${away}" PI_CODING_AGENT=1 "${shim}" test

aloud "a cargo was said on a machine that never said it sends its builds away" "" \
  env -i PATH=/var/empty HOME="${gone}" PI_CODING_AGENT=1 WORK_RUNS_ELSEWHERE=1 "${shim}" test

# A home that is no whole path is read by nix-offload as no home at all,
# since it would be found from wherever the run stands, which is a tree.
(
  cd "$(dirname "${away}")"
  aloud "a home that is no whole path was read for the machine's file" "" \
    env -i PATH=/var/empty HOME="$(basename "${away}")" PI_CODING_AGENT=1 "${shim}" test
)
