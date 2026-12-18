#!/usr/bin/env bash
# Proves an account that guards one of pi's packages tells pi-packages
# that guard of that package and of no other, in a shape the program
# itself reads, and that an account that guards none tells it of none,
# so every swap there goes unasked as before.
#
# Usage: a-package-is-guarded-as-it-is-told.sh EXECSTART KEY GUARD PLAIN PROGRAM
#   EXECSTART  the service's command, which names its config file
#   KEY        the place under the root the guarded package is kept at
#   GUARD      the guard it must be told, as JSON
#   PLAIN      the service's command in an account that guards none
#   PROGRAM    pi-packages, which must read the config it is given
set -euo pipefail
# A failure inside a command substitution, such as jq's, stops the check
# too, rather than passing an empty value along.
shopt -s inherit_errexit

key=$2
guard=$3
program=$5

# The config file each service's command names, the guarded account's
# first.
configs=()
for start in "$1" "$4"; do
  found=$(grep -o '/nix/store/[^ ]*-pi-packages.json' <<< "${start}" || true)
  if [[ -z ${found} ]]; then
    echo "the service names no pi-packages config in its command: ${start}" >&2
    exit 1
  fi
  configs+=("${found}")
done
config=${configs[0]}
unsaid=${configs[1]}

told=$(jq -cS --arg key "${key}" \
  '.packages[] | select(.key == $key) | .guard // "no guard"' "${config}")
wanted=$(jq -cS . <<< "${guard}")
if [[ ${told} != "${wanted}" ]]; then
  echo "pi-packages is told ${told:-of no package} for the package kept at ${key}, not ${wanted}"
  exit 1
fi

others=$(jq -c --arg key "${key}" \
  '[.packages[] | select(.key != $key) | select(has("guard"))]' "${config}")
if [[ ${others} != "[]" ]]; then
  echo "pi-packages is told a guard for packages the account guarded none of: ${others}"
  exit 1
fi

unasked=$(jq -c '[.packages[] | select(has("guard"))]' "${unsaid}")
if [[ ${unasked} != "[]" ]]; then
  echo "pi-packages is told a guard in an account that guards none: ${unasked}"
  exit 1
fi

# The program refuses a guard it can't read whole as it reads its
# settings, before it asks anything of a package.
if ! said=$(HOME=${PWD} "${program}" --config "${config}" status 2>&1); then
  echo "pi-packages doesn't read the settings the account's guard is written in: ${said}"
  exit 1
fi
