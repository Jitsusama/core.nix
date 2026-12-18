# shellcheck shell=bash
# What a store path was derived from, packed on the machine that built
# it and built again on one whose builds other machines trust, which
# hands on what it made.
#
# A path a machine built for itself reached no other: on 18 December a
# kernel one machine built in 2 h 54 min, at four jobs, lay unsigned in
# that store alone, and each machine a run that needed it went to would
# have built it again or been held to that one machine. The path itself
# can't be handed on: whoever holds root on the machine that built it
# can put any bytes at it, so a key every machine trusts would sign one
# machine's word. What it was derived from can. A derivation and the
# sources under it are addressed by what they hold, so the machine that
# takes them checks every byte, and what it then builds in its sandbox
# and signs is its own build, as any other it makes.
#
#   bash tools/share-built/built-again.sh pack FOLDER PATH...
#   bash tools/share-built/built-again.sh build FOLDER -- PUSH [WORD...]
#
# With pack, on the machine that built each PATH, it makes FOLDER and
# packs there, as a file cache, the derivation each PATH was made by and
# all that derivation stands on: derivations and sources, never an
# output. It refuses a PATH this store didn't build itself, which lies
# where it was fetched from; one whose derivation the store no longer
# holds, or says it doesn't make; and a pack past its largest size,
# which whatever carries FOLDER sets.
#
# With build, on a machine that signs what it builds, it takes the pack
# into the store with no signature asked or waived, so nix refuses any
# path of it not addressed by what it holds; builds the derivations the
# pack names; and has share-built, beside this, hand PUSH what they made
# that this store built itself, with all that refers to (share-built.sh
# --derived, which says the sizes it keeps to). It reads no path a
# packer named: what goes on is what this store made of a derivation. It
# refuses where this machine's nix builds outside its sandbox when a
# derivation asks, since such a build is not the derivation's alone.
#
# Each says one line of what it did or why it didn't. Its help and
# failures take the shape every command of ours does (docs/commands.md),
# by hand.
set -euo pipefail

usage() {
  printf '%s\n' "✕ built-again $1" \
    "  try  bash tools/share-built/built-again.sh --help" >&2
  exit 64
}

# One line of why nothing was done, and the end.
refuse() {
  printf 'built-again: %s\n' "$*" >&2
  exit 1
}

case ${1:-} in
-h | --help)
  cat << 'EOF'
built-again  what a path was derived from, built again where builds are signed

EXAMPLES
  bash tools/share-built/built-again.sh pack FOLDER PATH...      where PATH was built
  bash tools/share-built/built-again.sh build FOLDER -- PUSH     where builds are signed

EXIT
  0 packed; or built, and every output it made is handed on or was before
  1 nothing packed, or not all built or handed on: one line says why
  64 asked wrongly
EOF
  exit 0
  ;;
pack | build) verb=$1 ;;
*) usage "takes pack or build, then a folder" ;;
esac
shift
# The folder is named whole and without a space, since nix is given it
# as an address.
folder=${1:-}
[[ $folder =~ ^/[A-Za-z0-9+._/-]+$ ]] ||
  usage "takes, after $verb, a folder named from / in letters, digits and + . _ / -"
folder=${folder%/}
shift

# The largest pack, in MiB as it lies packed, how many paths one pack is
# made for, and how long a build may take, in seconds, which a caller
# sets otherwise in its environment.
largest=${BUILT_AGAIN_LARGEST:-256}
most_paths=${BUILT_AGAIN_PATHS:-32}
within=${BUILT_AGAIN_WITHIN:-7200}
for bound in "$largest" "$most_paths" "$within"; do
  [[ $bound =~ ^[1-9][0-9]{0,8}$ ]] ||
    usage "takes whole numbers above 0, of nine digits at most, as its bounds, not $bound"
done

# Asks the store of the paths on its standard input, a line each, with
# the words given, and is left after a minute where it never answers.
asked() {
  sed '/^$/d' | timeout --kill-after=10 60 xargs -r -d '\n' "$@"
}

