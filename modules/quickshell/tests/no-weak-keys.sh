# shellcheck shell=bash
# Says each line of the shell's code under a folder that makes a weak table,
# and fails where one does: Qt 6.12's engine falls over once a WeakMap's or
# a WeakSet's key is collected (modules/quickshell/checks/qt.nix says how
# that was found). Run with bash, the folder and the fewest files it must
# find to read, so a folder gone empty can't pass by saying nothing.
#
# Read: every module's QML and JavaScript. Left out: the tests', which hold
# the keys they give a weak table, and the folders whose JavaScript a
# browser or another program runs, never Qt. A comment may name one.
set -eu
folder=$1 fewest=$2

files=$(find "$folder" -type f \( -name '*.qml' -o -name '*.js' \) \
  -not -path '*/tests/*' \
  -not -path '*/chrome/open-tabs/extension/*' \
  -not -path '*/mycelium/site/*' \
  -not -path '*/theme/web/*' \
  -not -path '*/spotify/speaks-vims-keys.js' | sort)
count=$(printf '%s\n' "$files" | grep -c . || true)
if [ "$count" -lt "$fewest" ]; then
  echo "only $count files of the shell's were found under $folder, fewer than $fewest"
  exit 1
fi

made=$(printf '%s\n' "$files" | xargs grep -nE '(new|extends)[[:space:]]+Weak(Map|Set|Ref)\b' \
  | grep -vE '^[^:]+:[0-9]+:[[:space:]]*(//|\*)' || true)
if [ -n "$made" ]; then
  printf '%s\n' "$made"
  echo "a weak table's key, once collected, fells the shell: keep it in a plain one"
  exit 1
fi
