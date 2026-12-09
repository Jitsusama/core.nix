// How the launcher's picks are kept (Picks.qml keeps them): how much they
// still count as they fade, a pick made, and the table each of its two
// files is read into, the latches' as the picks', kept apart from the QML
// so Qt's own engine holds it (tests/ranking.qml).
.pragma library
.import "Rank.js" as Rank

// What one pick entry ({ n: its fading count when last picked, t: when })
// counts at `now`, halved every `halfLife` milliseconds since, so habits
// that change are followed and old ones fade.
function fade(entry, now, halfLife) {
    return entry.n * 0.5 ** ((now - entry.t) / halfLife);
}

// One more pick of `thing` for `query`, made in `picks` itself, a table
// with no prototype (Rank.js's byTyped), since a query is what was typed:
// `n` its fading count now plus this one, `c` every pick and `t` when.
// `when` is { now, halfLife }, as `fade` takes them. The query is read and
// kept as the table's own whatever table is given: held only by the table
// having no prototype, the same read made of a plain one, as a slip where
// Picks.qml makes its tables would hand over, took Object itself for
// "constructor"'s picks and wrote the pick onto it, every case standing
// (a council, 2026-12-09). Qt's engine has no Object.hasOwn.
function pickedFor(picks, query, thing, when) {
    const answers = Object.keys(picks).includes(query) ? picks[query] : {};
    const entry = answers[thing];
    answers[thing] = entry
        ? { n: fade(entry, when.now, when.halfLife) + 1, c: entry.c + 1, t: when.now }
        : { n: 1, c: 1, t: when.now };
    Object.defineProperty(picks, query,
        { value: answers, enumerable: true, writable: true, configurable: true });
}

// Whether `value` is a table: an object, and no list.
function isTable(value) {
    return value !== null && typeof value === "object" && !Array.isArray(value);
}

// Whether a query's row in the picks' file is one a pick can be read from:
// a table of entries, each a table. What each entry holds isn't weighed,
// since a count the file kept as null reads as none and throws nothing.
function isPicked(row) {
    return isTable(row) && Object.values(row).every(isTable);
}

// Whether a query's row in the latches' file is: the key of the row it was
// left on, or `{ on }` as a launcher before kept it (Rank.js's heldOn).
function isLatch(row) {
    return typeof row === "string" || (isTable(row) && typeof row.on === "string");
}

// The table a file kept by what was typed, the picks' or the latches', as
// Rank.js's byTyped makes one. `says` is { keeps, unread, dropped }. The
// table is empty where the file is, or isn't there; and where it can't be
// read or holds no table, a list being none, which `unread` is told with
// the error. A query whose row `keeps` says isn't one (isPicked, isLatch)
// is left out, and `dropped` told those left out: kept, a row that was
// null threw at every search and at every pick before the file was written
// again, so the launcher never healed, and nothing named the file (the
// same council). Read here rather than in Picks.qml, where no case reached
// a member's name or a file that can't be read: with that read made plain,
// the first pick for "constructor" after a start went onto Object itself
// and every case stood.
function readTyped(text, says) {
    const table = Rank.byTyped({});
    if (typeof text !== "string" || text === "") {
        return table;
    }
    let read = null;
    try {
        read = JSON.parse(text);
    } catch (error) {
        says.unread(error);
        return table;
    }
    if (!isTable(read)) {
        says.unread(new TypeError("it holds no table"));
        return table;
    }
    const dropped = Object.keys(read).filter(query => !says.keeps(read[query]));
    for (const query of Object.keys(read)) {
        if (!dropped.includes(query)) {
            table[query] = read[query];
        }
    }
    if (dropped.length > 0) {
        says.dropped(dropped);
    }
    return table;
}

// How much each row's been picked lately, whatever for: key -> picks,
// each faded as `fade` has it. A pick inside a step was of the step's own
// row too, which is counted for what opened it, as Picks.qml's counts()
// has it, so it's left out.
function lately(picks, now, halfLife) {
    const out = {};
    for (const asked of Object.keys(picks)) {
        if (Rank.isStepped(asked)) {
            continue;
        }
        for (const key of Object.keys(picks[asked])) {
            out[key] = (out[key] ?? 0) + fade(picks[asked][key], now, halfLife);
        }
    }
    return out;
}
