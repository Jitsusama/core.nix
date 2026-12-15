# shellcheck shell=bash
# share-built's test: over a stand-in store it hands on, once, the outputs
# the store built itself of what another of a main's checks builds on,
# through a derivation between as well, and of what lies beneath them that
# the record doesn't name, leaving out and counting one past its largest
# size; passes over a part its push
# fails and stops at its bound, ending 0 and handing the rest on at the
# next run; builds first, for a keeper, what the store lacks, and hands
# on what a failed build did build; and ends 0 with one line where no
# record is kept or the store can't be asked.
#
#   bash share-built-test.sh SHARE-BUILT
set -euo pipefail
script=$1
main=0123456789abcdef0123456789abcdef01234567
short=0123456789ab

fail() {
  printf '%s\n' "$1" "share-built said:" >&2
  sed 's/^/  /' said errors >&2
  exit 1
}

# The stand-ins for nix-store, nix and the push, which read how the store
# stands from the folder SHARE_BUILT_TEST names. Each is run by the bash
# that runs this, since a check's build holds no /usr/bin/env, and each
# fails as the real one does when asked of a path the store lacks.
mkdir bin
printf '#!%s\n' "$BASH" | tee bin/nix-store bin/nix > bin/push
cat >> bin/nix-store << 'EOF'
set -euo pipefail
at=$SHARE_BUILT_TEST
if [ -e "$at/store-fails" ]; then exit 1; fi
# Says what the derivation $1 refers to, and all that refers to in turn.
beneath() {
  local path
  [ -f "$1" ]
  printf '%s\n' "$1"
  if [ ! -e "$at/references/${1##*/}" ]; then return; fi
  while IFS= read -r path; do
    if [[ $path == *.drv ]]; then beneath "$path"; fi
  done < "$at/references/${1##*/}"
}
case "$1 ${2:-}" in
'--query --references')
  shift 2
  for path in "$@"; do
    [ -f "$path" ]
    if [ -e "$at/references/${path##*/}" ]; then cat "$at/references/${path##*/}"; fi
  done
  ;;
'--query --requisites')
  shift 2
  for path in "$@"; do beneath "$path"; done
  ;;
'--query --outputs')
  shift 2
  for path in "$@"; do
    [ -f "$path" ]
    printf '%s\n' "${path%.drv}-out"
  done
  ;;
'--check-validity --print-invalid')
  shift 3
  for path in "$@"; do
    if [ ! -e "$at/valid/${path##*/}" ]; then printf '%s\n' "$path"; fi
  done
  ;;
*) exit 2 ;;
esac
EOF
cat >> bin/nix << 'EOF'
set -euo pipefail
at=$SHARE_BUILT_TEST
case "$1 $2" in
'path-info --sigs' | 'path-info --size')
  # Asked for sizes too, each path's bytes stand between it and its
  # signatures, as nix prints them: what a file under sizes says, and
  # 1000 where none does.
  sized=''
  shift
  while [[ ${1:-} == --* ]]; do
    if [ "$1" = --size ]; then sized=yes; fi
    shift
  done
  for path in "$@"; do
    [ -e "$at/valid/${path##*/}" ]
    printf '%s' "$path"
    if [ -n "$sized" ]; then
      bytes=1000
      if [ -e "$at/sizes/${path##*/}" ]; then bytes=$(< "$at/sizes/${path##*/}"); fi
      printf '\t%s' "$bytes"
    fi
    if [ -e "$at/built-here/${path##*/}" ]; then
      printf '\tultimate\n'
    else
      printf '\tcache.example-1:signed\n'
    fi
  done
  ;;
'build --no-link')
  shift 3
  printf '%s\n' "$@" >> "$at/asked-built"
  for word in "$@"; do
    output=${word%.drv^\*}-out
    if [ -e "$at/build-fails" ] && [[ $output == *c-lacking-out ]]; then continue; fi
    if [ ! -e "$at/valid/${output##*/}" ]; then
      touch "$at/valid/${output##*/}" "$at/built-here/${output##*/}"
    fi
  done
  if [ -e "$at/build-fails" ]; then exit 1; fi
  ;;
