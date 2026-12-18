// The dones of Joel's that their sessions turned back, for
// WaitingWord.js, which weighs a to-do back under his word by them:
// which turning back a return is, the first turnings remembered, and
// the journal's count of them. They were WaitingWord.js's own until
// 2026-12-18, when it grew past what one file holds. Kept apart from
// Quickshell's types so its cases run in Qt's own engine
// (tests/waiting-word.qml).
.pragma library

// How many turnings back are remembered, the newest: a to-do's stays
// while its mark does, and one whose to-do is gone is never met again.
const TURNS = 64;

// The first turnings back remembered (`turned`, by to-do) with that of
// the to-do `id`, `at`.
function turnKept(turned, id, at) {
    const others = Object.keys(turned).filter(one => one !== id);
    const next = {};
    for (const one of others.slice(Math.max(0, others.length - (TURNS - 1)))) {
        next[one] = turned[one];
    }
    next[id] = at;
    return next;
}

// Which turning back a return is, by the first its mark names
// (`turned.at`) and those remembered: the "first" of that mark; one
// more under it, turned back "again" after a done he gave since; or
// "unread", where the mark names no time that can be read, which rings
// nothing rather than ring unsure.
function turnOf(remembered, id, turned) {
    if (turned.at === null) {
        return "unread";
    }
    return remembered[id] === turned.at ? "again" : "first";
}

// The journal's count of dones turned back, none yet.
const NO_TURNS = { all: 0, owed: 0, again: 0, both: 0 };

// The counts with one more, the `turn` it is, a bell `owed` it or not,
// and whether that bell stands for a changed ask as well (`both`).
function turnCounted(turns, turn, owed, both) {
    return { all: turns.all + 1, owed: turns.owed + (owed ? 1 : 0),
        again: turns.again + (turn === "again" ? 1 : 0), both: turns.both + (both ? 1 : 0) };
}

// The journal's line of the four, which is counted from it.
function turnsLine(turns) {
    return `dones turned back by their sessions: ${turns.all}; owed a bell: ${turns.owed};`
        + ` turned back again: ${turns.again}; a turning and a changed ask rung as one:`
        + ` ${turns.both}`;
}

// What the journal is told of the bell of a done turned back, by the
// `turn` it is (turnOf).
const TURN_RINGS = { first: "its first turning back, so it rings once",
    again: "turned back before, so it rings nothing",
    unread: "when it was first turned back can't be read, so it rings nothing" };
