# shellcheck shell=bash
# The cases of every-source-follows-the-launchers-open.py, then the check over
# every module's QML, run with bash, a Python, the check, a folder of that QML
# and each function that waits, with its count, as its arguments
# (modules/quickshell/checks/core.nix). So it can't pass by seeing nothing,
# each way a source's binding strays is shown to fail first: the launcher's
# own open read on a property's line, in a binding's block, in an object of
# the source's, beside a read that holds with no launcher, after an arrow
# has closed, in what a template works out, after a function, a handler and
# an object's handler have closed, and in a source's part; launcherOpen
# and-ed on its line, on the next, from the one before, past a comment's
# line and through a part's path; a function reading the launcher's open
# bound, one that calls it, one of Provider.qml's and one of a part's; as a
# folder holding no source is, a file whose braces slip either way, a
# function bound more times than it waits and one waiting more times than
# it's bound. What may stand passes, each a line that a looser reading
# would fail.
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

# Fail if the check, as last run, said this of a file it couldn't read.
silent() {
  if grep -qF -- "$1" said; then
    echo "The check of what follows the launcher's open spoke of a file it couldn't read:"
    cat said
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

# Plant, beside what is planted, what every source has as its own: a
# function reading the launcher's own open, and the one a binding asks.
handed() {
  printf '%s\n' 'Scope {' '    id: provider' \
    '    function heldKeys() {' '        return launcher && launcher.open ? launcher.held : [];' \
    '    }' '    function openHere() {' \
    '        return provider.launcherOpen && provider.launcher?.open === true;' '    }' '}' \
    > planted/place/Provider.qml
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
# What follows an arrow that has closed is worked out with the binding, as
# what a template works out is, though the rest of it is words.
strays 'Source.qml:3: readonly property bool live: rows.some(row => row.ok) && launcher.open' \
  '    readonly property bool live: rows.some(row => row.ok) && launcher.open'
strays 'Source.qml:3: readonly property var act: ({ run: () => shut(), live: launcher.open })' \
  '    readonly property var act: ({ run: () => shut(), live: launcher.open })'
template="\`agents\${launcher.open ? \"\" : \"-shut\"}\`"
strays "Source.qml:3: readonly property string place: $template" \
  "    readonly property string place: $template"
# Once a function and a handler's block have each closed, what follows is
# a binding again, as is what follows a handler of one line in an object.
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
strays 'Source.qml:4: live: provider.launcherOpen' \
  '    Daemon {' '        live: provider.launcherOpen' \
  '            // Only while its rows are wanted.' '            && provider.wanted' '    }'
strays 'Source.qml:4: provider.launcherOpen' \
  '    readonly property bool drawn: provider.wanted &&' '        provider.launcherOpen'
strays 'Source.qml:3: readonly property bool stepped: held.some(step => step.row) && launcherOpen' \
  '    readonly property bool stepped: held.some(step => step.row) && launcherOpen'
strays 'Source.qml:3: readonly property bool live: opened() (through opened' \
  '    readonly property bool live: opened()' "${opened[@]}"
strays "call what reads the launcher's own open; ask openHere()" \
  '    readonly property bool live: provider.opened() && provider.wanted' "${opened[@]}"
strays 'Source.qml:3: readonly property bool live: deeper() (through deeper' \
  '    readonly property bool live: deeper()' "${opened[@]}" \
  '    function deeper() {' '        return opened() && true;' '    }'
# A function that reads it after an arrow has closed is a reader too.
strays 'Source.qml:3: readonly property bool live: any() (through any' \
  '    readonly property bool live: any()' \
  '    function any() {' '        return rows.some(row => row.ok) && launcher.open;' '    }'
# One of Provider.qml's, which every source has as its own, is the source's
# to wait for, in a source and through a part's path.
source_of '    readonly property var keys: heldKeys()'
handed
says 'Source.qml:3: readonly property var keys: heldKeys() (through heldKeys'
# And it's told what to ask for the keys, which openHere() alone doesn't give.
says 'ask openHere(), or heldKeysHere() for the keys held below.'
# A function of the source's that calls one of Provider.qml's is a reader.
source_of '    readonly property bool any: stepped()' \
  '    function stepped() {' '        return heldKeys().length > 0;' '    }'
handed
says 'Source.qml:3: readonly property bool any: stepped() (through stepped'
# Provider.qml's own slip is told, and nothing of any source, since each
# would be judged by what the file was misread to hand on.
source_of '    readonly property bool live: launcher.open'
handed
printf '%s\n' '    function more() {' >> planted/place/Provider.qml
says 'place/Provider.qml:10' 'place/Source.qml look 1'
silent 'Source.qml:3'
silent 'Lower each'
# A braces' slip, of which nothing else is said, what waits there least of
# all: a function never closes, so what follows reads as its to the last
# line;
strays 'place/Source.qml:8' \
  '    function look() {' '        if (launcher.open) {' '            provider.shut();' '    }' \
  '    readonly property bool live: launcher.open'
says "have braces this couldn't follow from the line named" 'place/Source.qml look 1'
silent 'Lower each'
# and a brace too many closes the source early, where a function left open
# after it would bring the count out even: a stray before it isn't said.
strays 'place/Source.qml:8' \
  '    readonly property bool shown: launcher.open' \
  '    function look() {' '        provider.shut();' '    }' '    }' \
  '    function more() {' '    readonly property bool live: launcher.open'
silent 'Source.qml:3'

# A source's part, given the source it's of, is held as the source is, by
# whatever path it reaches the source through, and by its own name for a
# function of its own.
rm -rf planted
mkdir -p planted/place
printf '%s\n' 'Scope {' '    id: part' '    required property var provider' \
  '    readonly property bool live: part.provider.launcherOpen && part.provider.wanted' \
  '    readonly property bool shown: part.provider.launcher.open' \
  '    readonly property var keys: part.provider.heldKeys()' \
  '    readonly property bool drawn: part.opened()' "${opened[@]}" '}' > planted/place/Part.qml
handed
says 'Part.qml:4: readonly property bool live: part.provider.launcherOpen && part.provider.wanted'
says 'Part.qml:5: readonly property bool shown: part.provider.launcher.open'
says 'Part.qml:6: readonly property var keys: part.provider.heldKeys() (through heldKeys'
says 'Part.qml:7: readonly property bool drawn: part.opened() (through opened'

# A folder whose only QML is neither a source nor a part holds nothing to read.
printf '%s\n' 'Item {' '    property bool live: launcher.open' '}' > planted/place/Part.qml
says 'holds no launcher source'

# What may stand: launcherOpen alone, or-ed on its line and from the one
# before, and negated; openHere beside something else, in a source and in
# its part, though it reads the launcher's own open itself; the launcher's
# own open where no launcher counts as open; a function, a handler, an arrow
# on its line and in a block, a comment, a string, a template's words and
# a string in what it works out that read it; a write to it, in a function
# a binding calls; one of
# Provider.qml's the source writes again; and a file that is neither a
# source nor a part.
template="\`launcher.open \${said(\"launcher.open\")}\`"
source_of \
  '    readonly property bool live: provider.launcherOpen' \
  '    readonly property bool kept: provider.launcherOpen || provider.wanted' \
  '    readonly property bool either: provider.wanted ||' '        launcherOpen' \
  '    readonly property bool resting: !launcherOpen && reading' \
  "    readonly property string named: $template" \
  '    readonly property var keys: heldKeys()' \
  '    function heldKeys() {' '        return [];' '    }' \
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
handed
"$python" "$script" planted
# A function waits only while a binding calls it as a reader of the
# launcher's open: look, which none calls, waits for nothing.
says 'place/Source.qml look waits 1 times, and 0 bindings call it' 'place/Source.qml look 1'
# One waiting in a file that is gone, or a source no longer, is told too.
says 'place/Gone.qml look waits 1 times, and 0 bindings call it' 'place/Gone.qml look 1'
says 'place/Surface.qml look waits 1 times, and 0 bindings' 'place/Surface.qml look 1'

# A bound function reading the launcher's open passes while it waits as
# many times as bindings call it, and fails waiting fewer or more.
source_of '    readonly property bool live: opened()' \
  '    readonly property bool drawn: provider.opened() && provider.wanted' "${opened[@]}"
"$python" "$script" planted 'place/Source.qml opened 2'
says 'Source.qml:4: readonly property bool drawn: provider.opened() && provider.wanted (through' \
  'place/Source.qml opened 1'
says 'place/Source.qml opened waits 3 times, and 2 bindings call it' 'place/Source.qml opened 3'

"$python" "$script" "$sources" "$@"