*) exit 2 ;;
esac
EOF
cat >> bin/push << 'EOF'
set -euo pipefail
at=$SHARE_BUILT_TEST
# A push slower than the 1 s its case bounds it to, ended at the bound:
# the 5 s only has to outlast that, and no run waits them out.
if [ -e "$at/push-sleeps" ]; then sleep 5; fi
if [ -e "$at/push-fails" ]; then exit 3; fi
if [ -e "$at/push-refuses" ]; then
  for path in "$@"; do
    if [[ $path == *"$(< "$at/push-refuses")" ]]; then exit 3; fi
  done
fi
printf '%s\n' "$@" >> "$at/pushed"
EOF
chmod +x bin/nix-store bin/nix bin/push
PATH=$PWD/bin:$PATH
store=$PWD/store

# Lays the store anew: a check, built here, that builds on three packages,
# one built here, one fetched and one the store lacks, and on a derivation
# the record doesn't name that builds on a fourth, built here; nothing
# builds on the check. The record names a sixth whose file is gone.
lay() {
  rm -rf at state cache store
  mkdir -p at/references at/valid at/built-here "cache/changed-checks" store
  touch store/a-package.drv store/b-fetched.drv store/c-lacking.drv store/d-uses.drv \
    store/g-deep.drv store/h-between.drv
  printf '%s\n' "$store/a-package.drv" "$store/b-fetched.drv" "$store/c-lacking.drv" \
    "$store/h-between.drv" "$store/e-source" > at/references/d-uses.drv
  printf '%s\n' "$store/g-deep.drv" > at/references/h-between.drv
  touch at/valid/a-package-out at/valid/b-fetched-out at/valid/d-uses-out at/valid/g-deep-out
  touch at/built-here/a-package-out at/built-here/d-uses-out at/built-here/g-deep-out
  printf '{"a":"%s","b":"%s","c":"%s","d":"%s","f":"%s","g":"%s"}\n' "$store/a-package.drv" \
    "$store/b-fetched.drv" "$store/c-lacking.drv" "$store/d-uses.drv" \
    "$store/f-gone.drv" "$store/g-deep.drv" > "cache/changed-checks/$main-x86_64-linux.json"
}

# Lays beneath the derivation between, which the record doesn't name,
# three more it doesn't name: one built here, one fetched, and one built
# here of a byte past 256 MiB.
deeper() {
  mkdir -p at/sizes
  touch store/i-unnamed.drv store/j-large.drv store/k-unnamed-fetched.drv
  printf '%s\n' "$store/g-deep.drv" "$store/i-unnamed.drv" "$store/j-large.drv" \
    "$store/k-unnamed-fetched.drv" > at/references/h-between.drv
  touch at/valid/i-unnamed-out at/valid/j-large-out at/valid/k-unnamed-fetched-out
  touch at/built-here/i-unnamed-out at/built-here/j-large-out
  printf '268435457\n' > at/sizes/j-large-out
  printf '268435456\n' > at/sizes/i-unnamed-out
}

# Runs share-built with the words given, keeping what it said, its exit
# and what the stand-ins were handed.
run() {
  status=0
  SHARE_BUILT_TEST=$PWD/at XDG_CACHE_HOME=$PWD/cache XDG_STATE_HOME=$PWD/state \
    "$BASH" "$script" "$@" > said 2> errors || status=$?
  lines=$(wc -l < said)
  pushed=''
  if [ -e at/pushed ]; then pushed=$(tr '\n' ' ' < at/pushed); fi
  asked=''
  if [ -e at/asked-built ]; then asked=$(sort at/asked-built | tr '\n' ' '); fi
}

# Fails with the third word unless share-built exited $1 and said one
# line, which began with the second.
says() {
  [ "$status" = "$1" ] || fail "share-built exited $status, not $1: $3"
  [ "$lines" = 1 ] || fail "share-built said $lines lines, not one: $3"
  grep -q "^share-built: $2" said || fail "$3"
}

lay
run "$main" -- push carried
says 0 "handed on 2 of $short's outputs this store built$" \
  "share-built didn't say the two outputs it handed on"
[ "$pushed" = "carried $store/a-package-out $store/g-deep-out " ] ||
  fail "the push wasn't given its own words, then the two packages built here: $pushed"
[ -z "$asked" ] || fail "share-built built something where --build wasn't asked: $asked"

run "$main" -- push carried
says 0 "handed on nothing: this store built nothing of $short's that it hasn't handed on$" \
  "share-built didn't say it had nothing new"
[ "$pushed" = "carried $store/a-package-out $store/g-deep-out " ] ||
  fail "an output handed on before was handed on again: $pushed"

