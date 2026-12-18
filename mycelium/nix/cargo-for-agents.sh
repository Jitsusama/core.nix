#!/usr/bin/env bash
# The dev shell's cargo: an agent's goes through `nix-offload cargo`, which
# sends a whole suite to a lent builder and runs the rest here, so the
# machine a person works at isn't the one compiling it; on a machine that
# says it sends its builds away, nix-offload sends or refuses all that
# compiles. A person's cargo, one already running on a lent builder, and
# one beside no nix-offload, or one too old to know `cargo`, is cargo
# itself. It passes cargo's own words and answers on, so it has no help of
# its own.
#
# An agent is a pi session's command: pi sets PI_SESSION_ID in every shell
# it starts, and in a terminal PI_CODING_AGENT too, which a session in the
# shared pi host doesn't, so either counts. Until 18 December only the
# second did, and a hosted session's cargo compiled where it was asked
# with no word, on a machine that sends its builds away as on any.
#
# Where an agent's cargo is cargo itself after all on such a machine, the
# shim says so and why, of every subcommand, since only nix-offload knows
# which compile.
#
# Once an agent's cargo ends, whichever of the two ran it, the build
# folder it wrote in sheds its stale incremental sessions (`shed` below
# says which those are, and the measure). Its answer is cargo's own. A
# person's cargo, and one on a lent builder, sheds nothing: it is cargo
# itself, in this script's place, and a run on a lent builder is to
# build with no incremental sessions (AGENTS.md).
#
# An agent's cargo is waited for, not become, so a stop sent to this
# script is passed on to it (`waited` below), and the script then ends
# as it does, shedding nothing.
set -euo pipefail

if [[ -z "${PI_CODING_AGENT:-}${PI_SESSION_ID:-}" ]]; then
  exec @cargo@ "$@"
fi

