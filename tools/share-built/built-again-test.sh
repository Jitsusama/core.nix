# shellcheck shell=bash
# built-again's test, over a stand-in store. Asked to pack, it packs the
# derivations the paths named were made by, each once, and refuses a
# path the store fetched, lacks, holds no derivation for or whose
# derivation doesn't make it, and a pack past its size, before packing
# where what it holds says so, leaving no folder. Asked to build, it
# takes the pack with no signature waived, builds each derivation whole
# and has share-built hand on what they made, by the derivations and
# never by a path; it ends 1 where the build failed or share-built's
# line says something was left, having handed on what did build, and
# builds nothing where nix's sandbox can be left, the pack names what is
# no derivation, or nix took less than it names.
#
#   bash built-again-test.sh BUILT-AGAIN
set -euo pipefail
script=$1
# shellcheck source=tools/share-built/share-built-test-kit.sh
source "$(dirname "${BASH_SOURCE[0]}")/share-built-test-kit.sh"

# The stand-ins: nix-store, which the kit writes; nix, which says how
# paths are signed and what they weigh, packs and takes by keeping what
# it was asked, and builds by keeping that; and a share-built beside a
# copy of the script, where built-again looks for it, which keeps its
# words and says the line a file gives it. Each reads how the store
# stands from the folder SHARE_BUILT_TEST names and is run by the bash
# that runs this, since a check's build holds no /usr/bin/env.
mkdir bin tool
store_stands_in
printf '#!%s\n' "$BASH" | tee bin/nix > tool/share-built.sh
cat >> bin/nix << 'EOF'
set -euo pipefail
at=$SHARE_BUILT_TEST
case "$1 $2" in
'path-info --sigs')
  shift 2
  for path in "$@"; do
    [ -e "$at/valid/${path##*/}" ]
    if [ -e "$at/built-here/${path##*/}" ]; then
      printf '%s\tultimate\n' "$path"
    else
      printf '%s\tcache.example-1:signed\n' "$path"
    fi
  done
  ;;
'path-info --size')
  shift 2
  for path in "$@"; do
    bytes=1000
    if [ -e "$at/sizes/${path##*/}" ]; then bytes=$(< "$at/sizes/${path##*/}"); fi
    printf '%s\t%11s\n' "$path" "$bytes"
  done
  ;;
'copy --to')
  # A pack is a folder at the address given, of the bytes a file says.
  printf '%s\n' "${@:3}" >> "$at/packed"
  if [ -e "$at/copy-fails" ]; then exit 1; fi
  cache=${3#file://}
  cache=${cache%%\?*}
  mkdir -p "$cache"
  if [ -e "$at/pack-bytes" ]; then truncate -s "$(< "$at/pack-bytes")" "$cache/nar"; fi
  ;;
'copy --from')
  printf '%s\n' "${@:3}" >> "$at/taken"
  if [ -e "$at/take-fails" ]; then exit 1; fi
  ;;
'config show')
  if [ -e "$at/sandbox" ]; then cat "$at/sandbox"; else printf 'true\n'; fi
  ;;
'build --no-link')
  printf '%s\n' "${@:4}" >> "$at/asked-built"
  if [ -e "$at/build-fails" ]; then exit 1; fi
  ;;
*) exit 2 ;;
esac
EOF
cat >> tool/share-built.sh << 'EOF'
set -euo pipefail
at=$SHARE_BUILT_TEST
printf '%s\n' "$@" >> "$at/handed-words"
if [ -e "$at/share-line" ]; then
  cat "$at/share-line"
else
  printf '%s\n' "share-built: handed on 2 of the named derivations' outputs this store built; \
closures asked in 0 s"
fi
EOF
chmod +x bin/nix
cp "$script" tool/built-again.sh
PATH=$PWD/bin:$PATH
store=$PWD/store

