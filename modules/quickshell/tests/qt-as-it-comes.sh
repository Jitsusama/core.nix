#!/usr/bin/env bash
# Holds the reader of Qt's build graph to refusing the graph Qt comes with
# for each wait the shell's patch names, run in the folder that graph was
# configured in, beside ninja's order of it: qt-as-it-comes.sh PATCH
# READER..., the patch
# (qtdeclarative-qml-compiled-after-what-it-imports.patch) and the command
# that reads a graph (qt_qml_waits.py). Qt's own graph lacks the waits the
# patch names, and the reader says them as the patch does, so the two are
# held to name the same waits, however each lays its calls out. A reader
# that lost sight of some waits would still refuse this graph for the rest
# and pass the patched one, which names more than it then asks for, so
# being refused is not enough. A wait the patch alone names is one Qt
# gives itself now or one the reader no longer sees, and this can't tell
# which; it says so, since cutting a wait Qt still lacks reopens the race
# with no word said. One refusing the graph for anything but a wait it
# lacks couldn't read it, which the check of the shell's own Qt would say
# as well.
set -euo pipefail

mend=${1:?the patch naming the waits}
shift
: "${1:?the command that reads a graph}"

# Each wait the calls read here name, as the target that waits and the one
# it waits for, in one order whatever order the calls came in.
waits() {
  awk '/^qt_internal_qml_compiles_after\(/,/\)/' |
    tr -s ' ()' '\n' |
    awk '
      $0 == "qt_internal_qml_compiles_after" { owner = ""; next }
      $0 == "" { next }
      owner == "" { owner = $0; next }
      { print owner " waits for " $0 }
    ' |
    LC_ALL=C sort -u
}

if "$@" . order >said 2>unread; then
  echo "Qt as it comes passed. Either it orders its QML compiles itself now," >&2
  echo "or the reader has stopped seeing the waits it lacks. Before the" >&2
  echo "patch goes, find the change in Qt that orders them, or build Qt" >&2
  echo "twice without the patch on a busy machine and see its libraries" >&2
  echo "come out the same." >&2
  exit 1
fi
if ! grep --quiet "waits are missing" said; then
  cat said unread >&2
  echo "Qt as it comes was refused for other than a wait it lacks." >&2
  exit 1
fi
sed -n 's/^+//p' "$mend" | waits >named
waits <said >lacked
LC_ALL=C comm -23 named lacked >stale
LC_ALL=C comm -13 named lacked >unnamed
if [[ -s stale || -s unnamed ]]; then
  if [[ -s stale ]]; then
    echo "The patch names waits Qt as it comes isn't found to lack:" >&2
    cat stale >&2
    echo "Each is one Qt gives itself now, or one the reader has stopped" >&2
    echo "seeing: find the change in Qt that gives it before cutting it" >&2
    echo "from the patch." >&2
  fi
  if [[ -s unnamed ]]; then
    echo "Qt as it comes lacks waits the patch doesn't name:" >&2
    cat unnamed >&2
    echo "Name each in the patch, as qt-compiles-qml-after-what-it-imports" >&2
    echo "prints it." >&2
  fi
  exit 1
fi
count=$(wc -l <named)
echo "Qt as it comes lacks the $count waits the patch names, and no other."
