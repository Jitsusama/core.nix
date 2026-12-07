#!/usr/bin/env bash
# Sees qt-as-it-comes.sh end each way it can, given a patch of two waits
# and readers planted in place of the real one:
# qt-as-it-comes-planted.sh SCRIPT. Over Qt itself that script only ever
# passes, so a word of the reader's it looks for could change, or one of
# its refusals stop refusing, with nothing to show it. It must refuse a
# reader that passes the graph, one that refuses it and names no wait, one
# that names one wait of the patch's two, one that names a third, and
# being given no reader at all, each in its own words; and it must pass
# one that names both, whether laid out as the patch lays them or not.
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
cat >apart <<'EOF'
qt_internal_qml_compiles_after(Shown Drawn_qmltyperegistration)
qt_internal_qml_compiles_after(Shown
    Drawn_copy_qml
)

2 waits are missing, so Qt's libraries differ from build to build.
EOF
grep --invert-match "Drawn_copy_qml$" both >one
sed 's/^    Drawn_copy_qml$/&\n    Far_copy_qml/' both >third

# A reader that prints the file it is first given and ends as it is next
# told, whatever it is then told to read.
cat >reader <<'EOF'
cat "$1"
exit "$2"
EOF

# refused READER WORDS COMMAND...: given COMMAND for its reader, one that
# READER describes, the script must fail and say WORDS.
refused() {
  local reader=$1 words=$2 said
  shift 2
  if said=$(bash "$it" mend "$@" 2>&1); then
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

refused "passes Qt as it comes" "Qt as it comes passed" bash reader both 0
refused "refuses it and names no wait" "other than a wait it lacks" \
  bash reader nothing 1
refused "names one wait of the two" "isn't found to lack:
Shown waits for Drawn_copy_qml" bash reader one 1
refused "names a wait more than the patch" "the patch doesn't name:
Shown waits for Far_copy_qml" bash reader third 1
refused "isn't named at all" "the command that reads a graph"
passed "names each wait of the patch" bash reader both 1
passed "names each wait of the patch in calls of its own" bash reader apart 1
