#!/usr/bin/env bash
# Proves an account that says one of pi's packages follows a ref tells
# pi-packages that ref of that package and of no other, and that an
# account that says none tells it of none, so every package there goes
# on taking its branch's head.
#
# Usage: a-package-follows-the-ref-it-is-told.sh EXECSTART KEY REF PLAIN
#   EXECSTART  the service's command, which names its config file
#   KEY        the place under the root the following package is kept at
#   REF        the ref it must be told to follow
#   PLAIN      the service's command in an account that says no ref
set -euo pipefail
# A failure inside a command substitution, such as jq's, stops the check
# too, rather than passing an empty value along.
shopt -s inherit_errexit

start=$1
key=$2
ref=$3
plain=$4

# The config file a service's command names.
config_of() {
  local found
  found=$(grep -o '/nix/store/[^ ]*-pi-packages.json' <<<"$1" || true)
  if [ -z "$found" ]; then
    echo "the service names no pi-packages config in its command: $1" >&2
    exit 1
  fi
  printf '%s\n' "$found"
}

config=$(config_of "$start")
told=$(jq -r --arg key "$key" '.packages[] | select(.key == $key) | .follows // "no ref"' "$config")
if [ "$told" != "$ref" ]; then
  echo "pi-packages is told ${told:-of no package} for the package kept at $key to follow, not $ref"
  exit 1
fi

others=$(jq -c --arg key "$key" '[.packages[] | select(.key != $key) | select(has("follows"))]' "$config")
if [ "$others" != "[]" ]; then
  echo "pi-packages is told a ref for packages the account named none for: $others"
  exit 1
fi

unsaid=$(config_of "$plain")
unasked=$(jq -c '[.packages[] | select(has("follows"))]' "$unsaid")
if [ "$unasked" != "[]" ]; then
  echo "pi-packages is told a ref in an account that says none: $unasked"
  exit 1
fi
