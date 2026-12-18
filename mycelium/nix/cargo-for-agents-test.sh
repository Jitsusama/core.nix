#!/usr/bin/env bash
# Proves the dev shell's cargo (cargo-for-agents.sh): an agent's, from pi
# in a terminal or a session in the shared pi host, goes through
# `nix-offload cargo`, naming cargo itself and keeping each word whole,
# while a person's, one already running on a lent builder, one beside no
# nix-offload and one beside a nix-offload too old to know `cargo` run
# cargo itself. Each stand-in says the words it was given, one a line. On
# a machine that says it sends its builds away, an agent's cargo that is
# cargo itself after all says so and why, and a person's says nothing.
# Then that an agent's cargo, once it ends, leaves each crate of
# the build folder it wrote in its newest incremental session and any
# being written and no older one, wherever the folder is named, and
# answers as cargo did; that a session whose lock is held or missing
# stays, and nothing behind a link goes; and that a person's and a lent
# builder's shed nothing. Off Linux nothing is shed, and the cases hold
# the folder to staying whole. Last, that a stop sent to an agent's cargo
# alone, not its group, reaches the run it waits for, and it ends as that
# run does with nothing shed.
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

# A crate's top with a build folder two crates have built in. One, built
# for this machine, holds an older finished session, the newest finished
# one, whose time is a digit longer and so sorts first by its letters,
# and one being written. The other, built for another kind of machine,
# holds two finished. Each session has its lock beside it, named as
# rustc names it, for the session less its last part.
built() {
  local top ours theirs session
  top=$(mktemp -d)
  ours=${top}/target/debug/incremental/skiff-1abc
  theirs=${top}/target/tern/debug/incremental/skiff-2def
  for session in "${ours}/s-zzzz-0aa-older" "${ours}/s-10000-0bb-newest" \
    "${ours}/s-10001-0cc-working" "${theirs}/s-hp6m-0aa-older" "${theirs}/s-hp6n-0bb-newest"; do
    mkdir -p "${session}"
    touch "${session}/dep-graph.bin" "${session%-*}.lock"
  done
  mkdir "${top}/src"
  touch "${top}/Cargo.toml"
  echo "${top}"
}

# What a folder holds of sessions and their locks, following no link.
held() {
  (cd "$1" && find . -name 's-*' | LC_ALL=C sort)
}
shed="./debug/incremental/skiff-1abc/s-10000-0bb-newest
./debug/incremental/skiff-1abc/s-10000-0bb.lock
./debug/incremental/skiff-1abc/s-10001-0cc-working
./debug/incremental/skiff-1abc/s-10001-0cc.lock
./tern/debug/incremental/skiff-2def/s-hp6n-0bb-newest
./tern/debug/incremental/skiff-2def/s-hp6n-0bb.lock"
stale=./debug/incremental/skiff-1abc/s-zzzz-0aa
top=$(built)
whole=$(held "${top}/target")
kind=$(uname -s)
if [[ "${kind}" != Linux ]]; then
  shed=${whole}
fi

