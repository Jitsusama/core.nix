#!/usr/bin/env bash
# Holds the reader of Qt's build graph to refusing the graph Qt comes with,
# run in the folder that graph was configured in, beside ninja's order of
# it: qt-as-it-comes.sh READER..., the command that reads a graph
# (qt_qml_waits.py). Qt's own graph lacks the waits the shell's patch names
# (qtdeclarative-qml-compiled-after-what-it-imports.patch), so a reader
# that passes it has stopped seeing what it is there to see, or Qt has the
# waits now and the patch can go. One refusing it for anything but a wait
# it lacks couldn't read it, which the check of the shell's own Qt would
# say as well.
set -euo pipefail

if "$@" . order >said 2>unread; then
  echo "Qt as it comes passed. Either it orders its QML compiles itself now," >&2
  echo "and qtdeclarative-qml-compiled-after-what-it-imports.patch can go, or" >&2
  echo "the reader has stopped seeing the waits it lacks." >&2
  exit 1
fi
if ! grep --quiet "waits are missing" said; then
  cat said unread >&2
  echo "Qt as it comes was refused for other than a wait it lacks." >&2
  exit 1
fi
tail -n 1 said
