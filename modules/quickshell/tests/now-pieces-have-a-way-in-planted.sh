# shellcheck shell=bash
# Sees now-pieces-have-a-way-in.sh name each of seven pieces planted with
# a miss and pass an eighth whose acts are right in shapes the pieces
# don't write yet. The misses: an act that stays, said above its run past
# a chord's braces (Stays) or under it (Under); one saying no place, its
# run an arrow (Unsaid) or a method (Method); one whose run goes into
# another place, named in a function's body (Elsewhere) or through an
# optional chain in single quotes (Chained); and one whose run is a
# function of the piece's own and whose stays isn't written as true
# (Referred). A rule that passed the pieces as they stand could as well be
# reading none of them.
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
cat > "$work/planted/Right.qml" <<'EOF'
Piece {
    active: true
    actions: [{
        name: "End It Now",
        stays: true,
        run: () => Quiet.end()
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
        run: function () {
            Quiet.clear();
        }
    }]
    function show(shell) {
        shell.launcher.into("bluetooth");
    }
}
EOF

if bash "$held" "$work/planted" 2> "$work/said"; then
  echo "the pieces planted with an act that says no place, or stays, passed" >&2
  exit 1
fi
named=$(cut -d ' ' -f 1 "$work/said" | sort -u | tr '\n' ' ')
wrong="Chained.qml Elsewhere.qml Method.qml Referred.qml Stays.qml Under.qml Unsaid.qml "
if [[ $named != "$wrong" ]]; then
  echo "of the planted pieces, these failed rather than the seven planted wrong: $named" >&2
  cat "$work/said" >&2
  exit 1
fi
