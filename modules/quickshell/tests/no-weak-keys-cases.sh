# shellcheck shell=bash
# The cases of no-weak-keys.sh, then the rule over the shell's own code, run
# with bash, the rule and a folder of every module's QML and JavaScript as
# its arguments (modules/quickshell/checks/qt.nix). So it can't pass by
# seeing nothing, each way of making a weak table and a folder holding too
# few files are shown refused first, while a plain table, a test's weak one,
# a browser's and a comment naming one pass.
set -eu
rule=$1 sources=$2

# The rule over one planted file, at a path under the scratch folder,
# beside a plain one, so the folder always holds a file to read.
planted() {
  rm -rf scratch
  mkdir -p scratch/quickshell "scratch/$(dirname "$1")"
  printf '%s\n' 'const beside = new Map();' > scratch/quickshell/Beside.js
  printf '%s\n' "$2" > "scratch/$1"
  bash "$rule" scratch 1 > said 2>&1
}

# Refused, and for the weak table rather than for anything else.
refused() {
  if planted "$1" "$2" || ! grep -q 'fells the shell' said; then
    echo "The weak-key rule didn't refuse $1 for its weak table, holding: $2"
    cat said
    exit 1
  fi
}

passed() {
  if ! planted "$1" "$2"; then
    echo "The weak-key rule refused $1 holding: $2"
    cat said
    exit 1
  fi
}

refused quickshell/Kept.js 'const kept = new WeakMap();'
refused slack/Read.qml '    property var seen: new WeakSet()'
refused quickshell/Rows.js 'class Rows extends WeakMap {}'
refused quickshell/Later.js 'const later = new  WeakRef(thing);'
refused quickshell/Cited.js 'const kept = new WeakMap(); // modules/quickshell/tests/x.qml'
passed quickshell/Plain.js 'const kept = new Map();'
passed quickshell/tests/weak.qml '    property var weak: new WeakMap()'
passed chrome/open-tabs/extension/background.js 'const tabs = new WeakMap();'
passed quickshell/Said.js '// Not a WeakMap: new WeakMap() fells the engine.'

# A folder holding fewer files than it must is refused, whatever they hold.
rm -rf scratch
mkdir -p scratch/quickshell
printf '%s\n' 'const kept = new Map();' > scratch/quickshell/Plain.js
if bash "$rule" scratch 2 > said 2>&1 || ! grep -q 'fewer than 2' said; then
  echo "The weak-key rule passed a folder holding fewer files than it must"
  cat said
  exit 1
fi

bash "$rule" "$sources" 400
