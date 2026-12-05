.pragma library
.import "Most.js" as Most

// What an arrow's move spent, for its key's line in the journal. An arrow
// searches nothing: its "searching" is the one write that moves the
// selection, with every handler and binding that write wakes, said as one
// number. Joel's ↓ held at home took 110, 112 and 153 ms of it on its
// fifth press, three openings in two days (2026-12-04 and 05), his thread
// running all the while, and nothing said where: the keys lab, whose home
// holds ten rows, moves in 1 to 7. So a move that took long says its
// parts: placing the selection's ground, showing its row, what follows the
// selection changing, and the rest, which is what reads the selection; and
// how many rows the list built and each source made meanwhile.
// modules/quickshell/tests/arrowed.qml holds it in Qt's engine.

// How long a move takes before its parts are said, in ms: twice what
// design.md gives a key's own work.
const SAID_FROM = 8;

// How many sources a move names for the rows they made.
const NAMED = 8;

// How many of a frame's moves its line says: the slowest and one more.
const FRAMED = 2;

// The parts a move times, in the order they're said, each with its words.
const PARTS = [
    ["placing", "placing its ground"],
    ["showing", "showing its row"],
    ["following", "following it"]
];

// A move begun `at`, with the rows each source had made by then and how
// many the list had built.
function begun(at, made, built) {
    return { at, made, built, parts: {}, spans: [] };
}

// A part of the move under way, from `from` to `to`, added to what that
// part spent before, since a selection landing on a heading moves again.
// A part that ran inside it has said its own time already and is taken
// off, so the parts never add up past the move. With no move under way,
// as when a search selects a row, nothing is kept.
function spent(move, part, from, to) {
    if (move) {
        const inside = move.spans.filter(span => span.from >= from);
        const own = to - from - inside.reduce((sum, span) => sum + span.ms, 0);
        move.spans.push({ from, ms: own });
        move.parts[part] = (move.parts[part] ?? 0) + own;
    }
}

// The parts a move timed, by name, for a case to hold the launcher to
// timing each, whatever each took.
function reported(move) {
    return PARTS.map(([part]) => part)
        .filter(part => part in move.parts)
        .join(" ");
}

// How many more rows each source has made than it had, by its name.
function madeSince(before, now) {
    const made = {};
    for (const name of Object.keys(now)) {
        made[name] = now[name] - (before[name] ?? 0);
    }
    return made;
}

// What a move spent, in words, or nothing for a move ended, `at`, before
// `from` ms, SAID_FROM unless a case asks for every move. `ending` gives
// what each source has made by now and how many rows the list has built,
// asked only of a move that's said.
function spoken(move, at, ending, from = SAID_FROM) {
    const took = at - move.at;
    if (took < from) {
        return "";
    }
    const timed = PARTS.map(([part, words]) => [Math.round(move.parts[part] ?? 0), words]);
    const rest = Math.max(0, Math.round(took) - timed.reduce((sum, [ms]) => sum + ms, 0));
    const now = ending();
    const made = madeSince(move.made, now.made);
    const rows = Object.values(made).reduce((sum, each) => sum + Math.max(each, 0), 0);
    const which = rows > 0 ? ` (${Most.said(made, NAMED)})` : "";
    return `${timed.map(([ms, words]) => `${ms} ${words}`).join(", ")}, ${rest} in what`
        + ` reads the selection; ${now.built - move.built} rows built, ${rows} made${which}`;
}

// A move's parts as its key's line says them after "searching", or
// nothing for a move that says none.
function said(move, at, ending, from = SAID_FROM) {
    const words = spoken(move, at, ending, from);
    return words === "" ? "" : ` (${words})`;
}

// A move ended, as its key carries it to its frame: the parts it timed,
// how long it took and what it says of them.
function ended(move, at, ending, from = SAID_FROM) {
    return {
        parts: reported(move),
        took: Math.round(at - move.at),
        spoken: spoken(move, at, ending, from)
    };
}

// A move as its frame's line words it: plainly where it's the line's own
// key's and leads, as its own where another leads, and else as an earlier
// key's, with how long it took, since the line's "searching" isn't its.
function worded(move, own, leads) {
    if (!own) {
        return `a key before it in its frame moved in ${move.took} ms: ${move.spoken}`;
    }
    return leads ? move.spoken : `its own: ${move.spoken}`;
}

// What a frame's line says of its keys' moves, each what `ended` gave,
// oldest first, or null for a key that moved nothing: the parts the newest
// move timed, for a case, and the moves that say anything, the slowest
// first, since the stall is what the line is for, and at most FRAMED. The
// line is its frame's newest key's, and a held arrow's next repeat can be
// drawn in the frame of the move that stalled, so a move of an earlier key
// is said as that key's rather than dropped, and a frame that drew more
// than one key says how many, so a stall several repeats share reads as
// one frame's and not one slow key's.
function framed(moves) {
    const last = moves[moves.length - 1];
    const moved = moves.filter(move => move);
    const saying = moved
        .filter(move => move.spoken !== "")
        .sort((one, other) => other.took - one.took)
        .slice(0, FRAMED);
    let line = saying.map((move, nth) => worded(move, move === last, nth === 0)).join("; and ");
    if (line !== "" && moves.length > 1) {
        line += `; its frame drew ${moves.length} keys`;
    }
    return {
        parts: moved[moved.length - 1]?.parts ?? null,
        said: line === "" ? "" : ` (${line})`
    };
}
