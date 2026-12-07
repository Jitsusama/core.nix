#!/usr/bin/env bash
# Sees qt-as-it-comes.sh end each way it can, given a patch of two waits
# and readers planted in place of the real one:
# qt-as-it-comes-planted.sh SCRIPT. Over Qt itself that script only ever
# passes, so a word of the reader's it looks for could change, or one of
# its refusals stop refusing, with nothing to show it. It must refuse a
# reader that passes the graph, one that refuses it and names no wait, one
# that names one wait of the patch's two, one that names a third, one
# whose count isn't that of the waits its calls name, a patch no wait is
# read from and being given no reader at all, each in its own words; and
# it must pass one that names both, whether laid out as the patch lays
# them or not. Each reader fails unless told to read the folder it is run
# in and the order beside it, and says a line where a reader says what it
# couldn't read, which the script must pass on, as it must what a reader
# it can't count by printed.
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
head -n 2 mend >empty
cat >both <<'EOF'
Shown never waits for Drawn_copy_qml: Main.qml reads Drawn's QML files, as do 0 more

qt_internal_qml_compiles_after(Shown
    Drawn_copy_qml
    Drawn_qmltyperegistration
)

2 waits are missing, so Qt's libraries differ from build to build.
EOF
cat >apart <<'EOF'
qt_internal_qml_compiles_after(Shown Drawn_qmltyperegistration)
qt_internal_qml_compiles_after(Shown
    Drawn_copy_qml
)

2 waits are missing, so Qt's libraries differ from build to build.
EOF
grep --invert-match "Drawn_copy_qml$" both | sed 's/^2 waits/1 waits/' >one
sed -e 's/^    Drawn_copy_qml$/&\n    Far_copy_qml/' -e 's/^2 waits/3 waits/' \
  both >third
sed 's/^2 waits/3 waits/' both >miscounted

# A reader that prints the file it is first given and ends as it is next
# told, once it is told to read this folder and the order in it.
cat >reader <<'EOF'
if [[ $3 != . || $4 != order ]]; then
  echo "the reader was told to read: $3 $4"
  exit 2
fi
echo "what the reader could not read" >&2
cat "$1"
exit "$2"
EOF

# refused READER WORDS PATCH COMMAND...: given PATCH and COMMAND for its
# reader, one that READER describes, the script must fail and say WORDS.
refused() {
  local reader=$1 words=$2 patch=$3 said
  shift 3
  if said=$(bash "$it" "$patch" "$@" 2>&1); then
    echo "qt-as-it-comes.sh passed a reader that $reader" >&2
    exit 1
  fi
  if [[ $said != *"$words"* ]]; then
    echo "Of a reader that $reader, qt-as-it-comes.sh said: $said" >&2
    exit 1
  fi
}

# passed READER COMMAND...: given COMMAND for its reader, the script must
# pass.
passed() {
  local reader=$1 said
  shift
  if ! said=$(bash "$it" mend "$@" 2>&1); then
    echo "Of a reader that $reader, qt-as-it-comes.sh said: $said" >&2
    exit 1
  fi
}

refused "passes Qt as it comes" "Qt as it comes passed" mend \
  bash reader both 0
refused "refuses it and names no wait" "other than a wait it lacks" mend \
  bash reader nothing 1
refused "says what it couldn't read" "what the reader could not read" mend \
  bash reader nothing 1
refused "names one wait of the two" "isn't found to lack:
Shown waits for Drawn_copy_qml" mend bash reader one 1
refused "names a wait more than the patch" "the patch doesn't name:
Shown waits for Far_copy_qml" mend bash reader third 1
refused "counts 3 waits and names 2" "says 3 waits are missing, and 2 were" \
  mend bash reader miscounted 1
refused "miscounts, of what it printed" "Main.qml reads Drawn's QML files" \
  mend bash reader miscounted 1
refused "is held to a patch naming no wait" "No wait was read from the patch" \
  empty bash reader both 1
refused "isn't named at all" "the command that reads a graph" mend
passed "names each wait of the patch" bash reader both 1
passed "names each wait of the patch in calls of its own" bash reader apart 1
echo "qt-as-it-comes.sh ended as it must over each reader planted for it."
