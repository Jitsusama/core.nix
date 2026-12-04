# shellcheck shell=bash
# The stand-in command commands-agree-refuses-an-unlisted-unit-option runs
# the check over, for the levels no command in the tree has: `deep` takes a
# name and lists itself under it, at any depth, and under the first name
# lists `gone` too, which answers no help; `far` takes none and lists
# itself, at any depth. Run by the name stand-by, its `gone` answers the
# help of the level it's under instead. It answers help/1 at a level, asked
# for help or typed bare, and refuses every other line with 64.
set -euo pipefail

name=${0##*/}

words=()
for word in "$@"; do
  case "$word" in
    --help | --format | json) ;;
    *) words+=("$word") ;;
  esac
done

if ((${#words[@]} == 0)); then
  printf '{"schema":"help/1","name":"%s",' "$name"
  printf '"commands":[{"name":"deep NAME"},{"name":"far"}]}\n'
elif [[ ${words[-1]} == deep ]]; then
  gone=
  if ((${#words[@]} == 1)); then
    gone=',{"name":"gone"}'
  fi
  printf '{"schema":"help/1","name":"%s %s",' "$name" "${words[*]}"
  printf '"arguments":[{"name":"NAME"}],'
  printf '"commands":[{"name":"deep NAME"}%s]}\n' "$gone"
elif [[ ${words[-1]} == far ]]; then
  printf '{"schema":"help/1","name":"%s %s",' "$name" "${words[*]}"
  printf '"commands":[{"name":"far"}]}\n'
elif [[ $name == stand-by && ${words[-1]} == gone ]]; then
  printf '{"schema":"help/1","name":"%s deep","arguments":[{"name":"NAME"}]}\n' "$name"
else
  exit 64
fi
