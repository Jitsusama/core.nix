# shellcheck shell=bash
# The cases of every-source-follows-the-launchers-open.py, then the check over
# every module's QML, run with bash, a Python, the check, a folder of that QML
# and each function that waits, with its count, as its arguments
# (modules/quickshell/checks/core.nix). So it can't pass by seeing nothing,
# each way a source's binding strays is shown to fail first: the launcher's
# own open read on a property's line, in a binding's block, in an object of
# the source's, beside a read that holds with no launcher, after a function,
# a handler and an object have closed, and in a source's part; launcherOpen
# and-ed on its line, on the next and through a part's path; a function
# reading the launcher's open bound, and one that calls it; as a folder
# holding no source is, a file whose braces don't come out even, a function
# bound more times than it waits and one waiting more times than it's bound.
# What may stand passes, each a line that a looser reading would fail.
set -eu
python=$1 script=$2 sources=$3
shift 3
# In a folder of its own, since each case clears the one it plants in.
own=$(mktemp -d)
cd "$own"

# Fail unless the check, given what follows the words it must say, fails
# saying them of the file just planted.
says() {
  told=$1
  shift
  rc=0
  "$python" "$script" planted "$@" > said || rc=$?
  if [ "$rc" -eq 0 ]; then
    echo "The check of what follows the launcher's open passed where it must say: $told"
    cat planted/place/*.qml
    exit 1
  fi
  if ! grep -qF -- "$told" said; then
    echo "The check of what follows the launcher's open didn't say: $told"
    cat said planted/place/*.qml
    exit 1
  fi
}

# Plant a source holding the lines given inside its braces.
source_of() {
  rm -rf planted
  mkdir -p planted/place
  printf '%s\n' 'Provider {' '    id: provider' "$@" '}' > planted/place/Source.qml
}

# What the check must say of a source, and the lines inside its braces.
strays() {
  told=$1
  shift
  source_of "$@"
  says "$told"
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
# Beside a read that holds with no launcher, which excuses only itself.
strays 'Source.qml:3: readonly property bool live: (launcher?.open ?? true) && launcher.open' \
  '    readonly property bool live: (launcher?.open ?? true) && launcher.open'
# Once a function, a handler's block and an object have each closed, what
# follows is a binding again.
strays 'Source.qml:6: readonly property bool live: launcher.open' \
  "${opened[@]}" '    readonly property bool live: launcher.open'
strays 'Source.qml:6: readonly property bool live: launcher.open' \
  '    onWantedChanged: {' '        provider.look();' '    }' \
  '    readonly property bool live: launcher.open'
strays 'Source.qml:6: readonly property bool live: launcher.open' \
  '    Timer {' '        onTriggered: provider.look()' '    }' \
  '    readonly property bool live: launcher.open'
strays 'Source.qml:3: readonly property bool stepped: launcherOpen && launcher.held.length > 0' \
  '    readonly property bool stepped: launcherOpen && launcher.held.length > 0'
strays 'read launcherOpen beside something else; ask openHere()' \
  '    readonly property bool drawn: provider.wanted && provider.launcherOpen'
strays 'Source.qml:4: && launcherOpen' \
  '    readonly property bool drawn: provider.wanted' '        && launcherOpen'
strays 'Source.qml:4: live: provider.launcherOpen' \
  '    Daemon {' '        live: provider.launcherOpen' '            && provider.wanted' '    }'
strays 'Source.qml:3: readonly property bool live: opened() (through opened' \
  '    readonly property bool live: opened()' "${opened[@]}"
strays "call what reads the launcher's own open; ask openHere()" \
  '    readonly property bool live: provider.opened() && provider.wanted' "${opened[@]}"
strays 'Source.qml:3: readonly property bool live: deeper() (through deeper' \
  '    readonly property bool live: deeper()' "${opened[@]}" \
  '    function deeper() {' '        return opened() && true;' '    }'
# A braces' slip: the function never closes, so what follows reads as its.
strays "place/Source.qml" \
  '    function look() {' '        if (launcher.open) {' '            provider.shut();' '    }' \
  '    readonly property bool live: launcher.open'
says "have braces this couldn't follow"

# A source's part, given the source it's of, is held as the source is, by
# whatever path it reaches the source through.
rm -rf planted
mkdir -p planted/place
printf '%s\n' 'Scope {' '    id: part' '    required property var provider' \
  '    readonly property bool live: part.provider.launcherOpen && part.provider.wanted' \
  '    readonly property bool shown: part.provider.launcher.open' '}' > planted/place/Part.qml
says 'Part.qml:4: readonly property bool live: part.provider.launcherOpen && part.provider.wanted'
says 'Part.qml:5: readonly property bool shown: part.provider.launcher.open'

# A folder whose only QML is neither a source nor a part holds nothing to read.
printf '%s\n' 'Item {' '    property bool live: launcher.open' '}' > planted/place/Part.qml
says 'holds no launcher source'

# What may stand: launcherOpen alone, or-ed and negated; openHere beside
# something else, in a source and in its part; the launcher's own open where
# no launcher counts as open; a function, a handler, an arrow on its line
# and in a block, a comment and a string that read it; a write to it, in a
# function a binding calls; and
# a file that is neither a source nor a part.
source_of \
  '    readonly property bool live: provider.launcherOpen' \
  '    readonly property bool kept: provider.launcherOpen || provider.wanted' \
  '    readonly property bool resting: !launcherOpen && reading' \
  '    readonly property bool stepped: provider.openHere() && launcher.held.length > 0' \
  '    readonly property var all: provider.launcher?.open ?? true ? listed() : []' \
  '    readonly property bool waiting: provider.launcher?.open !== false' \
  '    readonly property var shown: () => launcher.open' \
  '    readonly property var later: () => {' '        return launcher.open;' '    }' \
  '    readonly property string said: "launcher.open && launcherOpen && "' \
  '    readonly property bool shutting: provider.shut()' \
  '    // Once on launcher.open, now on what follows it.' \
  '    function shut() {' '        launcher.open = false;' '        return true;' '    }' \
  '    function look() {' '        if (launcher.open)' '            provider.shut();' '    }' \
  '    onWantedChanged: if (launcher.open) shut()' \
  '    Connections {' '        target: provider.launcher' \
  '        function onOpenChanged() {' '            if (provider.launcher.open)' \
  '                provider.shut();' '        }' '    }'
printf '%s\n' 'Scope {' '    id: part' '    required property var provider' \
  '    readonly property bool live: part.provider.openHere() && part.provider.wanted' \
  '    readonly property bool shown: part.provider.launcherOpen' '}' > planted/place/Part.qml
printf '%s\n' 'Item {' '    property bool live: launcher.open' '}' > planted/place/Surface.qml
"$python" "$script" planted
# A function waits only while a binding calls it as a reader of the
# launcher's open: look, which none calls, waits for nothing.
says 'place/Source.qml look waits 1 times, and 0 bindings call it' 'place/Source.qml look 1'

# A bound function reading the launcher's open passes while it waits as
# many times as bindings call it, and fails waiting fewer or more.
source_of '    readonly property bool live: opened()' \
  '    readonly property bool drawn: provider.opened() && provider.wanted' "${opened[@]}"
"$python" "$script" planted 'place/Source.qml opened 2'
says 'Source.qml:4: readonly property bool drawn: provider.opened() && provider.wanted (through' \
  'place/Source.qml opened 1'
says 'place/Source.qml opened waits 3 times, and 2 bindings call it' 'place/Source.qml opened 3'

"$python" "$script" "$sources" "$@"
