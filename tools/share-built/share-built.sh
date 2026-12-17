# shellcheck shell=bash
# What this store built of all that a kept main's checks build on, handed
# to a command that puts it where other machines fetch it.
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
# or a keeper's main. This takes every derivation one that record names
# builds on, itself or through what it builds on, named there or not,
# which is what a later gate would build before its own: a package a
# check builds on, a crate built apart or a unit's file beneath it, never
# a check nothing reads. Until 15 December it took only those the record
# names, and of 202 derivations one gate built on a lent machine 61 were
# its base's own, 43 of them such unnamed ones no machine ever handed on.
# With --build it first builds those the record names that the store
# lacks, as a keeper does for the newest main, whose builds make what
# lies beneath them. It then runs PUSH with, as its last words, each of
# their outputs this store built itself and hasn't handed on before, a
# few at once. Three kinds are left out: a download, which a derivation
# naming the hash of what it makes is, since it lies where it was fetched
# from and one fetched with a credential stays with the machine that
# holds the credential; an output of more than 256 MiB of its own,
# which a disk image or a folder of dependencies is and a package isn't;
# and an output whose closure holds such a one, which a PUSH that packs
# what an output refers to would pack with it.
#
# It ends 0 whatever PUSH or the store does, and says one line of what
# was handed on or why nothing was, how many it left out for their
# size or their closure's where any, and the seconds it took to ask the
# store of their closures: no gate waits on it and none fails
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
# seconds, how many outputs PUSH is handed at once, and the largest
# output handed on, in MiB, which a caller sets otherwise in its
# environment.
within=${SHARE_BUILT_WITHIN:-120}
builds_within=${SHARE_BUILT_BUILDS_WITHIN:-1800}
at_once=${SHARE_BUILT_AT_ONCE:-8}
largest=${SHARE_BUILT_LARGEST:-256}
for bound in "$within" "$builds_within" "$at_once" "$largest"; do
  [[ $bound =~ ^[1-9][0-9]*$ ]] ||
    usage "takes whole numbers above 0 as its SHARE_BUILT_ bounds, not $bound"
done
# Nine digits of MiB are what the shell's sums hold as bytes many times
# over, and more than any store.
[ "${#largest}" -le 9 ] ||
  usage "takes a largest size of nine digits of MiB at most, not $largest"

# One line, and the end: nothing here fails its caller, a step of its
# own that fails among it.
said() {
  printf 'share-built: %s\n' "$*"
  exit 0
}
trap 'said "handed on nothing: a step of its own ended $? at line $LINENO"' ERR

