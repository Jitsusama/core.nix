#!/usr/bin/env bash
# Proves an account that says one of pi's packages is a folder of another
# repository tells pi-packages to fetch that repository, install that
# folder and keep it under the package's own name, so the link pi was
# given, and every pi following it, stays where it was.
#
# Usage: a-folder-keeps-its-packages-place.sh EXECSTART URL FOLDER KEY
#   EXECSTART  the service's command, which names its config file
#   URL        where the package must be fetched from
#   FOLDER     the folder of that repository that is the package
#   KEY        the place under the root the package must be kept at
set -euo pipefail
# A failure inside a command substitution, such as jq's, stops the check
# too, rather than passing an empty value along.
shopt -s inherit_errexit

start=$1
url=$2
folder=$3
key=$4

config=$(grep -o '/nix/store/[^ ]*-pi-packages.json' <<<"$start" || true)
if [ -z "$config" ]; then
  echo "the service names no pi-packages config in its command: $start"
  exit 1
fi

told=$(jq -cS --arg key "$key" '.packages[] | select(.key == $key)' "$config")
wanted=$(jq -cSn --arg url "$url" --arg folder "$folder" --arg key "$key" \
  '{url: $url, key: $key, folder: $folder}')
if [ "$told" != "$wanted" ]; then
  echo "pi-packages is told ${told:-nothing} of the package kept at $key, not $wanted"
  exit 1
fi

# Every other package is kept under its own name too, and is no folder.
others=$(jq -c --arg key "$key" \
  '[.packages[] | select(.key != $key) | select(has("folder") or (.url != "https://\(.key)"))]' \
  "$config")
if [ "$others" != "[]" ]; then
  echo "pi-packages is told of packages that aren't whole repositories under their own names: $others"
  exit 1
fi
