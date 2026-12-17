# shellcheck shell=bash # writeShellScriptBin gives it bash.
# A stand-in for a build of mycelium a node's take led to, for the tests
# of the system's mycelium and of the take's publisher (checks.nix):
# it says the words it was given, and says first when it isn't the
# first mycelium on its own PATH, as a served end must be or end each
# minute (mycelium-as-taken.sh). In the store, where a take's link must
# lead, with the other stand-ins made of it there.
first=$(command -v mycelium) || first=
own=$(readlink -f -- "$0")
[[ -n ${first} ]] && found=$(readlink -f -- "${first}") || found=
[[ ${found} == "${own}" ]] || printf 'not first on its PATH: '
printf 'taken'
printf ' [%s]' "$@"
printf '\n'