# Lays the store anew: a package built here, whose derivation stands on
# another and a source; one of two outputs, both built here; a path that
# was fetched; one whose derivation is gone; and one a derivation is
# said to make that doesn't.
lay() {
  rm -rf at store pack pack.making
  mkdir -p at/references at/valid at/built-here at/makes at/derivers at/sizes store
  touch store/a-package.drv store/g-deep.drv store/z-base.drv
  printf '%s\n' "$store/z-base.drv" "$store/e-source" > at/references/a-package.drv
  printf '%s\n' "$store/s-deep-dev" > at/makes/g-deep.drv
  touch at/valid/a-package-out at/valid/g-deep-out at/valid/s-deep-dev at/valid/b-fetched-out \
    at/valid/d-uses-out at/valid/x-other-out
  touch at/built-here/a-package-out at/built-here/g-deep-out at/built-here/s-deep-dev \
    at/built-here/d-uses-out at/built-here/x-other-out
  printf '%s\n' "$store/a-package.drv" > at/derivers/a-package-out
  printf '%s\n' "$store/g-deep.drv" | tee at/derivers/g-deep-out > at/derivers/s-deep-dev
  printf '%s\n' "$store/f-gone.drv" > at/derivers/d-uses-out
  printf '%s\n' "$store/a-package.drv" > at/derivers/x-other-out
}

# Runs the script beside the stand-in share-built with the words given,
# keeping what it said, its exit and what the stand-ins were asked.
run() {
  status=0
  SHARE_BUILT_TEST=$PWD/at NIX_STORE_DIR=$store "$BASH" tool/built-again.sh "$@" \
    > said 2> errors || status=$?
  packed=''
  if [ -e at/packed ]; then packed=$(tr '\n' ' ' < at/packed); fi
  taken=''
  if [ -e at/taken ]; then taken=$(tr '\n' ' ' < at/taken); fi
  asked=''
  if [ -e at/asked-built ]; then asked=$(tr '\n' ' ' < at/asked-built); fi
  handed=''
  if [ -e at/handed-words ]; then handed=$(tr '\n' ' ' < at/handed-words); fi
}

# Fails with the third word unless the script exited $1 and its last
# line, said where a run that ends so says it, began with the second.
ends() {
  local where=said
  if [ "$1" != 0 ]; then where=errors; fi
  [ "$status" = "$1" ] || fail "built-again exited $status, not $1: $3"
  tail -n 1 "$where" | grep -q "^built-again: $2" || fail "$3"
}

# Three paths of two derivations are packed, each derivation once, in a
# folder made whole.
lay
run pack "$PWD/pack" "$store/s-deep-dev" "$store/a-package-out" "$store/g-deep-out"
ends 0 "packed what 3 paths were derived from, 3 derivations and 1 sources, 1 MiB, in $PWD/pack$" \
  "built-again didn't say what it packed for three paths of two derivations"
wanted="file://$PWD/pack.making/derived?compression=zstd $store/a-package.drv $store/g-deep.drv "
[ "$packed" = "$wanted" ] ||
  fail "nix wasn't asked to pack the two derivations, each once, beside the folder: $packed"
names=$(tr '\n' ' ' < pack/derivations)
[ "$names" = "$store/a-package.drv $store/g-deep.drv " ] ||
  fail "the pack doesn't name its two derivations: $names"
[ -d pack/derived ] && [ ! -e pack.making ] ||
  fail "the pack wasn't moved whole to its name, or left what it was made in"

# A pack is refused, and no folder left, for a path the store fetched,
# one it lacks, one whose derivation is gone, and one a derivation that
# doesn't make it is said to.
lay
run pack "$PWD/pack" "$store/a-package-out" "$store/b-fetched-out"
ends 1 "packed nothing: this store fetched $store/b-fetched-out and didn't build it" \
  "a path the store fetched was packed for"
run pack "$PWD/pack" "$store/y-lacking-out"
ends 1 "packed nothing: this store doesn't hold every path named$" \
  "a path the store lacks was packed for"
run pack "$PWD/pack" "$store/d-uses-out"
ends 1 "packed nothing: this store no longer holds what $store/d-uses-out was derived from" \
  "a path whose derivation is gone was packed for"
