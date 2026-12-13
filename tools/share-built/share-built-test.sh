# shellcheck shell=bash
# share-built's test: over a stand-in store it hands on the one output the
# store built itself that another derivation builds on, once; says and
# drops a push that fails or runs past its bound, ending 0; builds first,
# for a keeper, what the record's derivations build on and the store lacks;
# and ends 0 with a line where no record is kept or the store can't be asked.
#
#   bash share-built-test.sh SHARE-BUILT
set -euo pipefail
script=$1
main=0123456789abcdef0123456789abcdef01234567
short=0123456789ab

fail() {
  printf '%s\n' "$1" "share-built said:" >&2
  sed 's/^/  /' said >&2
  exit 1
}

# The stand-ins for nix-store, nix and the push, which read how the store
# stands from the folder SHARE_BUILT_TEST names. Each is run by the bash
# that runs this, since a check's build holds no /usr/bin/env.
mkdir bin
printf '#!%s\n' "$BASH" | tee bin/nix-store bin/nix > bin/push
cat >> bin/nix-store << 'EOF'
set -euo pipefail
at=$SHARE_BUILT_TEST
if [ -e "$at/store-fails" ]; then exit 1; fi
listed() { if [ -e "$at/$1/${2##*/}" ]; then cat "$at/$1/${2##*/}"; fi; }
case "$1 ${2:-}" in
'--query --references')
  shift 2
  for path in "$@"; do listed references "$path"; done
  ;;
'--query --requisites')
  shift 2
  for path in "$@"; do
    printf '%s\n' "$path"
    listed references "$path"
  done
  ;;
'--query --outputs')
  shift 2
  for path in "$@"; do printf '%s\n' "${path%.drv}-out"; done
  ;;
'--query --deriver') printf '%s\n' "${3%-out}.drv" ;;
'--query --referrers') listed referrers "$3" ;;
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
'path-info --sigs')
  shift 2
  for path in "$@"; do
    if [ -e "$at/built-here/${path##*/}" ]; then
      printf '%s\tultimate\n' "$path"
    else
      printf '%s\tcache.example-1:signed\n' "$path"
    fi
  done
  ;;
'build --no-link')
  shift 3
  printf '%s\n' "$@" >> "$at/asked-built"
  for word in "$@"; do
    output=${word%.drv^\*}-out
    if [ ! -e "$at/valid/${output##*/}" ]; then
      touch "$at/valid/${output##*/}" "$at/built-here/${output##*/}"
    fi
  done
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
printf '%s\n' "$@" >> "$at/pushed"
EOF
chmod +x bin/nix-store bin/nix bin/push
PATH=$PWD/bin:$PATH
store=$PWD/store

# Lays the store anew: a package another check builds on, built here; one
# such that was fetched; one the store lacks; the check that builds on all
# three, built here, which nothing builds on; and one whose file is gone.
lay() {
  rm -rf at state cache store
  mkdir -p at/references at/referrers at/valid at/built-here "cache/changed-checks" store
  touch store/a-package.drv store/b-fetched.drv store/c-lacking.drv store/d-uses.drv
  printf '%s\n' "$store/a-package.drv" "$store/b-fetched.drv" "$store/c-lacking.drv" \
    "$store/e-source" > at/references/d-uses.drv
  printf '%s\n' "$store/d-uses.drv" | tee at/referrers/a-package.drv \
    at/referrers/b-fetched.drv > at/referrers/c-lacking.drv
  touch at/valid/a-package-out at/valid/b-fetched-out at/valid/d-uses-out
  touch at/built-here/a-package-out at/built-here/d-uses-out
  printf '{"a":"%s","b":"%s","c":"%s","d":"%s","f":"%s"}\n' "$store/a-package.drv" \
    "$store/b-fetched.drv" "$store/c-lacking.drv" "$store/d-uses.drv" \
    "$store/f-gone.drv" > "cache/changed-checks/$main-x86_64-linux.json"
}

# Runs share-built with the words given, keeping what it said, its exit
# and what the stand-ins were handed.
run() {
  status=0
  SHARE_BUILT_TEST=$PWD/at XDG_CACHE_HOME=$PWD/cache XDG_STATE_HOME=$PWD/state \
    "$BASH" "$script" "$@" > said 2>&1 || status=$?
  pushed=''
  if [ -e at/pushed ]; then pushed=$(tr '\n' ' ' < at/pushed); fi
  asked=''
  if [ -e at/asked-built ]; then asked=$(sort at/asked-built | tr '\n' ' '); fi
}

# Fails with the second word unless share-built's line began with the first.
says() {
  grep -q "^share-built: $1" said || fail "$2"
}

lay
run "$main" -- push carried
[ "$status" = 0 ] || fail "share-built exited $status after a push that carried all"
says "handed on 1 of $short's outputs this store built$" \
  "share-built didn't say the one output it handed on"
[ "$pushed" = "carried $store/a-package-out " ] ||
  fail "the push wasn't given its own words, then the one package built here: $pushed"
[ -z "$asked" ] || fail "share-built built something where --build wasn't asked: $asked"

run "$main" -- push carried
[ "$status" = 0 ] || fail "share-built exited $status with nothing new to hand on"
says "handed on nothing: this store built nothing of $short's that it hasn't handed on$" \
  "share-built didn't say it had nothing new"
[ "$pushed" = "carried $store/a-package-out " ] ||
  fail "an output handed on before was handed on again: $pushed"

lay
touch at/push-fails
run "$main" -- push
[ "$status" = 0 ] || fail "share-built exited $status, not 0, when the push failed"
says "handed on nothing: push ended 3, so $short's 1 outputs are dropped$" \
  "share-built didn't say the push failed and what was dropped"
rm at/push-fails
run "$main" -- push
says "handed on 1 of $short's outputs this store built$" \
  "an output a failed push dropped wasn't handed on by the next run"

lay
touch at/push-sleeps
SHARE_BUILT_WITHIN=1 run "$main" -- push
[ "$status" = 0 ] || fail "share-built exited $status, not 0, when the push ran past its bound"
says "handed on nothing: push didn't end within 1 s, so $short's 1 are dropped$" \
  "share-built didn't say the push ran past its bound"
[ -z "$pushed" ] || fail "a push ended at its bound still carried: $pushed"

lay
run --build "$main" -- push
[ "$status" = 0 ] || fail "share-built --build exited $status"
[ "$asked" = "$store/a-package.drv^* $store/b-fetched.drv^* $store/c-lacking.drv^* " ] ||
  fail "--build didn't ask nix for the three the check builds on, and those alone: $asked"
[ "$pushed" = "$store/a-package-out $store/c-lacking-out " ] ||
  fail "--build didn't hand on what was built here and what it built: $pushed"
says "handed on 2 of $short's outputs this store built$" \
  "share-built --build didn't say the two it handed on"

lay
run 89abcdef0123456789abcdef0123456789abcdef -- push
[ "$status" = 0 ] || fail "share-built exited $status, not 0, where no record is kept"
says "handed on nothing: no record of 89abcdef0123's x86_64-linux checks" \
  "share-built didn't say no record is kept"

touch at/store-fails
run "$main" -- push
[ "$status" = 0 ] || fail "share-built exited $status, not 0, where the store couldn't be asked"
says "handed on nothing: a step of its own ended [0-9]* at line [0-9]*$" \
  "share-built didn't say a step of its own failed"

run "$main" push
[ "$status" = 64 ] || fail "share-built exited $status, not 64, with no -- before the command"
run main -- push
[ "$status" = 64 ] || fail "share-built exited $status, not 64, for a commit not named whole"
