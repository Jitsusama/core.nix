# shellcheck shell=bash
# shellcheck disable=SC2310 # exempted and from_its_top are tests, read in a condition.
# Fails on a doc naming a file or folder that isn't there: a relative link or
# reference definition in any markdown file, read from the file's own folder,
# or a backticked path from one of the tree's top folders, read from the root
# or the file's folder, or the top of a crate or a Node package it lies in: a
# crate's docs say its paths from the crate's own top, and of a workspace's
# member from the workspace's too, and a package's from the folder that holds
# its package.json. A link to an address, a scheme and `://`, or to a
# mailbox, names no file and is passed by. What follows a `#` is a place on
# a page and no part of the path that is looked for. Which of those places the doc meant isn't known, so
# a path gone from one passes while another holds one of that name. Where a
# folder of check descriptions is named, each .nix file in it is read for its
# backticked paths too, whole and not for links: it is prose in a file of
# Nix, which names what a markdown file would. A mention
# that names something deliberately absent (an example, a path in another
# project's tree) is listed in the exemptions file as `file path`, the path as
# the doc writes it, and a stale exemption fails too, so the list only shrinks.
# A made-up tree shows each of these read and refused
# (docs-name-what-exists-test.sh).
# usage: docs-name-what-exists.sh <tree> <exemptions, one `file path` a line>
#   [the folder of check descriptions, from the tree's top]
set -euo pipefail

fail() {
  echo "$*" >&2
  exit 1
}

tree=$1
exempt=$2
descriptions=${3:-}
[ -d "$tree" ] || fail "no tree at $tree"
[ -f "$exempt" ] || fail "no exemptions at $exempt"
cd "$tree"
# The folder is held as it is walked below, from the tree's top: one named
# from anywhere else is there and would be walked as nothing.
[ -z "$descriptions" ] || [ -d "./${descriptions%/}" ] ||
  fail "no descriptions at $tree/$descriptions, a folder named from the tree's top"

missing=()
named=()

# The tree's own top folders, so a path is read as one only where the
# repository has a folder by that name, whichever repository it is.
tops=$(find . -mindepth 1 -maxdepth 1 -type d -not -name .git -printf '%f\n' |
  sed 's/\./\\./g' | sort | paste -sd '|')
[ -n "$tops" ] || fail "no folders in $tree"

# What opens a link to an address or a mailbox, which names no file.
address='^([A-Za-z][A-Za-z0-9+.-]*://|mailto:)'

# Whether a mention in a file is exempt, and if so, that it was seen.
exempted() {
  grep -qxF "$1 $2" "$exempt" || return 1
  named+=("$1 $2")
}

# Whether the path given second lies at the top of a crate or a package
# the folder given first lies in: any folder from it up to the root that
# holds a Cargo.toml or a package.json, so a doc in a workspace's member
# is read from the member's top and from the workspace's.
from_its_top() {
  local above=$1
  while [ "$above" != . ]; do
    if [ -e "$above/Cargo.toml" ] || [ -e "$above/package.json" ]; then
      [ ! -e "$above/$2" ] || return 0
    fi
    above=$(dirname "$above")
  done
  return 1
}

docs=$(find . -name '*.md' -not -path './.git/*' | sort)
if [ -n "$descriptions" ]; then
  # Only those holding a backtick are read on: a folder holds a file for
  # each check, and reading each of core's took the check half a minute.
  # grep fails where none holds one, which is no fault.
  docs+=$'\n'$({ find "./${descriptions%/}" -maxdepth 1 -name '*.nix' -type f \
    -exec grep -lF '`' {} + || true; } | sort)
fi
while IFS= read -r file; do
  [ -n "$file" ] || continue
  file=${file#./}
  dir=$(dirname "$file")
  if [ "${file%.nix}" != "$file" ]; then
    # A description has no code blocks and no links: it is read whole,
    # for its paths alone.
    prose=$(<"$file")
    linked=
  else
    # Code blocks are examples, so only prose is read.
    prose=$(awk '/^(```|~~~)/ { fenced = !fenced; next } !fenced' "$file")
    linked=$prose
  fi
  while IFS= read -r target; do
    [ -n "$target" ] || continue
    [ -e "$dir/$target" ] || exempted "$file" "$target" || missing+=("$file: ($target)")
  done < <(
    {
      # An inline link is read whole before an address is told from a
      # path, and only a path is cut at a colon: cut first, an address
      # was left as its scheme alone and looked for as a file.
      grep -oE '\]\([^)# ]+' <<<"$linked" | sed 's/^](//' |
        grep -vE "$address" | sed 's/:.*//' || true
      grep -E '^\[[^]]+\]: ' <<<"$linked" | awk '{ print $2 }' | sed 's/#.*//' |
        grep -vE "$address" || true
    }
  )
  while IFS= read -r path; do
    [ -n "$path" ] || continue
    path=${path%/}
    # Looked for without the place on its page, and exempted and named
    # with it, as the doc writes it.
    there=${path%%#*}
    there=${there%/}
    [ -e "$there" ] || [ -e "$dir/$there" ] || from_its_top "$dir" "$there" ||
      exempted "$file" "$path" || missing+=("$file: \`$path\`")
  done < <(
    # The backticks are markdown's, matched as they're written.
    # shellcheck disable=SC2016
    grep -oE '`('"$tops"')/[^` *<>{}]+`' <<<"$prose" |
      tr -d '`' | sed -E 's/:[0-9]+(-[0-9]+)?$//' || true
  )
done <<<"$docs"

stale=()
while IFS= read -r line; do
  [ -n "$line" ] || continue
  # Read from a file of its own rather than a pipe: grep -q stops at the
  # first match, and with pipefail the printf it cut off would fail the
  # pipe, so a mention that's there read as gone whenever the list was long.
  grep -qxF "$line" <(printf '%s\n' "${named[@]}") || stale+=("$line")
done <"$exempt"

if [ "${#missing[@]}" -gt 0 ]; then
  printf '%s\n' "These docs name what isn't there; name where it is now, or take it out:" \
    "${missing[@]/#/  }" >&2
fi
if [ "${#stale[@]}" -gt 0 ]; then
  printf '%s\n' "These exemptions name a mention that's gone; take them out of checks.nix:" \
    "${stale[@]/#/  }" >&2
fi
[ "${#missing[@]}" -eq 0 ] && [ "${#stale[@]}" -eq 0 ] || exit 1