run pack "$PWD/pack" "$store/x-other-out"
ends 1 "packed nothing: this store no longer holds what $store/x-other-out was derived from" \
  "a path was packed for by a derivation that doesn't make it"
[ -z "$packed" ] || fail "nix was asked to pack for a path that was refused: $packed"
[ ! -e pack ] && [ ! -e pack.making ] || fail "a refused pack left a folder"

# A pack past the largest size is refused once it is packed, and what it
# holds past sixteen times that before nix is asked to pack it.
lay
printf '1048577\n' > at/pack-bytes
BUILT_AGAIN_LARGEST=1 run pack "$PWD/pack" "$store/a-package-out"
ends 1 "packed nothing: the pack is 2 MiB, past the 1 MiB one may be$" \
  "a pack a byte past its largest size wasn't refused"
[ ! -e pack ] && [ ! -e pack.making ] || fail "a pack past its size left a folder"
printf '1040000\n' > at/pack-bytes
BUILT_AGAIN_LARGEST=1 run pack "$PWD/pack" "$store/a-package-out"
ends 0 "packed what 1 paths were derived from, 2 derivations and 1 sources, 1 MiB, in" \
  "a pack within its largest size wasn't packed"
lay
printf '16777217\n' > at/sizes/e-source
BUILT_AGAIN_LARGEST=1 run pack "$PWD/pack" "$store/a-package-out"
ends 1 "packed nothing: what 1 paths were derived from holds 17 MiB, past sixteen times the 1 MiB" \
  "what a path was derived from, past sixteen times a pack's size, wasn't refused"
[ -z "$packed" ] || fail "nix was asked to pack what was past sixteen times the size: $packed"
touch at/copy-fails
run pack "$PWD/pack" "$store/g-deep-out"
ends 1 "packed nothing: nix didn't pack what 1 paths were derived from$" \
  "a pack nix failed wasn't said"
[ ! -e pack ] && [ ! -e pack.making ] || fail "a pack nix failed left a folder"

# A pack is taken, each derivation built whole, and share-built given
# the derivations and the command. A pack's derivations are named as a
# store names them, by the thirty-two letters of a hash.
package=$store/0123456789abcdfghijklmnpqrsvwxyz-package.drv
deep=$store/1123456789abcdfghijklmnpqrsvwxyz-deep.drv
missing=$store/2123456789abcdfghijklmnpqrsvwxyz-missing.drv
lay
mkdir -p pack/derived
printf '%s\n' "$package" "$deep" > pack/derivations
touch "at/valid/${package##*/}" "at/valid/${deep##*/}"
run build "$PWD/pack" -- push carried
ends 0 "built 2 derivations, and what they made is handed on$" \
  "built-again didn't say it built and handed on"
first=$(head -n 1 said)
[ "$first" = "share-built: handed on 2 of the named derivations' outputs this store \
built; closures asked in 0 s" ] || fail "built-again didn't say share-built's own line first"
[ "$taken" = "file://$PWD/pack/derived $package $deep " ] ||
  fail "nix wasn't asked to take the two derivations from the pack, and nothing else: $taken"
[ "$asked" = "$package^* $deep^* " ] ||
  fail "nix wasn't asked to build every output of the two derivations: $asked"
[ "$handed" = "--derived $package $deep -- push carried " ] ||
  fail "share-built wasn't given the derivations, then the command as it was given: $handed"

# What share-built found nothing left to hand on of is handed on already.
printf '%s\n' "share-built: handed on nothing: this store built nothing of the named \
derivations' that it hasn't handed on" > at/share-line
run build "$PWD/pack" -- push
ends 0 "built 2 derivations, and what they made is handed on$" \
  "outputs handed on before weren't taken as handed on"

# A line that says something was left, or the push failed, ends 1.
printf '%s\n' "share-built: handed on 1 of the named derivations' outputs this store built, \
leaving out 1 past 256 MiB; closures asked in 0 s" > at/share-line
run build "$PWD/pack" -- push
ends 1 "built 2 derivations, and not all they made is handed on" \
  "an output left out for its size was taken as handed on"
