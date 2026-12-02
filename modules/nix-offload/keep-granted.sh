#!/usr/bin/env bash
# Keeps the folder a grant for the machines nearby is written into, $1,
# a real folder at 0700, since nix-offload reads a grant only from a
# folder of this account's own at 0700 that no link leads to
# (offload/src/main.rs, grant_folder). A link or a file found in its
# place is removed, as nothing of this account's puts one there; a real
# folder is kept with what it holds, its mode put back. One owned by
# another account is left as it is, for nix-offload to refuse, since a
# switch shouldn't fail over a grant.
set -euo pipefail

granted=$1

if [[ -L ${granted} ]] || { [[ -e ${granted} ]] && [[ ! -d ${granted} ]]; }; then
  rm -f -- "${granted}"
fi
mkdir -p -- "${granted}"
if ! chmod 0700 -- "${granted}"; then
  printf '%s\n' "nix-offload: ${granted} can't be made 0700, so no grant is read from it" >&2
fi
