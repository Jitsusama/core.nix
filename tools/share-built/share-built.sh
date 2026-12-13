# shellcheck shell=bash
# What this store built of a kept main's checks that other checks build
# on, handed to a command that puts it where other machines fetch it.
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
# those another of them builds on, itself or through what it builds on,
# which is what a later gate would build before its own: a package a
# check builds on, never a check nothing reads. With --build it first
# builds those of them the store lacks, as a keeper does for the newest
# main. It then runs PUSH with, as its last words, each of their outputs
# this store built itself and hasn't handed on before, a few at once.
#
# It ends 0 whatever PUSH or the store does, and says one line of what
# was handed on or why nothing was: no gate waits on it and none fails
# by it. A path PUSH carried is kept in a file under the state folder
# and never handed on twice; one it didn't carry goes again at a later
# run. Its help and failures take the shape every command of ours does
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

# How long the pushes of one run and a keeper's build may take, in
# seconds, and how many outputs PUSH is handed at once, which a caller
# sets otherwise in its environment.
within=${SHARE_BUILT_WITHIN:-120}
builds_within=${SHARE_BUILT_BUILDS_WITHIN:-1800}
at_once=${SHARE_BUILT_AT_ONCE:-8}
for bound in "$within" "$builds_within" "$at_once"; do
  [[ $bound =~ ^[1-9][0-9]*$ ]] ||
    usage "takes whole numbers above 0 as its SHARE_BUILT_ bounds, not $bound"
done

# One line, and the end: nothing here fails its caller, a step of its
# own that fails among it.
said() {
  printf 'share-built: %s\n' "$*"
  exit 0
}
trap 'said "handed on nothing: a step of its own ended $? at line $LINENO"' ERR

# Asks the store of the paths on its standard input, a line each, with
# the words given. A store that never answers is left after a minute,
# where the longest ask, of what some 1200 derivations build on, took
# 3.2 s on 13 December.
asked() {
  sed '/^$/d' | xargs -r -d '\n' timeout --kill-after=10 60 "$@"
}

home=${HOME:-}
system=${SHARE_BUILT_SYSTEM:-x86_64-linux}
record=${XDG_CACHE_HOME:-$home/.cache}/changed-checks/$main-$system.json
[ -r "$record" ] ||
  said "handed on nothing: no record of $short's $system checks is kept here ($record)"

# One run at a time reads and writes what was handed on, so two gates
# ending together don't both push the same outputs.
state=${XDG_STATE_HOME:-$home/.local/state}/share-built
handed=$state/handed-on
mkdir -p "$state"
touch "$handed"
exec 9> "$state/lock"
flock --nonblock 9 ||
  said "handed on nothing: another share-built hands this store's outputs on now"

# The record is one JSON object of check names to derivations. Only what
# a store path is spelt with is read as one, and each is held to a file
# the store has, so nothing the record says reaches the store as a word
# of another kind.
recorded=$(grep -oE '"/[A-Za-z0-9+._?=/-]+\.drv"' "$record" | tr -d '"' | sort -u || true)
named=$(
  while IFS= read -r derivation; do
    if [ -f "$derivation" ]; then printf '%s\n' "$derivation"; fi
  done <<< "$recorded"
)
[ -n "$named" ] ||
  said "handed on nothing: this store holds none of the derivations $short's record names"

# Those another of them builds on: what they refer to, all that builds
# on, and of that the ones the record names. Three asks of the store
# for them all, where asking each who refers to it took 90 ms apiece.
referred=$(asked nix-store --query --references <<< "$named")
inputs=$(grep '\.drv$' <<< "$referred" | sort -u || true)
beneath=$(asked nix-store --query --requisites <<< "$inputs")
built_on=$(grep -xFf <(printf '%s\n' "$named") <<< "$beneath" | sort -u || true)
[ -n "$built_on" ] ||
  said "handed on nothing: none of the derivations $short's record names builds on another"

if [ -n "$build" ]; then
  # A keeper builds the newest main alone, so a build is given half an
  # hour, past which a newer main is likelier to be asked for than this
  # one; mycelium, the longest, built in 922 s beside six others.
  mapfile -t installables <<< "$built_on"
  timeout --kill-after=10 "$builds_within" \
    nix build --no-link --keep-going "${installables[@]/%/^*}" < /dev/null >&2 ||
    printf 'share-built: not all of %s built (nix build ended %s); what did is handed on\n' \
      "$short" "$?" >&2
fi

# Their outputs the store holds, and of those the ones it built itself:
# what it fetched lies where it was fetched from already.
outputs=$(asked nix-store --query --outputs <<< "$built_on" | sort -u)
lacked=$(asked nix-store --check-validity --print-invalid -- <<< "$outputs")
held=$(grep -vxFf <(printf '%s\n' "$lacked") <<< "$outputs" || true)
built=$(asked nix path-info --sigs <<< "$held" |
  awk '{ for (word = 2; word <= NF; word++) if ($word == "ultimate") print $1 }')
unsent=$(grep -vxFf "$handed" <<< "$built" | grep . || true)
[ -n "$unsent" ] ||
  said "handed on nothing: this store built nothing of $short's that it hasn't handed on"
mapfile -t shared <<< "$unsent"
count=${#shared[@]}

# 120 s is the bound set on 13 December for one main's push: past it
# the push is dropped for that main and said, never waited on. The
# outputs go a few at a time and each part PUSH carried is kept as handed
# on, so a store with more to hand on than the bound carries, as one
# running this for the first time has, hands the rest on at its next
# runs, where one push of them all would be dropped whole each time. A
# part PUSH fails is passed over, so one path it can't carry holds back
# only the few handed on with it.
ends=$((SECONDS + within))
carried=0
offered=0
why=''
while [ "$offered" -lt "$count" ]; do
  left=$((ends - SECONDS))
  if [ "$left" -le 0 ]; then
    why="${push[0]} didn't end within $within s"
    break
  fi
  part=("${shared[@]:offered:at_once}")
  offered=$((offered + ${#part[@]}))
  status=0
  timeout --kill-after=10 "$left" "${push[@]}" "${part[@]}" < /dev/null >&2 || status=$?
  if [ "$status" = 0 ]; then
    printf '%s\n' "${part[@]}" >> "$handed"
    carried=$((carried + ${#part[@]}))
  elif [ "$SECONDS" -lt "$ends" ]; then
    why="${push[0]} ended $status"
  else
    why="${push[0]} didn't end within $within s"
  fi
done
[ -n "$why" ] || said "handed on $count of $short's outputs this store built"
said "handed on $carried of $short's $count outputs this store built; $why, so the rest are" \
  "dropped until a later run"
