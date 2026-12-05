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

// A move's parts as its key's line says them after "searching", or
// nothing for a move ended, `at`, before SAID_FROM. `ending` gives what
// each source has made by now and how many rows the list has built, asked
// only of a move that's said.
function said(move, at, ending) {
    const took = at - move.at;
    if (took < SAID_FROM) {
        return "";
    }
    const timed = PARTS.map(([part, words]) => [Math.round(move.parts[part] ?? 0), words]);
    const rest = Math.max(0, Math.round(took) - timed.reduce((sum, [ms]) => sum + ms, 0));
    const ended = ending();
    const made = madeSince(move.made, ended.made);
    const rows = Object.values(made).reduce((sum, each) => sum + Math.max(each, 0), 0);
    const which = rows > 0 ? ` (${Most.said(made, NAMED)})` : "";
    return ` (${timed.map(([ms, words]) => `${ms} ${words}`).join(", ")}, ${rest} in what`
        + ` reads the selection; ${ended.built - move.built} rows built, ${rows} made${which})`;
}
