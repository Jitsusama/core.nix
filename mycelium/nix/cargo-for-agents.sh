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
set -euo pipefail

# Asked with no words, a nix-offload that knows `cargo` runs what it's
# named, here true; an older one refuses, as it would the real run, so a
# machine not yet updated keeps its cargo working.
if [[ -n "${PI_CODING_AGENT:-}${PI_SESSION_ID:-}" ]]; then
  if [[ -n "${WORK_RUNS_ELSEWHERE:-}" ]]; then
    why="it is marked as a run sent here"
  elif command -v nix-offload >/dev/null 2>&1 &&
    nix-offload cargo --cargo @true@ -- >/dev/null 2>&1; then
    exec nix-offload cargo --cargo @cargo@ -- "$@"
  else
    why="no nix-offload on the path knows cargo"
  fi
  # The machine's file is found as nix-offload finds it: under XDG's
  # config folder where that is a whole path, else the home's where that
  # is one, else nowhere, and by its name, not what it leads to, since a
  # link whose end is gone still says so. The line doesn't name the mark,
  # which is no way round for a caller to learn here.
  away=
  if [[ "${XDG_CONFIG_HOME:-}" == /* ]]; then
    away=${XDG_CONFIG_HOME}/nix-offload/sends-away
  elif [[ "${HOME:-}" == /* ]]; then
    away=${HOME}/.config/nix-offload/sends-away
  fi
  if [[ -n "${away}" && (-e "${away}" || -L "${away}") ]]; then
    echo "nix-offload: cargo runs on this machine, which sends its builds away, since ${why}" >&2
  fi
fi
exec @cargo@ "$@"