# Whether the folder holds what it should once the words given have run
# from the crate's `src`, and whether they ended as they should.
leaves() {
  local what=$1 wanted=$2 code=$3 top=$4
  shift 4
  local ended=0 holds
  (cd "${top}/src" && "$@" >/dev/null) || ended=$?
  if ((ended != code)); then
    printf '%s: the shim exited %s where cargo exited %s\n' "${what}" "${ended}" "${code}" >&2
    exit 1
  fi
  holds=$(held "${top}/target")
  if [[ "${holds}" != "${wanted}" ]]; then
    printf '%s, but the build folder holds:\n%s\nwhere it should hold:\n%s\n' \
      "${what}" "${holds}" "${wanted}" >&2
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

top=$(built)
leaves "an agent's cargo didn't shed the folder cargo's environment names" "${shed}" 0 "${top}" \
  env -i PATH="${knowing}" PI_CODING_AGENT=1 CARGO_TARGET_DIR="${top}/target" "${shim}" test

top=$(built)
leaves "a hosted session's cargo didn't shed its folder" "${shed}" 0 "${top}" \
  env -i PATH="${knowing}" PI_SESSION_ID=x CARGO_TARGET_DIR="${top}/target" "${shim}" test

top=$(built)
leaves "an agent's cargo didn't shed the folder its words name" "${shed}" 0 "${top}" \
  env -i PATH="${knowing}" PI_CODING_AGENT=1 "${shim}" test --target-dir "${top}/target"

top=$(built)
leaves "an agent's cargo didn't shed the folder one word names" "${shed}" 0 "${top}" \
  env -i PATH="${knowing}" PI_CODING_AGENT=1 "${shim}" test "--target-dir=${top}/target"

top=$(built)
leaves "an agent's cargo didn't shed the folder beside the crate's manifest" "${shed}" 0 "${top}" \
  env -i PATH="${knowing}" PI_CODING_AGENT=1 "${shim}" test

top=$(built)
leaves "an agent's cargo without nix-offload didn't shed its folder" "${shed}" 0 "${top}" \
  env -i PATH=/var/empty PI_CODING_AGENT=1 "${shim}" test

# A nix-offload whose run of cargo fails, as a red test's does.
failing=$(mktemp -d)
cat >"${failing}/nix-offload" <<EOF
#!${BASH}
if [ "\$#" = 4 ]; then exec "\$3"; fi
exit 101
EOF
chmod +x "${failing}/nix-offload"

top=$(built)
leaves "an agent's cargo that failed didn't shed its folder and end as cargo did" "${shed}" 101 \
  "${top}" env -i PATH="${failing}" PI_CODING_AGENT=1 "${shim}" test

top=$(built)
leaves "a person's cargo shed a build folder" "${whole}" 0 "${top}" \
  env -i PATH="${knowing}" "${shim}" test

top=$(built)
leaves "an agent's cargo on a lent builder shed a build folder" "${whole}" 0 "${top}" \
  env -i PATH="${knowing}" PI_CODING_AGENT=1 WORK_RUNS_ELSEWHERE=1 "${shim}" test

top=$(built)
ln -s "${top}/target" "${top}/by-a-link"
leaves "an agent's cargo didn't shed a folder named by a link to it" "${shed}" 0 "${top}" \
  env -i PATH="${knowing}" PI_CODING_AGENT=1 CARGO_TARGET_DIR="${top}/by-a-link" "${shim}" test

# A crate's sessions and a whole profile, each elsewhere and linked into
# the build folder: neither is the folder's own, so each stays whole.
top=$(built)
elsewhere=$(built)
ln -s "${elsewhere}/target/debug/incremental/skiff-1abc" \
  "${top}/target/debug/incremental/skiff-3fed"
ln -s "${elsewhere}/target/tern" "${top}/target/kestrel"
leaves "an agent's cargo didn't shed a folder holding links" "${shed}" 0 "${top}" \
  env -i PATH="${knowing}" PI_CODING_AGENT=1 "${shim}" test
behind=$(held "${elsewhere}/target")
if [[ "${behind}" != "${whole}" ]]; then
  printf "an agent's cargo shed sessions behind a link, which hold:\n%s\n" "${behind}" >&2
  exit 1
fi

if [[ "${kind}" == Linux ]]; then
  top=$(built)
  rm "${top}/target/debug/incremental/skiff-1abc/s-zzzz-0aa.lock"
  wanted=$(printf '%s\n' "${shed}" "${stale}-older" | LC_ALL=C sort)
  leaves "an agent's cargo shed a session that had no lock" "${wanted}" 0 "${top}" \
    env -i PATH="${knowing}" PI_CODING_AGENT=1 "${shim}" test

  # The lock is held as rustc holds one, on a file this shell keeps open.
  top=$(built)
  exec {kept}<"${top}/target/debug/incremental/skiff-1abc/s-zzzz-0aa.lock"
  flock --exclusive --nonblock "${kept}"
  wanted=$(printf '%s\n' "${shed}" "${stale}-older" "${stale}.lock" | LC_ALL=C sort)
  leaves "an agent's cargo shed a session whose lock was held" "${wanted}" 0 "${top}" \
    env -i PATH="${knowing}" PI_CODING_AGENT=1 "${shim}" test
  exec {kept}<&-
fi

# A nix-offload whose run of cargo says it has begun and goes on until
# it is told to stop, which it says too, ending as one stopped does.
lasting=$(mktemp -d)
nap=$(command -v sleep)
cat >"${lasting}/nix-offload" <<EOF
#!${BASH}
if [ "\$#" = 4 ]; then exec "\$3"; fi
trap 'kill "\$!"; echo stopped >"${lasting}/said"; exit 143' TERM
"${nap}" 60 &
echo "\$\$" >"${lasting}/runs"
wait "\$!"
EOF
chmod +x "${lasting}/nix-offload"

# The shim is asked behind this shell, in the place of the shell asked,
# so the stop goes to the shim and to nothing it started.
top=$(built)
(cd "${top}/src" && exec env -i PATH="${lasting}" PI_CODING_AGENT=1 "${shim}" test) >/dev/null &
asked=$!
# Waited for thirty seconds, so a busy machine's slow start isn't read as
# no start; a pass ends at the first look that finds the run.
for _ in {1..300}; do
  if [[ -s "${lasting}/runs" ]]; then break; fi
  "${nap}" 0.1
done
if [[ ! -s "${lasting}/runs" ]]; then
  echo "an agent's cargo didn't start the run it was asked for within thirty seconds" >&2
  kill "${asked}" 2>/dev/null || true
  exit 1
fi
kill -s TERM "${asked}"
ended=0
wait "${asked}" || ended=$?
if [[ ! -s "${lasting}/said" ]]; then
  echo "a stop sent to an agent's cargo alone didn't reach the run it waited for" >&2
  kill "$(<"${lasting}/runs")" 2>/dev/null || true
  exit 1
fi
if ((ended != 143)); then
  printf "an agent's cargo that was stopped exited %s where its run exited 143\n" "${ended}" >&2
  exit 1
fi
holds=$(held "${top}/target")
if [[ "${holds}" != "${whole}" ]]; then
  printf "an agent's cargo that was stopped shed its folder, which holds:\n%s\n" "${holds}" >&2
  exit 1
fi
