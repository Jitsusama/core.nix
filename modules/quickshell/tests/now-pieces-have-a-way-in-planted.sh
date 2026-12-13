# shellcheck shell=bash
# Sees now-pieces-have-a-way-in.sh name each of sixteen pieces planted
# with a miss and pass two whose acts are right, one in shapes the pieces
# don't write yet. The misses: a piece that shows a line with no way in
# at all (Bare), which is the rule's first half; an act that stays, said
# above its run past a chord's braces (Stays), under it (Under), short
# with no value before a comma (Short), its closing brace (Closing) or
# its line's end (Last), with a space before its colon (Spaced) or as
# false or something else (Either); one saying
# no place, its run an arrow (Unsaid) or a method (Method); one whose run
# goes into another place, named in a function's body (Elsewhere), through
# an optional chain in single quotes (Chained) or as the second of two it
# names (Second); and one whose run is a function of the piece's own and
# whose stays isn't written as true (Referred); and one that stays and
# hands the launcher on with no place said, in a piece that never asks
# whose Return it was (Unasked), or in one that asks and whose run goes
# to a place all the same (Wandered). Of the two planted right, one
# stays and hands the launcher to a function that asks whose Return it
# was, going nowhere (Asked), and the other
# holds an act that takes nothing and calls another thing's `run`, which
# is no run of its own, one with a field whose name ends in run, and one
# that may stay, said short as its braces end. Each is named for the miss it was planted with,
# so one caught for another miss fails too. A rule that passed the pieces
# as they stand could as well be reading none of them.
# usage: now-pieces-have-a-way-in-planted.sh <now-pieces-have-a-way-in.sh>
set -euo pipefail

held=$1
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir "$work/planted"

cat > "$work/planted/Stays.qml" <<'EOF'
Piece {
    active: true
    actions: [{
        stays: true,
        chord: [{ text: "Super" }, { text: "N" }],
        into: "notices",
        run: shell => shell.launcher.into("notices")
    }]
}
EOF
cat > "$work/planted/Under.qml" <<'EOF'
Piece {
    active: true
    actions: [{
        into: "notices",
        run: shell => shell.launcher.into("notices"),
        stays: true
    }]
}
EOF
cat > "$work/planted/Method.qml" <<'EOF'
Piece {
    active: true
    actions: [{
        name: "Show Them",
        run(shell) {
            shell.launcher.into("notices");
        }
    }]
}
EOF
cat > "$work/planted/Chained.qml" <<'EOF'
Piece {
    active: true
    actions: [{
        into: "notices",
        run: shell => shell.launcher?.into('forYou')
    }]
}
EOF
cat > "$work/planted/Referred.qml" <<'EOF'
Piece {
    active: true
    actions: [{ name: "Show", stays: piece.held, into: "bluetooth", run: piece.show }]
    function show(shell) {
        shell.launcher.into("bluetooth");
    }
}
EOF
cat > "$work/planted/Unsaid.qml" <<'EOF'
Piece {
    active: true
    actions: [{
        name: "Show Them",
        run: s => s.launcher.into("notices")
    }]
}
EOF
cat > "$work/planted/Elsewhere.qml" <<'EOF'
Piece {
    active: true
    actions: [{
        into: "notices",
        run: function (shell) {
            shell.launcher.into("forYou");
        }
    }]
}
EOF
cat > "$work/planted/Bare.qml" <<'EOF'
Piece {
    active: true
    text: "degraded"
}
EOF
cat > "$work/planted/Short.qml" <<'EOF'
Piece {
    active: true
    readonly property bool stays: true
    actions: [{ stays, into: "notices", run: shell => shell.launcher.into("notices") }]
}
EOF
cat > "$work/planted/Either.qml" <<'EOF'
Piece {
    active: true
    actions: [{
        stays: false || piece.held,
        into: "notices",
        run: shell => shell.launcher.into("notices")
    }]
}
EOF
cat > "$work/planted/Last.qml" <<'EOF'
Piece {
    active: true
    readonly property bool stays: true
    actions: [{
        into: "notices",
        run: shell => shell.launcher.into("notices"),
        stays
    }]
}
EOF
cat > "$work/planted/Closing.qml" <<'EOF'
Piece {
    active: true
    readonly property bool stays: true
    actions: [{ into: "notices", run: shell => shell.launcher.into("notices"), stays }]
}
EOF
cat > "$work/planted/Spaced.qml" <<'EOF'
Piece {
    active: true
    actions: [{
        stays : true,
        into: "notices",
        run: shell => shell.launcher.into("notices")
    }]
}
EOF
cat > "$work/planted/Second.qml" <<'EOF'
Piece {
    active: true
    actions: [{
        into: "notices",
        run: shell => piece.held ? shell.launcher.into("notices") : shell.launcher.into("forYou")
    }]
}
EOF
cat > "$work/planted/Right.qml" <<'EOF'
Piece {
    active: true
    actions: [{
        name: "End It Now",
        stays: true,
        run: () => Quiet.end()
    }, {
        name: "Later",
        stays: true,
        run: () => HeldTimers.run(then)
    }, {
        into: "notices",
        chord: [{ text: "Super" }, { text: "N" }],
        run: shell => shell.launcher.into("notices")
    }, { name: "Show", run: shell => piece.show(shell), into: "bluetooth" }, {
        stays: false,
        into: "forYou",
        run: ({ launcher }) => launcher?.into('forYou')
    }, {
        name: "Clear",
        overrun: 3,
        run: function () {
            Quiet.clear();
        }
    }, { name: "Hold", run: () => Quiet.hold(), stays }]
    function show(shell) {
        shell.launcher.into("bluetooth");
    }
}
EOF