if [ "$verb" = pack ]; then
  [ "$#" -gt 0 ] || usage "takes, after the folder, each path to pack for"
  [ "$#" -le "$most_paths" ] || usage "packs for $most_paths paths at most, not $#"
  for path in "$@"; do
    [[ $path =~ ^/[A-Za-z0-9+._?=/-]+$ ]] && [[ $path != *.drv ]] ||
      usage "takes store paths by their whole names, and no derivation, not $path"
  done
  [ ! -e "$folder" ] || usage "makes its folder itself, and $folder stands already"

  # Each path's bytes and how it is signed: one this store built itself
  # is marked so, and one it fetched lies where it was fetched from.
  signed=$(timeout --kill-after=10 60 nix path-info --sigs "$@") ||
    refuse "packed nothing: this store doesn't hold every path named"
  fetched=$(awk '{ built = 0; for (word = 2; word <= NF; word++) if ($word == "ultimate") built = 1
    if (!built) print $1 }' <<< "$signed")
  [ -z "$fetched" ] ||
    refuse "packed nothing: this store fetched ${fetched%%$'\n'*} and didn't build" \
      "it, so it lies where it was fetched from; name only what was built here"

  # The derivation each was made by, held to a file the store has that
  # says it makes that path: a store names a deriver it no longer holds,
  # and none for a path nothing here built.
  derivations=$(
    for path in "$@"; do
      derivation=$(nix-store --query --deriver "$path") || derivation=''
      makes=''
      if [ -f "$derivation" ]; then makes=$(nix-store --query --outputs "$derivation"); fi
      if grep -qxF "$path" <<< "$makes"; then
        printf '%s\n' "$derivation"
      else
        printf 'built-again: packed nothing: %s\n' "this store no longer holds what $path was \
derived from (${derivation:-no derivation}), so build it where builds are signed" >&2
        exit 1
      fi
    done | sort -u
  ) || exit 1

  # All they stand on, and its bytes before any is packed: a pack is
  # smaller than what it holds, never sixteen times smaller, so one past
  # that is refused before the minutes of packing it.
  most=$((largest * 1024 * 1024))
  beneath=$(asked nix-store --query --requisites <<< "$derivations" | sort -u)
  bytes=$(asked nix path-info --size <<< "$beneath" | awk '{ sum += $2 } END { print sum + 0 }')
  [ "$bytes" -le $((most * 16)) ] ||
    refuse "packed nothing: what $# paths were derived from holds" \
      "$(((bytes + 1048575) / 1048576)) MiB, past sixteen times the $largest MiB a pack may be"

  # The derivations go, and nix takes with each all it stands on. The
  # pack is made beside its name and moved there whole, so no reader
  # meets half of one.
  making=$folder.making
  rm -rf "$making"
  mkdir -p "$making"
  trap 'rm -rf "$making"' EXIT
  mapfile -t made_by <<< "$derivations"
  timeout --kill-after=10 600 \
    nix copy --to "file://$making/derived?compression=zstd" "${made_by[@]}" >&2 ||
    refuse "packed nothing: nix didn't pack what $# paths were derived from"
  printf '%s\n' "$derivations" > "$making/derivations"
  packed=$(find "$making" -type f -printf '%s\n' | awk '{ sum += $1 } END { print sum + 0 }')
  [ "$packed" -le "$most" ] ||
    refuse "packed nothing: the pack is $(((packed + 1048575) / 1048576)) MiB, past the" \
      "$largest MiB one may be"
  mv "$making" "$folder"
  trap - EXIT
  sources=$(grep -vc '\.drv$' <<< "$beneath" || true)
  stood_on=$(grep -c '\.drv$' <<< "$beneath" || true)
  printf 'built-again: %s\n' "packed what $# paths were derived from, \
$stood_on derivations and $sources sources, \
$(((packed + 1048575) / 1048576)) MiB, in $folder"
  exit 0
fi

[ "${1:-}" = -- ] || usage "takes -- between the folder and the command"
shift
[ "$#" -gt 0 ] || usage "takes a command after --"
[ -r "$folder/derivations" ] && [ -d "$folder/derived" ] ||
  usage "takes a folder built-again packed, and $folder holds no derivations and derived"

# Only a name spelt as this store names a derivation is read as one, a
# hash's thirty-two letters and all: nix reads a derivation's name under
# any other folder as a flake to evaluate, and a pack could carry that
# folder, so nothing a pack says reaches nix as a word of another kind.
store=${NIX_STORE_DIR:-/nix/store}
spelt="$store/[0-9a-df-np-sv-z]{32}-[A-Za-z0-9+._?=-]+\.drv"
derivations=$(grep -xE "$spelt" "$folder/derivations" | sort -u || true)
says=$(sort -u "$folder/derivations")
[ -n "$derivations" ] && [ "$derivations" = "$says" ] ||
  refuse "built nothing: $folder/derivations names something that is no derivation of" \
    "$store, by its whole name"
mapfile -t named <<< "$derivations"
[ "${#named[@]}" -le "$most_paths" ] ||
  refuse "built nothing: the pack names more than $most_paths derivations"

# A sandbox a derivation can ask its way out of builds what the
# derivation alone doesn't say, and what this store built is handed on
# as the derivation's.
sandbox=$(nix config show sandbox) || sandbox=''
[ "$sandbox" = true ] ||
  refuse "built nothing: this machine's nix has sandbox = ${sandbox:-unread}, not true, so a" \
    "build here is not its derivation's alone"

# No signature is asked for and none waived: nix takes from a file cache
# with none only a path addressed by what it holds, and checks that it
# is, so a path of another kind, an output among them, stops the take.
nix copy --from "file://$folder/derived" "${named[@]}" >&2 ||
  refuse "built nothing: nix didn't take the pack, which holds a path not addressed by what" \
    "it holds, or lacks one a derivation stands on"
lacked=$(asked nix-store --check-validity --print-invalid -- <<< "$derivations")
[ -z "$lacked" ] ||
  refuse "built nothing: the pack didn't bring ${lacked%%$'\n'*}"

# All of them are built, each as far as it goes, and what did build is
# handed on whatever the rest did.
status=0
timeout --kill-after=10 "$within" \
  nix build --no-link --keep-going "${named[@]/%/^*}" < /dev/null >&2 || status=$?
line=$(bash "$(dirname "${BASH_SOURCE[0]}")/share-built.sh" --derived "${named[@]}" -- "$@")
printf '%s\n' "$line"
[ "$status" = 0 ] ||
  refuse "not all of the ${#named[@]} derivations built (nix build ended $status, within $within s)"
# share-built ends 0 whatever it handed on, and its one line says which:
# all it found to hand on, or nothing left that it hadn't.
handed="^share-built: handed on [0-9]+ of the named derivations' outputs this store built; "
nothing_left="^share-built: handed on nothing: this store built nothing of the named"
if [[ $line =~ ${handed}closures ]] || [[ $line =~ $nothing_left.*handed\ on$ ]]; then
  printf 'built-again: %s\n' "built ${#named[@]} derivations, and what they made is handed on"
  exit 0
fi
refuse "built ${#named[@]} derivations, and not all they made is handed on:" \
  "share-built's line says why"
