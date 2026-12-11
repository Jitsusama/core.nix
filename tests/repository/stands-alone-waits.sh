# shellcheck shell=bash
# Fails unless the lines of a tree that say one of some words, counted by
# file, are those a list keeps, line for line: a file that says more, or a
# new one, fails, and so does one that says fewer until its figure in the
# list is lowered, so the list only shrinks. Every file is read but the
# checks.nix files and stands-alone-waits.nix, which name the words, and
# the lock file. The tree is one without git's own files, as a flake's
# source is; a checkout's `.git` would be read and counted.
# usage: stands-alone-waits.sh <tree> <list> <word>...
set -euo pipefail

tree=$1
list=$2
shift 2
words=()
for word in "$@"; do
  words+=(-e "${word}")
done

cd "${tree}"
# ripgrep answers 0 for a match, 1 for none and 2 when it can't search.
status=0
found=$(rg --ignore-case --fixed-strings --count --hidden --sort path \
  --glob '!checks.nix' --glob '!stands-alone-waits.nix' --glob '!flake.lock' \
  "${words[@]}" .) || status=$?
[[ ${status} = 0 || ${status} = 1 ]]
# Each path as the list says it, without the `./` ripgrep leads it with.
found=${found#./}
found=${found//$'\n'.\//$'\n'}
kept=$(grep --invert-match '^#' "${list}") || kept=

if [[ ${found} = "${kept}" ]]; then
  exit 0
fi
echo "The lines that name what builds on core.nix, counted by file, differ from"
echo "tests/repository/stands-alone-waiting.txt: \`<\` is the list's, \`>\` the tree's."
echo "A file that says more, or a new one, takes the name out; one that says"
echo "fewer lowers its figure in the list, and leaves it at none."
diff <(echo "${kept}") <(echo "${found}") || true
exit 1
