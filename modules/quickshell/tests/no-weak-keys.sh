# shellcheck shell=bash
# Says each line of the shell's code under a folder that names a weak table,
# and fails where one does: Qt 6.12's engine falls over once a WeakMap's or
# a WeakSet's key is collected (modules/quickshell/checks/qt.nix says how
# that was found). Run with bash, the folder, and each file that must be
# among those it reads, by the end of its path, so a folder that lost a
# module can't pass by saying nothing of it.
#
# Read: every module's QML and JavaScript but the tests', which hold the
# keys they give a weak table. A line that is only a // comment may name
# one; any other naming one is refused, since an alias makes one as well.
set -eu
folder=$1
shift

shells=(-type f '(' -name '*.qml' -o -name '*.js' ')' -not -path '*/tests/*')
files=$(find "$folder" "${shells[@]}")
for must in "$@"; do
  case "$files" in
    *"/$must"*) ;;
    *)
      echo "$must wasn't among the files read under $folder"
      exit 1
      ;;
  esac
done

# Each file goes to grep by find itself, whatever its name holds, and what
# grep says of one it can't read is kept with what it finds, so that
# refuses too.
named=$(find "$folder" "${shells[@]}" -exec grep -HnE '\bWeak(Map|Set|Ref)\b' {} + 2>&1 \
  | grep -vE '^[^:]+:[0-9]+:[[:space:]]*//' || true)
if [ -n "$named" ]; then
  printf '%s\n' "$named"
  echo "a weak table's key, once collected, fells the shell: keep it in a plain one,"
  echo "and name one only on a line that is a // comment"
  exit 1
fi
