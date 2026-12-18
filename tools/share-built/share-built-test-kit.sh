# shellcheck shell=bash
# What share-built's two tests and built-again's share, sourced by each
# from beside it: how a case fails, whether a run said its one line, and
# the stand-in for nix-store. Each test keeps what a run said in the
# files said and errors, and its exit in status.

# A run's exit, which each test's run sets before says reads it.
status=0

fail() {
  printf '%s\n' "$1" "the run said:" >&2
  sed 's/^/  /' said errors >&2
  exit 1
}

# Fails with the third word unless share-built exited $1 and said one
# line, which began with the second.
says() {
  local lines
  lines=$(wc -l < said)
  [ "$status" = "$1" ] || fail "share-built exited $status, not $1: $3"
  [ "$lines" = 1 ] || fail "share-built said $lines lines, not one: $3"
  grep -q "^share-built: $2" said || fail "$3"
}

# Writes the stand-in for nix-store into the folder bin, which reads how
# the store stands from the folder SHARE_BUILT_TEST names. It is run by
# the bash that runs the test, since a check's build holds no
# /usr/bin/env, and fails as the real one does when asked of a path the
# store lacks.
store_stands_in() {
  printf '#!%s\n' "$BASH" > bin/nix-store
  cat >> bin/nix-store << 'EOF'
set -euo pipefail
at=$SHARE_BUILT_TEST
if [ -e "$at/store-fails" ]; then exit 1; fi
# Says what the derivation $1 refers to, and all that refers to in turn,
# a source among it as the store says one.
beneath() {
  local path
  [ -f "$1" ]
  printf '%s\n' "$1"
  if [ ! -e "$at/references/${1##*/}" ]; then return; fi
  while IFS= read -r path; do
    if [[ $path == *.drv ]]; then beneath "$path"; else printf '%s\n' "$path"; fi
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
  if [ -e "$at/requisites-fail" ]; then exit 1; fi
  for path in "$@"; do beneath "$path"; done
  ;;
'--query --outputs')
  # Each derivation's output, and any more a file under makes says it
  # makes: the store names an output with a hash of its own, so none
  # opens as its derivation does.
  shift 2
  for path in "$@"; do
    [ -f "$path" ]
    printf '%s\n' "${path%.drv}-out"
    if [ -e "$at/makes/${path##*/}" ]; then cat "$at/makes/${path##*/}"; fi
  done
  ;;
'--query --deriver')
  # The derivation a file under derivers says made the path, and what
  # the store says of a path nothing here built where none does.
  shift 2
  for path in "$@"; do
    if [ -e "$at/derivers/${path##*/}" ]; then
      cat "$at/derivers/${path##*/}"
    else
      printf 'unknown-deriver\n'
    fi
  done
  ;;
'--check-validity --print-invalid')
  shift 3
  for path in "$@"; do
    if [ ! -e "$at/valid/${path##*/}" ]; then printf '%s\n' "$path"; fi
  done
  ;;
'--query --referrers-closure')
  # Each path asked of and every output that refers to it, itself or
  # through another, as a file under refers says each one does.
  shift 2
  if [ -e "$at/closures-fail" ]; then exit 1; fi
  refers() {
    local path
    if [ ! -e "$at/refers/${1##*/}" ]; then return; fi
    while IFS= read -r path; do
      printf '%s\n' "$path"
      refers "$path"
    done < "$at/refers/${1##*/}"
  }
  for path in "$@"; do
    [ -e "$at/valid/${path##*/}" ]
    printf '%s\n' "$path"
    if [ ! -d "$at/refers" ]; then continue; fi
    for referrer in "$at"/refers/*; do
      if refers "$referrer" | grep -qxF "$path"; then
        printf '%s\n' "${path%/*}/${referrer##*/}"
      fi
    done
  done
  ;;
*) exit 2 ;;
esac
EOF
  chmod +x bin/nix-store
}
