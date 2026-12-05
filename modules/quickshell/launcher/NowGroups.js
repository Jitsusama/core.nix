// The order Now lists what's on in (Now.qml): by group, top to
// bottom, then by name within each, so what can need Joel always leads
// and a row keeps its place while its group stands (Joel, 2026-10-26,
// finding 15: "Now in its four groups"). Now's own rows, the time, the
// date, the weather and the next meeting, aren't among them; they're
// always last, after every group; and what Now reads of a piece's acts
// to keep its row by. Apart from the launcher, so tests/now-groups.qml
// holds it in Qt's own engine.
.pragma library
.import "Order.js" as Order

// Now's groups, top to bottom: what wants Joel, what reaches other people
// (a call, a share, a recording), what's playing, and the modes he left
// on. A piece names its group (pieces/Piece.qml), which is its kind but
// for one that has a group of its own, as what's playing does.
const GROUPS = ["wants", "onAir", "playing", "leftOn"];

// Where a row's group comes: one Now doesn't know goes after them all,
// rather than ahead of what wants Joel.
function rank(row) {
    const at = GROUPS.indexOf(row.group);
    return at === -1 ? GROUPS.length : at;
}

// The rows, each { group, name } with whatever else it holds, in Now's
// order, the rows given left as they are. A launcher row's own `group`
// says it holds rows (Launcher.qml), so Now's rows are given beside
// their group rather than carrying it.
function ordered(rows) {
    return Order.sorted(rows, Order.then((a, b) => rank(a) - rank(b),
        Order.byName(row => row.name)));
}

// What a piece's acts read as, each by all the launcher makes of it but
// what it runs: Now keeps a piece's row while this and the rest of what
// it shows read the same (Now.qml's pieceSays), so an act read without
// one of these would keep its row as it was made once that changed, as
// one without `into` would keep a row that shuts the card for a way that
// had come to step into a place with it up (pieces/Piece.qml's actions).
function actsRead(acts) {
    return (acts ?? []).map(act => [act.name, act.side ?? "", act.glyph ?? "", act.chord ?? [],
        act.stays ?? false, act.verb ?? "", act.into ?? ""]);
}