# Asks the store of the paths on its standard input, a line each, with
# the words given. A store that never answers is left after a minute,
# however many times xargs runs the words for a list too long for one,
# where the longest ask, of all that lies beneath some 1600 checks, took
# under 11 s with every other on 15 December.
ask=(timeout --kill-after=10 60 xargs -r -d '\n')
asked() {
  sed '/^$/d' | "${ask[@]}" "$@"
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

# All that one of them builds on: what they refer to, and all that
# builds on, the record's own among it or not. Three asks of the store
# for them all, where asking each who refers to it took 90 ms apiece.
referred=$(asked nix-store --query --references <<< "$named")
inputs=$(grep '\.drv$' <<< "$referred" | sort -u || true)
rested_on=$(asked nix-store --query --requisites <<< "$inputs")
beneath=$(grep '\.drv$' <<< "$rested_on" | sort -u || true)
[ -n "$beneath" ] ||
  said "handed on nothing: none of the derivations $short's record names builds on another"

# A keeper builds those of them the record names, as it did before
# this took what lies beneath: their builds make what they rest on.
# What only a check nothing builds on rests on, no keeper builds, and
# the gate that builds it hands it on.
built_on=$(grep -xFf <(printf '%s\n' "$named") <<< "$beneath" || true)
if [ -n "$build" ] && [ -n "$built_on" ]; then
  # A keeper builds the newest main alone, so a build is given half an
  # hour, past which a newer main is likelier to be asked for than this
  # one; mycelium, the longest, built in 922 s beside six others.
  mapfile -t installables <<< "$built_on"
  timeout --kill-after=10 "$builds_within" \
    nix build --no-link --keep-going "${installables[@]/%/^*}" < /dev/null >&2 ||
    printf 'share-built: not all of %s built (nix build ended %s); what did is handed on\n' \
      "$short" "$?" >&2
fi

# A download is left out: its derivation opens with the one output it
# makes and, third of that output's words, the kind of hash it names,
# which is empty for all a build makes. Nix marks a download this store
# made as built here like any build, so that mark can't tell them. One
# that can't be read is left out with them.
download='^Derive\(\[\("[^"]*","[^"]*","[^"]+"'
made=$(
  while IFS= read -r derivation; do
    opening=''
    if [ ! -r "$derivation" ]; then continue; fi
    IFS= read -r -n 600 opening < "$derivation" || true
    if [[ ! $opening =~ $download ]]; then printf '%s\n' "$derivation"; fi
  done <<< "$beneath"
)

# Their outputs the store holds, and of those the ones it built itself:
# what it fetched lies where it was fetched from already. Nix says each
# path, its bytes, and then how it is signed.
outputs=$(asked nix-store --query --outputs <<< "$made" | sort -u)
lacked=$(asked nix-store --check-validity --print-invalid -- <<< "$outputs")
held=$(grep -vxFf <(printf '%s\n' "$lacked") <<< "$outputs" || true)
sized=$(asked nix path-info --size --sigs <<< "$held" |
  awk '{ for (word = 3; word <= NF; word++) if ($word == "ultimate") print $2, $1 }')
# One past the largest size, by its own bytes, is left out and counted:
# the checks build on disk images and whole folders of dependencies,
# which no gate fetches and which would fill the place other machines
# fetch from.
most=$((largest * 1024 * 1024))
built=$(awk -v most="$most" '$1 <= most { print $2 }' <<< "$sized")
over=$(awk -v most="$most" '$1 > most' <<< "$sized" | wc -l)
left_out=''
if [ "$over" -gt 0 ]; then left_out=", leaving out $over past $largest MiB"; fi
unsent=$(grep -vxFf "$handed" <<< "$built" | grep . || true)
[ -n "$unsent" ] ||
  said "handed on nothing: this store built nothing of $short's that it hasn't" \
    "handed on$left_out"

# One whose closure holds an output past the largest size is left out
# and counted as well. A PUSH that packs what an output refers to packs
# the large one with it: on 16 December two outputs of 356 and 1,472
# bytes, each referring to a disk image of 22 GiB, had the pair of images
# packed for about every main, 403,000 MiB in eleven hours that nothing
# carried or read. And where others fetch from, such an output is no use
# to a machine that lacks the large one: its substitute fails on the
# missing reference, so the machine builds both, as it does with the
# output left out. Two asks of the store for them all, since this runs
# after every main: each path their closures hold with its bytes, and
# all that refers to those past the size, themselves among it. Where
# the store answers neither, none is handed on: one handed on unasked is
# how the images were packed. Neither list holds an empty line, so each
# ask is made with asked's own words, whose failing is read here.
asking=$SECONDS
unasked=''
reaching=''
closures=$("${ask[@]}" nix path-info --recursive --size <<< "$unsent") || unasked=yes
giants=$(awk -v most="$most" '$2 > most { print $1 }' <<< "$closures")
if [ -z "$unasked" ] && [ -n "$giants" ]; then
  reaching=$("${ask[@]}" nix-store --query --referrers-closure <<< "$giants") || unasked=yes
fi
count=$(wc -l <<< "$unsent")
[ -z "$unasked" ] ||
  said "handed on nothing: the store didn't say what the closures of $short's $count outputs" \
    "hold, so none is handed on$left_out"
fit=$(grep -vxFf <(printf '%s\n' "$reaching") <<< "$unsent" || true)
held_back=$((count - $(grep -c . <<< "$fit" || true)))
if [ "$held_back" -gt 0 ]; then
  left_out="${left_out:-, leaving out}${left_out:+ and} $held_back whose closure holds an"
  left_out+=" output past $largest MiB"
fi
left_out+="; closures asked in $((SECONDS - asking)) s"
[ -n "$fit" ] ||
  said "handed on nothing: this store built nothing of $short's that it hasn't" \
    "handed on$left_out"
mapfile -t shared <<< "$fit"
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
[ -n "$why" ] || said "handed on $count of $short's outputs this store built$left_out"
said "handed on $carried of $short's $count outputs this store built; $why, so the rest are" \
  "dropped until a later run$left_out"
