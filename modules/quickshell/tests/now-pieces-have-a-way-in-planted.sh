# shellcheck shell=bash
# Sees now-pieces-have-a-way-in.sh name each of three pieces planted with
# a miss, an act that stays, one saying no place and one whose run goes
# into another, and pass a fourth whose acts are right in shapes the
# pieces don't write yet: a run's fields in another order, a chord's
# braces between them, a run written as a function. A rule that passed the
# pieces as they stand could as well be reading none of them.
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
    }, { name: "Show", run: shell => piece.show(shell), into: "bluetooth" }]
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
if [[ $named != "Elsewhere.qml Stays.qml Unsaid.qml " ]]; then
  echo "of the planted pieces, these failed rather than the three planted wrong: $named" >&2
  cat "$work/said" >&2
  exit 1
fi
