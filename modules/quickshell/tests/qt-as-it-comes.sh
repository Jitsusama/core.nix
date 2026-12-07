#!/usr/bin/env bash
# Holds the reader of Qt's build graph to refusing the graph Qt comes with
# for each wait the shell's patch names, run in the folder that graph was
# configured in, beside ninja's order of it: qt-as-it-comes.sh PATCH
# READER..., the patch
# (qtdeclarative-qml-compiled-after-what-it-imports.patch) and the command
# that reads a graph (qt_qml_waits.py). Qt's own graph lacks the waits the
# patch names, and the reader says them in the words the patch takes, so
# the two are held to be the same lines. A reader that lost sight of some
# waits would still refuse this graph for the rest and pass the patched
# one, which names more than it then asks for, so being refused is not
# enough. A wait the patch alone names is one Qt gives itself now or one
# the reader no longer sees, and this can't tell which; it says so, since
# cutting a wait Qt still lacks reopens the race with no word said. One
# refusing the graph for anything but a wait it lacks couldn't read it,
# which the check of the shell's own Qt would say as well.
set -euo pipefail

mend=${1:?the patch naming the waits}
shift
: "${1:?the command that reads a graph}"

# The calls naming the waits, as the patch and the reader both write them.
calls() { awk '/^qt_internal_qml_compiles_after\(/,/^\)/'; }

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
sed -n 's/^+//p' "$mend" | calls >named
calls <said >lacked
if ! diff named lacked >&2; then
  echo "The waits Qt as it comes lacks are not those the patch names: a line" >&2
  echo "opening < is the patch's alone, and one opening > is lacked and not" >&2
  echo "named. A wait the patch alone names is one Qt gives itself now, or" >&2
  echo "one the reader has stopped seeing: find the change in Qt that gives" >&2
  echo "it before cutting it from the patch." >&2
  exit 1
fi
tail -n 1 said