# Says, on a machine that says it sends its builds away, that an agent's
# cargo runs on it all the same, and why. The machine's file is found as
# nix-offload finds it: under XDG's config folder where that is a whole
# path, else the home's where that is one, else nowhere, and by its
# name, not what it leads to, since a link whose end is gone still says
# so. The line doesn't name the mark, which is no way round for a caller
# to learn here.
runs_here() {
  local away=""
  if [[ "${XDG_CONFIG_HOME:-}" == /* ]]; then
    away=${XDG_CONFIG_HOME}/nix-offload/sends-away
  elif [[ "${HOME:-}" == /* ]]; then
    away=${HOME}/.config/nix-offload/sends-away
  fi
  if [[ -n "${away}" && (-e "${away}" || -L "${away}") ]]; then
    # Said where it can be: a caller that closed what it's said to still
    # gets its cargo.
    echo "nix-offload: cargo runs on this machine, which sends its builds away, since $1" \
      >&2 || true
  fi
}

if [[ -n "${WORK_RUNS_ELSEWHERE:-}" ]]; then
  runs_here "it is marked as a run sent here"
  exec @cargo@ "$@"
fi

# The build folder a run of these words writes in: the one its words
# name, else the one cargo's environment names, else `target` beside the
# nearest Cargo.toml at or above where it was asked. A folder only a
# config file or a manifest's path names isn't found, and keeps its
# sessions as it did before.
built() {
  local word="" named="" next=""
  for word in "$@"; do
    if [[ -n "${next}" ]]; then
      named=${word}
      next=""
    fi
    case ${word} in
      --) break ;;
      --target-dir) next=1 ;;
      --target-dir=*) named=${word#--target-dir=} ;;
      *) ;;
    esac
  done
  named=${named:-${CARGO_BUILD_BUILD_DIR:-${CARGO_TARGET_DIR:-${CARGO_BUILD_TARGET_DIR:-}}}}
  if [[ -z "${named}" ]]; then
    local at=${PWD}
    while [[ -n "${at}" && ! -f "${at}/Cargo.toml" ]]; do
      at=${at%/*}
    done
    named=${at:+${at}/target}
  fi
  echo "${named}"
}

# What takes a session's lock as rustc does, with flock(2): on Linux
# alone, so elsewhere this is empty and nothing is shed.
locks=@flock@

# Sheds, from the build folder named, each crate's incremental sessions
# but its newest and any still being written. rustc starts a build from
# the newest session it finished and removes the older ones only as its
# next build begins. So between builds every crate keeps a session
# nothing will read again, its dependency graph and query cache whole:
# 3,760 MB of the library's tests, 1,071 MB of the library and 226 MB
# of the command. Measured on a
# machine of 48 processors, 18 December 2026, in the build after an edit
# of the library: with one test program built, the folder held 4,300 MB
# unshed and 3,002 MB shed, and that build took 39 s and 38 s; with the
# library's own tests built too, 14,006 MB and 8,949 MB, 137 s and
# 128 s. With no incremental sessions at all (`CARGO_INCREMENTAL=0`)
# those folders held 1,235 MB and 2,034 MB and those builds took 174 s
# and 666 s, which is why a session's own builds keep them.
#
# A session's name holds when it began, in base 36, after its first
# dash, and one being written ends `-working`; its lock is the file of
# its name less the last part. A session goes only under its own lock,
# taken as rustc takes it and never waited for: one whose lock is held,
# or has none, stays. The folder is entered by its true path, and each
# folder under it is one itself, never a link to one: no link is
# followed or shed.
shed() {
  local top="" outer="" inner="" profile="" crate="" session="" lock=""
  local began="" newest="" newest_began=""
  local LC_ALL=C
  local -a profiles=() stale=()
  if [[ -z "${locks}" ]]; then
    return 0
  fi
  top=$(cd -P -- "$1" 2>/dev/null && pwd -P) || return 0
  shopt -s nullglob
  # A profile's folder is at the top, or under a kind of machine's there.
  for outer in "${top}"/*; do
    if [[ -d "${outer}" && ! -L "${outer}" ]]; then
      profiles+=("${outer}")
      for inner in "${outer}"/*; do
        if [[ -d "${inner}" && ! -L "${inner}" ]]; then
          profiles+=("${inner}")
        fi
      done
    fi
  done
  for profile in "${profiles[@]}"; do
    if [[ ! -d "${profile}/incremental" || -L "${profile}/incremental" ]]; then
      continue
    fi
    for crate in "${profile}/incremental"/*; do
      if [[ ! -d "${crate}" || -L "${crate}" ]]; then
        continue
      fi
      newest=""
      stale=()
      for session in "${crate}"/s-*; do
        if [[ ! -d "${session}" || -L "${session}" || "${session}" == *-working ]]; then
          continue
        fi
        began=${session##*/s-}
        began=${began%%-*}
        printf -v began '%04d%s' "${#began}" "${began}"
        if [[ -z "${newest}" ]]; then
          newest=${session}
          newest_began=${began}
        elif [[ "${began}" > "${newest_began}" ]]; then
          stale+=("${newest}")
          newest=${session}
          newest_began=${began}
        else
          stale+=("${session}")
        fi
      done
      for session in "${stale[@]}"; do
        lock=${session%-*}.lock
        if [[ -f "${lock}" && ! -L "${lock}" ]]; then
          "${locks}" --nonblock --exclusive "${lock}" \
            @rm@ -rf -- "${session}" "${lock}" 2>/dev/null || true
        fi
      done
    done
  done
}

# The run this script waits for, and the stop it was last sent. A hangup,
# an interrupt or a stop sent to this script alone, as by a caller that
# knows only the process it started, would end a shell with no word for
# it and leave the run compiling, so each is passed on to the run.
running=
stopped=
pass_on() {
  stopped=$1
  if [[ -n "${running}" ]]; then
    kill -s "$1" "${running}" 2>/dev/null || true
  fi
}
trap 'pass_on HUP' HUP
trap 'pass_on INT' INT
trap 'pass_on TERM' TERM

# Runs the words given and keeps their answer in `code`. The run goes
# behind this shell, which hears a stop only while it waits and not
# while a run stands before it. A run put behind is given no input and
# is deaf to an interrupt, so this one is handed the script's input and
# hears an interrupt as the script itself was asked to. A stop that came
# before the run could be named is passed on once it can; after one,
# the run is waited for until it is gone, and where the shell has by
# then taken its answer the stop's own stands in for it.
code=0
waited() {
  (
    trap - INT QUIT
    exec "$@"
  ) <&0 &
  running=$!
  if [[ -n "${stopped}" ]]; then
    pass_on "${stopped}"
  fi
  wait "${running}" || code=$?
  while [[ -n "${stopped}" ]] && kill -0 "${running}" 2>/dev/null; do
    code=0
    wait "${running}" || code=$?
  done
  running=
}

# Asked with no words, a nix-offload that knows `cargo` runs what it's
# named, here true; an older one refuses, as it would the real run, so a
# machine not yet updated keeps its cargo working.
if command -v nix-offload >/dev/null 2>&1 &&
  nix-offload cargo --cargo @true@ -- >/dev/null 2>&1; then
  waited nix-offload cargo --cargo @cargo@ -- "$@"
else
  runs_here "no nix-offload on the path knows cargo"
  waited @cargo@ "$@"
fi
if [[ -n "${stopped}" ]]; then
  exit "${code}"
fi
folder=$(built "$@")
if [[ -n "${folder}" ]]; then
  shed "${folder}"
fi
exit "${code}"