printf '%s\n' "share-built: handed on 0 of the named derivations' 2 outputs this store built; \
push ended 3, so the rest are dropped until a later run; closures asked in 0 s" > at/share-line
run build "$PWD/pack" -- push
ends 1 "built 2 derivations, and not all they made is handed on" \
  "a push that failed was taken as handed on"
rm at/share-line

# A build that fails still hands on what it built, and ends 1.
rm -f at/handed-words
touch at/build-fails
run build "$PWD/pack" -- push
ends 1 "not all of the 2 derivations built (nix build ended 1, within 7200 s)$" \
  "a build that failed wasn't said"
[ "$handed" = "--derived $package $deep -- push " ] ||
  fail "what a failed build did build wasn't handed on: $handed"
rm at/build-fails

# Nothing is taken or built where the sandbox can be left, or the pack
# names what is no derivation of this store: an output, a derivation
# under another folder, which nix would read as a flake to evaluate, or
# one named by no hash; and nothing built where nix took less than the
# pack names, or failed to take it.
rm -f at/taken at/asked-built at/handed-words
printf 'relaxed\n' > at/sandbox
run build "$PWD/pack" -- push
ends 1 "built nothing: this machine's nix has sandbox = relaxed, not true" \
  "a machine whose sandbox a derivation can leave built"
rm at/sandbox
for other in "$store/a-package-out" "$PWD/pack/${package##*/}" "$store/a-package.drv" \
  "$store/sub/${package##*/}"; do
  printf '%s\n' "$package" "$other" > pack/derivations
  run build "$PWD/pack" -- push
  ends 1 "built nothing: $PWD/pack/derivations names something that is no derivation of" \
    "a pack naming $other, which is no derivation of this store, was built"
  [ -z "$taken$asked$handed" ] ||
    fail "something was taken, built or handed on from a refused pack: $taken$asked$handed"
done
printf '%s\n' "$package" "$missing" > pack/derivations
run build "$PWD/pack" -- push
ends 1 "built nothing: the pack didn't bring $missing$" \
  "a derivation the pack didn't bring wasn't said"
touch at/take-fails
run build "$PWD/pack" -- push
ends 1 "built nothing: nix didn't take the pack" "a pack nix refused was built"
[ -z "$asked$handed" ] ||
  fail "something was built or handed on that nix didn't take: $asked$handed"

run pack "$PWD/pack" "$store/a-package-out"
[ "$status" = 64 ] || fail "built-again exited $status, not 64, given a pack that stands already"
run pack "$PWD/new"
[ "$status" = 64 ] || fail "built-again exited $status, not 64, given no path to pack for"
run pack "$PWD/new" "$store/a-package.drv"
[ "$status" = 64 ] || fail "built-again exited $status, not 64, given a derivation to pack for"
run pack new "$store/a-package-out"
[ "$status" = 64 ] || fail "built-again exited $status, not 64, given a folder not named from /"
BUILT_AGAIN_PATHS=1 run pack "$PWD/new" "$store/a-package-out" "$store/g-deep-out"
[ "$status" = 64 ] || fail "built-again exited $status, not 64, given more paths than it packs for"
BUILT_AGAIN_LARGEST=0 run pack "$PWD/new" "$store/a-package-out"
[ "$status" = 64 ] || fail "built-again exited $status, not 64, given a largest size of nothing"
run build "$PWD/pack" push
[ "$status" = 64 ] || fail "built-again exited $status, not 64, with no -- before the command"
run build "$PWD/pack" --
[ "$status" = 64 ] || fail "built-again exited $status, not 64, with no command after --"
run build "$PWD/new" -- push
[ "$status" = 64 ] || fail "built-again exited $status, not 64, given a folder that is no pack"
run carry "$PWD/pack"
[ "$status" = 64 ] || fail "built-again exited $status, not 64, given a word that is no verb"