lay
deeper
run "$main" -- push
says 0 "handed on 3 of $short's outputs this store built, leaving out 1 past 256 MiB$" \
  "share-built didn't say the three it handed on, one unnamed, and the one it left out"
[ "$pushed" = "$store/a-package-out $store/g-deep-out $store/i-unnamed-out " ] ||
  fail "what lies beneath unnamed and built here wasn't handed on with the two named: $pushed"
run "$main" -- push
says 0 "handed on nothing: this store built nothing of $short's that it hasn't handed on, \
leaving out 1 past 256 MiB$" \
  "share-built didn't say again the one it leaves out, with nothing new to hand on"
SHARE_BUILT_LARGEST=257 run "$main" -- push
says 0 "handed on 1 of $short's outputs this store built$" \
  "an output no larger than the size a caller set wasn't handed on"

lay
deeper
run --build "$main" -- push
wanted="$store/a-package.drv^* $store/b-fetched.drv^* $store/c-lacking.drv^* "
[ "$asked" = "$wanted$store/g-deep.drv^* " ] ||
  fail "--build asked nix for more than the four the record names: $asked"

lay
touch at/push-fails
run "$main" -- push
says 0 "handed on 0 of $short's 2 outputs this store built; push ended 3, so the rest are dropped" \
  "share-built didn't say the push failed and what was dropped"
rm at/push-fails
run "$main" -- push
says 0 "handed on 2 of $short's outputs this store built$" \
  "the outputs a failed push dropped weren't handed on by the next run"

lay
touch at/push-sleeps
SHARE_BUILT_WITHIN=1 run "$main" -- push
says 0 "handed on 0 of $short's 2 outputs this store built; push didn't end within 1 s, so the" \
  "share-built didn't say the push ran past its bound"
[ -z "$pushed" ] || fail "a push ended at its bound still carried: $pushed"
rm at/push-sleeps
run "$main" -- push
says 0 "handed on 2 of $short's outputs this store built$" \
  "the outputs a push dropped at its bound weren't handed on by the next run"

lay
printf 'c-lacking-out\n' > at/push-refuses
SHARE_BUILT_AT_ONCE=1 run --build "$main" -- push
says 0 "handed on 2 of $short's 3 outputs this store built; push ended 3, so the rest are dropped" \
  "share-built didn't say the parts it handed on and the part it dropped"
wanted="$store/a-package.drv^* $store/b-fetched.drv^* $store/c-lacking.drv^* "
[ "$asked" = "$wanted$store/g-deep.drv^* " ] ||
  fail "--build didn't ask nix for the four another builds on, and those alone: $asked"
[ "$pushed" = "$store/a-package-out $store/g-deep-out " ] ||
  fail "the parts beside the one the push failed weren't each carried alone: $pushed"
rm at/push-refuses
run "$main" -- push
says 0 "handed on 1 of $short's outputs this store built$" \
  "the part a failed push dropped wasn't handed on, alone, by the next run"
[ "$pushed" = "$store/a-package-out $store/g-deep-out $store/c-lacking-out " ] ||
  fail "a part carried before was handed on again, or the dropped part wasn't: $pushed"

lay
touch at/build-fails
run --build "$main" -- push
says 0 "handed on 2 of $short's outputs this store built$" \
  "share-built didn't hand on what a build that failed in part did build"
grep -q "^share-built: not all of $short built (nix build ended 1)" errors ||
  fail "share-built didn't say, beside its line, that the build failed"

lay
run 89abcdef0123456789abcdef0123456789abcdef -- push
says 0 "handed on nothing: no record of 89abcdef0123's x86_64-linux checks" \
  "share-built didn't say no record is kept"

touch at/store-fails
run "$main" -- push
says 0 "handed on nothing: a step of its own ended [0-9]* at line [0-9]*$" \
  "share-built didn't say a step of its own failed"

run "$main" push
[ "$status" = 64 ] || fail "share-built exited $status, not 64, with no -- before the command"
run main -- push
[ "$status" = 64 ] || fail "share-built exited $status, not 64, for a commit not named whole"
SHARE_BUILT_AT_ONCE=0 run "$main" -- push
[ "$status" = 64 ] || fail "share-built exited $status, not 64, asked to hand on none at once"
SHARE_BUILT_LARGEST=large run "$main" -- push
[ "$status" = 64 ] || fail "share-built exited $status, not 64, given a largest size that is no number"
