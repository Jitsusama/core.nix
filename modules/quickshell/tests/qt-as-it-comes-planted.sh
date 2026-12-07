#!/usr/bin/env bash
# Sees qt-as-it-comes.sh end each way it can, given a patch of two waits
# and readers planted in place of the real one:
# qt-as-it-comes-planted.sh SCRIPT. Over Qt itself that script only ever
# passes, so a word of the reader's it looks for could change, or one of
# its refusals stop refusing, with nothing to show it. It must refuse a
# reader that passes the graph, one that refuses it and names no wait, one
# that names one wait of the patch's two, and being given no reader at
# all; and it must pass one that names both.
set -euo pipefail

it=${1:?the script to hold}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cd "$work"

: >order
: >nothing
cat >mend <<'EOF'
+function(qt_internal_qml_compiles_after owner)
+endfunction()
+qt_internal_qml_compiles_after(Shown
+    Drawn_copy_qml
+    Drawn_qmltyperegistration
+)
EOF
cat >both <<'EOF'
Shown never waits for Drawn_copy_qml: Main.qml reads Drawn's QML files, as do 0 more

qt_internal_qml_compiles_after(Shown
    Drawn_copy_qml
    Drawn_qmltyperegistration
)

2 waits are missing, so Qt's libraries differ from build to build.
EOF
grep --invert-match "Drawn_copy_qml$" both >one

# planted SAYS ENDS: the script's answer to a reader that prints the file
# SAYS and ends with ENDS, whatever it is told to read.
planted() {
  bash "$it" mend bash -c 'cat "$0"; exit "$1"' "$1" "$2"
}

# refused SAYS ENDS READER WORDS: the script must fail on such a reader,
# described as READER, and say WORDS.
refused() {
  local said
  if said=$(planted "$1" "$2" 2>&1); then
    echo "qt-as-it-comes.sh passed a reader that $3" >&2
    exit 1
  fi
  if [[ $said != *"$4"* ]]; then
    echo "Of a reader that $3, qt-as-it-comes.sh said: $said" >&2
    exit 1
  fi
}

refused both 0 "passes Qt as it comes" "Qt as it comes passed"
refused nothing 1 "refuses it and names no wait" "other than a wait it lacks"
refused one 1 "names one wait of the two" "are not those the patch names"
if bash "$it" mend 2>/dev/null; then
  echo "qt-as-it-comes.sh passed with no reader named" >&2
  exit 1
fi
if ! planted both 1 >/dev/null; then
  echo "qt-as-it-comes.sh refused a reader naming each wait of the patch" >&2
  exit 1
fi
