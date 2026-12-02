#!/usr/bin/env bash
# Keeps the folder a grant for the machines nearby is written into, $1,
# a real folder at 0700, since nix-offload reads a grant only from a
# folder of this account's own at 0700 that no link leads to
# (offload/src/main.rs, grant_folder). A link or a file found in its
# place is removed, as nothing of this account's puts one there; a real
# folder is kept with what it holds, its mode put back. Nothing here fails
# a switch, since a switch shouldn't fail over a grant: a step that can't
# be done, as with a folder another account owns, says so and leaves what
# it found for nix-offload to refuse.
set -uo pipefail

granted=$1

left() {
  printf 'nix-offload: %s, so no grant is read from it\n' "$1" >&2
  exit 0
}

if [[ -L ${granted} ]] || { [[ -e ${granted} ]] && [[ ! -d ${granted} ]]; }; then
  rm -f -- "${granted}" || left "${granted} can't be removed"
fi
mkdir -p -- "${granted}" || left "${granted} can't be made"
# Five digits, since GNU chmod keeps a folder's setgid and setuid bits
# for a shorter number, and nix-offload refuses a folder at 2700.
chmod 00700 -- "${granted}" || left "${granted} can't be made 0700"
