# shellcheck shell=bash
# The cases of every-source-follows-the-launchers-open.py, then the check over
# every module's QML, run with bash, a Python, the check, a folder of that QML
# and each function that waits as its arguments
# (modules/quickshell/checks/core.nix). So it can't pass by seeing nothing,
# each way a source's binding strays is shown to fail first: the launcher's
# own open read on a property's line, in a binding's block and in an object
# of the source's; launcherOpen and-ed on its line and on the next; a
# function reading the launcher's open bound, and one that calls it; as a
# folder holding no source is, and a function waiting that nothing bound
# calls. What may stand passes, and a bound function that waits.
set -eu
python=$1 script=$2 sources=$3
shift 3

# What the check must say of a source, and the lines inside its braces.
strays() {
  told=$1
  shift
  rm -rf modules
  mkdir -p modules/place
  printf '%s\n' 'Provider {' '    id: provider' "$@" '}' > modules/place/Source.qml
  rc=0
  "$python" "$script" modules > said || rc=$?
  if [ "$rc" -eq 0 ]; then
    echo "The check of what follows the launcher's open passed on: $*"
    exit 1
  fi
  if ! grep -qF -- "$told" said; then
    echo "Of $* the check of what follows the launcher's open didn't say: $told"
    cat said
    exit 1
  fi
}

# A function of the source's that reads the launcher's own open.
opened=('    function opened() {' '        return !!launcher && launcher.open;' '    }')

strays 'Source.qml:3: readonly property bool live: provider.launcher?.open === true' \
  '    readonly property bool live: provider.launcher?.open === true'
strays "read the launcher's own open; read launcherOpen" \
  '    readonly property bool live: launcher !== null && launcher.open'
strays 'Source.qml:5: return launcher.open ? steps : [];' \
  '    readonly property var rows: {' '        const steps = launcher.held;' \
  '        return launcher.open ? steps : [];' '    }'
strays 'Source.qml:4: running: provider.launcher.open' \
  '    Timer {' '        running: provider.launcher.open' '    }'
strays 'Source.qml:3: readonly property bool stepped: launcherOpen && launcher.held.length > 0' \
  '    readonly property bool stepped: launcherOpen && launcher.held.length > 0'
strays 'read launcherOpen beside something else; ask openHere()' \
  '    readonly property bool drawn: provider.wanted && provider.launcherOpen'
strays 'Source.qml:4: && launcherOpen' \
  '    readonly property bool drawn: provider.wanted' '        && launcherOpen'
strays 'Source.qml:4: live: provider.launcherOpen' \
  '    Daemon {' '        live: provider.launcherOpen' '            && provider.wanted' '    }'
strays 'Source.qml:3: readonly property bool live: opened() (through opened)' \
  '    readonly property bool live: opened()' "${opened[@]}"
strays "call what reads the launcher's own open; ask openHere()" \
  '    readonly property bool live: provider.opened() && provider.wanted' "${opened[@]}"
strays 'Source.qml:3: readonly property bool live: deeper() (through deeper)' \
  '    readonly property bool live: deeper()' "${opened[@]}" \
  '    function deeper() {' '        return opened() && true;' '    }'

# A folder whose only QML isn't a source's holds nothing to read.
rm -rf modules
mkdir -p modules/place
printf '%s\n' 'Item {' '    property bool live: launcher.open' '}' > modules/place/Surface.qml
rc=0
"$python" "$script" modules > said || rc=$?
if [ "$rc" -eq 0 ] || ! grep -qF 'holds no launcher source' said; then
  echo "The check of what follows the launcher's open passed a folder holding no source"
  cat said
  exit 1
fi

# What may stand: launcherOpen alone, or-ed and negated; openHere beside
# something else; the launcher's own open where no launcher counts as open;
# a function, a handler, an arrow and a comment that read it, a write to it,
# and a file that isn't a source. A bound function reading it passes only
# while it waits, and one waiting that nothing bound calls fails.
printf '%s\n' 'Provider {' '    id: provider' \
  '    readonly property bool live: provider.launcherOpen' \
  '    readonly property bool kept: provider.launcherOpen || provider.wanted' \
  '    readonly property bool resting: !launcherOpen && reading' \
  '    readonly property bool stepped: provider.openHere() && launcher.held.length > 0' \
  '    readonly property var all: provider.launcher?.open ?? true ? listed() : []' \
  '    readonly property bool waiting: provider.launcher?.open !== false' \
  '    readonly property var shown: () => launcher.open' \
  '    // Once on launcher.open, now on what follows it.' \
  '    function shut() {' '        if (launcher.open)' \
  '            launcher.open = false;' '    }' \
  '    onWantedChanged: if (launcher.open) shut()' \
  '    Connections {' '        target: provider.launcher' \
  '        function onOpenChanged() {' '            if (provider.launcher.open)' \
  '                provider.shut();' '        }' '    }' \
  '}' > modules/place/Source.qml
"$python" "$script" modules
rc=0
"$python" "$script" modules 'place/Source.qml shut' > said || rc=$?
idle='place/Source.qml shut waits, and no binding calls it now.'
if [ "$rc" -eq 0 ] || ! grep -qF "$idle" said; then
  echo "The check of what follows the launcher's open passed a function waiting for nothing"
  cat said
  exit 1
fi
printf '%s\n' 'Provider {' '    id: provider' '    readonly property bool live: opened()' \
  "${opened[@]}" '}' > modules/place/Source.qml
"$python" "$script" modules 'place/Source.qml opened'
"$python" "$script" "$sources" "$@"
