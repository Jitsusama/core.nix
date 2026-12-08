# shellcheck shell=bash
# The cases of no-weak-keys.sh, then the rule over the shell's own code, run
# with bash, the rule and a folder of every module's QML and JavaScript as
# its arguments (modules/quickshell/checks/qt.nix). So it can't pass by
# seeing nothing, each way of naming a weak table is shown refused first in
# a file alone in its folder, as is a folder without a file it must read,
# while a plain table, a test's weak one and a comment naming one pass.
set -eu
rule=$1 sources=$2

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cd "$work"

# One planted file, alone at a path under the scratch folder.
plant() {
  rm -rf scratch
  folder=$(dirname "$1")
  mkdir -p "scratch/$folder"
  printf '%s\n' "$2" > "scratch/$1"
}

# Refused, and for the weak table rather than for anything else. The rule
# itself is run rather than a function of it, whose set -e an || turns off.
refused() {
  plant "$1" "$2"
  rc=0
  bash "$rule" scratch > said 2>&1 || rc=$?
  if [ "$rc" -eq 0 ] || ! grep -q 'fells the shell' said; then
    echo "The weak-key rule didn't refuse $1 for its weak table, holding: $2"
    cat said
    exit 1
  fi
}

passed() {
  plant "$1" "$2"
  rc=0
  bash "$rule" scratch > said 2>&1 || rc=$?
  if [ "$rc" -ne 0 ]; then
    echo "The weak-key rule refused $1 holding: $2"
    cat said
    exit 1
  fi
}

refused quickshell/Kept.js 'const kept = new WeakMap();'
refused slack/Read.qml '    property var seen: new WeakSet()'
refused quickshell/Rows.js 'class Rows extends WeakMap {}'
refused quickshell/Later.js 'const later = new  WeakRef(thing);'
refused quickshell/Alias.js 'const Table = WeakMap;'
refused quickshell/Cited.js 'const kept = new WeakMap(); // modules/quickshell/tests/x.qml'
refused quickshell/Block.js ' * new WeakMap() on a line that only looks like a comment'
refused "quickshell/Two Words.js" 'const kept = new WeakMap();'
refused "quickshell/Joel's.js" 'const kept = new WeakMap();'
passed quickshell/Plain.js 'const kept = new Map();'
passed quickshell/tests/weak.qml '    property var weak: new WeakMap()'
passed quickshell/Said.js '    // Not a WeakMap: new WeakMap() fells the engine.'

# A folder without a file it must read is refused, whatever the rest hold.
plant quickshell/Plain.js 'const kept = new Map();'
rc=0
bash "$rule" scratch quickshell/Plain.js slack/Read.js > said 2>&1 || rc=$?
if [ "$rc" -eq 0 ] || ! grep -q "slack/Read.js wasn't among" said; then
  echo "The weak-key rule passed a folder without a file it must read"
  cat said
  exit 1
fi

# The two places a weak table fell the shell from are among those read.
bash "$rule" "$sources" slack/SlackReadThere.js quickshell/launcher/Pacing.js