cat > "$work/planted/Asked.qml" <<'EOF'
Piece {
    active: true
    function say(launcher) {
        if (!Sprouting.fromJoel(launcher))
            return;
        asking = true;
    }
    actions: [{
        name: "Say You're Back",
        stays: true,
        run: shell => piece.say(shell?.launcher)
    }]
}
EOF
cat > "$work/planted/Unasked.qml" <<'EOF'
Piece {
    active: true
    function say(launcher) {
        asking = launcher !== undefined;
    }
    actions: [{
        name: "Say You're Back",
        stays: true,
        run: shell => piece.say(shell?.launcher)
    }]
}
EOF
cat > "$work/planted/Wandered.qml" <<'EOF'
Piece {
    active: true
    function say(launcher) {
        return Sprouting.fromJoel(launcher);
    }
    actions: [{
        name: "Say You're Back",
        stays: true,
        run: shell => piece.say(shell.launcher) && shell.launcher.into("notices")
    }]
}
EOF

if bash "$held" "$work/planted" 2> "$work/said"; then
  echo "the pieces planted with an act that says no place, or stays, passed" >&2
  exit 1
fi
named=$(cut -d ' ' -f 1 "$work/said" | sort -u | tr '\n' ' ')
wrong="Bare.qml Chained.qml Closing.qml Either.qml Elsewhere.qml Last.qml Method.qml "
wrong+="Referred.qml Second.qml "
wrong+="Short.qml Spaced.qml Stays.qml Unasked.qml Under.qml Unsaid.qml Wandered.qml "
if [[ $named != "$wrong" ]]; then
  echo "of the planted pieces, these failed rather than the sixteen planted wrong: $named" >&2
  cat "$work/said" >&2
  exit 1
fi

# Each is failed for the miss it was planted with, by the words the rule
# says of it.
declare -A miss=(
  [Bare.qml]="with no way in"
  [Chained.qml]="says into notices where its run goes into forYou ("
  [Closing.qml]="says stays"
  [Either.qml]="says stays"
  [Elsewhere.qml]="says into notices where its run goes into forYou ("
  [Last.qml]="says stays"
  [Method.qml]="says no into"
  [Referred.qml]="says stays"
  [Second.qml]="says into notices where its run goes into forYou too"
  [Short.qml]="says stays"
  [Spaced.qml]="says stays"
  [Stays.qml]="says stays"
  [Unasked.qml]="says no into"
  [Under.qml]="says stays"
  [Unsaid.qml]="says no into"
  [Wandered.qml]="says no into"
)
for piece in "${!miss[@]}"; do
  if ! grep -F "$piece" "$work/said" | grep -qF "${miss[$piece]}"; then
    echo "$piece was failed, but not for its miss, \"${miss[$piece]}\":" >&2
    grep -F "$piece" "$work/said" >&2
    exit 1
  fi
done
