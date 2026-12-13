# shellcheck shell=bash
# Fails where a line of a tree says one of some words: the names of what
# builds on core.nix, each given as a pattern of PCRE2's on a line of a
# file, so what gives them can have a word read past inside a longer name
# of something else (stands-alone.nix). Every file's lines are read,
# hidden ones, ones an ignore file in the tree names and binary ones
# too, but those a glob given reads past: a folder that lands by a gate
# of its own could otherwise carry an ignore file that hid a name. What
# a file is called isn't read. Only ripgrep's saying it
# searched and found none passes: where it couldn't search, a pattern it
# can't read or a file it can't match in, it answers so even though
# other files matched, so that fails as a line found does. The lines
# found are said in their paths' order, the same each time: ready
# (tools/merge-net) tells main's own red from a head's by how a failed
# check's log ends.
# usage: stands-alone.sh <tree> <patterns> <glob>...
set -euo pipefail

tree=$1
patterns=$2
shift 2
past=()
for glob in "$@"; do
  past+=(--glob "${glob}")
done

cd "${tree}"
# ripgrep answers 0 for a match, 1 for none and 2 when it can't search.
status=0
rg --ignore-case --pcre2 --line-number --no-heading --hidden --no-ignore --text \
  --sort path --file "${patterns}" "${past[@]}" . || status=$?
if [[ ${status} == 1 ]]; then
  exit 0
fi
if [[ ${status} == 0 ]]; then
  echo "The lines above name what builds on core.nix; they belong where it is built."
  echo "The words are the list 'outside' of tests/repository/stands-alone.nix in the tree read."
else
  echo "stands-alone: ripgrep couldn't search ${tree}, and answered ${status}."
fi
exit 1
