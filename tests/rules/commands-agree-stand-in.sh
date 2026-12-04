# shellcheck shell=bash
# The stand-in command commands-agree-refuses-an-unlisted-unit-option runs
# the check over, for the levels no command in the tree has: `deep` takes a
# name and lists itself under it, at any depth, and under the first name
# lists `gone` too, which answers no help; `far` takes none and lists
# itself, at any depth. It answers help/1 to a level's help and refuses
# every other line with 64.
set -euo pipefail

words=()
for word in "$@"; do
  case "$word" in
    --help | --format | json) ;;
    *) words+=("$word") ;;
  esac
done

if ((${#words[@]} == 0)); then
  printf '{"schema":"help/1","name":"stand-in",'
  printf '"commands":[{"name":"deep NAME"},{"name":"far"}]}\n'
elif [[ ${words[-1]} == deep ]]; then
  gone=
  if ((${#words[@]} == 1)); then
    gone=',{"name":"gone"}'
  fi
  printf '{"schema":"help/1","name":"stand-in %s","arguments":[{"name":"NAME"}],' "${words[*]}"
  printf '"commands":[{"name":"deep NAME"}%s]}\n' "$gone"
elif [[ ${words[-1]} == far ]]; then
  printf '{"schema":"help/1","name":"stand-in %s","commands":[{"name":"far"}]}\n' "${words[*]}"
else
  exit 64
fi
