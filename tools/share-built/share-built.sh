# shellcheck shell=bash
# What this store built of a kept main's checks that other derivations
# build on, handed to a command that puts it where other machines fetch it.
#
# A gate on a machine that holds none of its base's outputs builds them
# before its own: on 13 December a head that moved nothing of mycelium
# built for 934 s, 922 of them main's own mycelium, which other machines
# had built already, where the same folder's gate with them held built
# for 49 s. Nothing put one machine's build of main where another fetches.
#
#   bash tools/share-built/share-built.sh MAIN -- PUSH [WORD...]
#   bash tools/share-built/share-built.sh --build MAIN -- PUSH [WORD...]
#
# MAIN is a commit whose checks changed-checks kept here, as a gate's base
# or a keeper's main. Of the derivations that record names, this takes
# the outputs this store built itself, of a derivation another one here
# refers to, which is what a later gate would build before its own: a
# package another check builds on, never a check nothing reads. With
# --build it first builds those the record's own derivations build on
# that the store lacks, as a keeper does for the newest main. It then
# runs PUSH with, as its last words, each such output it hasn't handed
# on before.
#
# It ends 0 whatever PUSH does, and says one line of what was handed on or
# why nothing was: no gate waits on it and none fails by it. A path PUSH
# carried is kept in a file under the state folder and never handed on
# twice, and one nothing builds on is kept beside it and never asked of
# twice. Its help and failures take the shape every command of ours does
# (docs/commands.md), by hand.
set -euo pipefail

usage() {
  printf '%s\n' "✕ share-built $1" \
    "  try  bash tools/share-built/share-built.sh --help" >&2
  exit 64
}

build=''
case ${1:-} in
-h | --help)
  cat << 'EOF'
share-built  what this store built of a kept main, handed on to others

EXAMPLES
  bash tools/share-built/share-built.sh MAIN -- PUSH           after a gate
  bash tools/share-built/share-built.sh --build MAIN -- PUSH   at a keeper

EXIT
  0 handed on, or nothing to hand on, or PUSH failed: one line says which
  64 asked wrongly
EOF
  exit 0
  ;;
--build)
  build=yes
  shift
  ;;
*) ;;
esac
main=${1:-}
[[ $main =~ ^[0-9a-f]{40}$ ]] || usage "takes a commit's whole name, then -- and a command"
[ "${2:-}" = -- ] || usage "takes -- between the commit and the command"
shift 2
[ "$#" -gt 0 ] || usage "takes a command after --"
push=("$@")
short=${main:0:12}

# One line, and the end: nothing here fails its caller, a step of its
# own that fails among it.
said() {
  printf 'share-built: %s\n' "$1"
  exit 0
}
trap 'said "handed on nothing: a step of its own ended $? at line $LINENO"' ERR

system=${SHARE_BUILT_SYSTEM:-x86_64-linux}
record=${XDG_CACHE_HOME:-$HOME/.cache}/changed-checks/$main-$system.json
[ -r "$record" ] ||
  said "handed on nothing: no record of $short's $system checks is kept here ($record)"

# The record is one JSON object of check names to derivations; a store
# path holds no quote, so each is read without a JSON reader on the path.
recorded=$(grep -o '"/[^"]*\.drv"' "$record" | tr -d '"' | sort -u || true)
named=()
while IFS= read -r derivation; do
  if [ -f "$derivation" ]; then named+=("$derivation"); fi
done <<< "$recorded"
[ "${#named[@]}" -gt 0 ] ||
  said "handed on nothing: this store holds none of the derivations $short's record names"

if [ -n "$build" ]; then
  # What another of the record's derivations builds on is in the closure
  # of what they refer to, which two asks of the store give; asking each
  # of some 1500 who refers to it took 90 ms apiece on 13 December.
  wanted=$(printf '%s\n' "${named[@]}" | xargs -r nix-store --query --references |
    grep '\.drv$' | sort -u | xargs -r nix-store --query --requisites |
    grep -xFf <(printf '%s\n' "${named[@]}") | sort -u || true)
  if [ -n "$wanted" ]; then
    mapfile -t installables <<< "$wanted"
    installables=("${installables[@]/%/^*}")
    # A keeper builds the newest main alone, so a build is given half an
    # hour, past which a newer main is likelier to be asked for than this
    # one; mycelium, the longest, built in 922 s beside six others.
    within=${SHARE_BUILT_BUILDS_WITHIN:-1800}
    timeout --kill-after=10 "$within" \
      nix build --no-link --keep-going "${installables[@]}" >&2 ||
      printf 'share-built: not all of %s built (nix build ended %s); what did is handed on\n' \
        "$short" "$?" >&2
  fi
fi

# The outputs the store holds, and of those the ones it built itself: what
# it fetched lies where it was fetched from already.
outputs=$(printf '%s\n' "${named[@]}" | xargs -r nix-store --query --outputs | sort -u)
lacked=$(xargs -r nix-store --check-validity --print-invalid -- <<< "$outputs")
held=$(grep -vxFf <(printf '%s\n' "$lacked") <<< "$outputs" || true)
built=$(xargs -r nix path-info --sigs <<< "$held" |
  awk '{ for (word = 2; word <= NF; word++) if ($word == "ultimate") print $1 }')

state=${XDG_STATE_HOME:-$HOME/.local/state}/share-built
handed=$state/handed-on
unread=$state/nothing-builds-on
mkdir -p "$state"
touch "$handed" "$unread"
unasked=$(grep -vxFf "$handed" <<< "$built" | grep -vxFf "$unread" | grep . || true)
fresh=()
if [ -n "$unasked" ]; then mapfile -t fresh <<< "$unasked"; fi

# Of those, the ones another derivation here refers to. nix-store answers
# of several paths as one, so each is asked alone, and once.
shared=()
for output in "${fresh[@]}"; do
  deriver=$(nix-store --query --deriver "$output")
  referrers=''
  if [ -f "$deriver" ]; then referrers=$(nix-store --query --referrers "$deriver"); fi
  if [ -n "$referrers" ]; then
    shared+=("$output")
  else
    printf '%s\n' "$output" >> "$unread"
  fi
done
count=${#shared[@]}
[ "$count" -gt 0 ] ||
  said "handed on nothing: this store built nothing of $short's that it hasn't handed on"

# 120 s is the velocity cell's bound of 13 December on one main's push:
# past it the push is dropped for that main and said, never waited on.
within=${SHARE_BUILT_WITHIN:-120}
status=0
timeout --kill-after=10 "$within" "${push[@]}" "${shared[@]}" >&2 || status=$?
case $status in
0)
  printf '%s\n' "${shared[@]}" >> "$handed"
  said "handed on $count of $short's outputs this store built"
  ;;
124 | 137)
  said "handed on nothing: ${push[0]} didn't end within $within s, so $short's $count are dropped"
  ;;
*)
  said "handed on nothing: ${push[0]} ended $status, so $short's $count outputs are dropped"
  ;;
esac
