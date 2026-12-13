# shellcheck shell=bash
# Fails unless the lines of a tree that say one of some words, counted by
# file, are the counts a list keeps: a file that says more, or one the list
# doesn't name, fails, and so does one that says fewer until its figure is
# lowered. It holds a count for each file and not the lines themselves, so
# one such line put in a listed file as another is taken out passes. Every
# file is read, hidden, ignored and binary ones too, but two, each by its
# whole path: tests/repository/stands-alone-waits.nix, which names the
# words, and the lock file at the tree's top. A file of either name in
# another folder is read as any other. The tree is one without git's own
# files, as a flake's source is; a checkout's `.git` would be read and
# counted.
# usage: stands-alone-waits.sh <tree> <list> <word>...
set -euo pipefail

tree=$1
list=$2
shift 2
words=()
for word in "$@"; do
  words+=(-e "${word}")
done

if ! kept=$(LC_ALL=C sort "${list}"); then
  echo "stands-alone-waits: the list, ${list}, couldn't be read."
  exit 1
fi

cd "${tree}"
# ripgrep answers 0 for a match, 1 for none and 2 when it can't search.
status=0
found=$(rg --ignore-case --fixed-strings --count --hidden --no-ignore --text \
  --glob '!/tests/repository/stands-alone-waits.nix' --glob '!/flake.lock' \
  "${words[@]}" .) ||
  status=$?
if [[ ${status} != 0 && ${status} != 1 ]]; then
  echo "stands-alone-waits: ripgrep couldn't search ${tree}, and answered ${status}."
  exit 1
fi
# Each path as the list says it, without the `./` ripgrep leads it with, and
# in one order for both, since ripgrep's own isn't sort's.
found=${found#./}
found=${found//$'\n'.\//$'\n'}
found=$(LC_ALL=C sort <<<"${found}")

if [[ ${found} = "${kept}" ]]; then
  exit 0
fi
echo "The lines that name what builds on core.nix, counted by file, differ from"
echo "tests/repository/stands-alone-waiting/: \`<\` is the list's, \`>\` the tree's."
echo "A file that says more, or a new one, takes the name out; one that says"
echo "fewer lowers its entry there, and deletes it at none. The names, in any"
echo "case: $*"
diff <(echo "${kept}") <(echo "${found}") || true
exit 1
