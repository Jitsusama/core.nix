// What Joel took out of For You with d, of the rows other sources give it
// (ForYou.js's given), which say no ending of their own: every row that
// stands in For You asking for him goes on one key and stays gone until
// the thing itself changes in a way that matters to him (Joel,
// 2026-12-06: rows "that are not removable"). Kept by each row's key with
// what it said when he took it out, so the same thing said again stays
// out and one that says something new is back. Apart from the view, so
// tests/for-you.qml holds it in Qt's own engine.
.pragma library

// How many are remembered at most, the newest kept, so the file they are
// kept in never grows without end.
const KEPT = 500;

// What a given row says that matters to Joel: what its source names as
// that (`forYou.says`), as an ask whose name is hidden while a screen is
// shared is still the same ask, else its name and its side, as Passwords'
// to-do says how many are breached at its side.
function said(row) {
    const says = row?.forYou?.says;
    if (typeof says === "string" && says !== "") {
        return says;
    }
    return JSON.stringify([row?.name ?? "", row?.side ?? ""]);
}

// Whether Joel took this row out and it still says what it did then. A
// row with no key is never out, since nothing would tell it from another.
function isGone(gone, row) {
    const key = String(row?.key ?? "");
    return key !== "" && gone?.[key] === said(row);
}

// Those taken out with one more, the last taken out kept last.
function taken(gone, row) {
    const key = String(row?.key ?? "");
    if (key === "") {
        return gone ?? {};
    }
    const next = {};
    const others = Object.keys(gone ?? {}).filter(each => each !== key);
    for (const each of others.slice(-KEPT)) {
        next[each] = gone[each];
    }
    next[key] = said(row);
    return next;
}

// Those taken out without this row, as u puts it back.
function putBack(gone, row) {
    const key = String(row?.key ?? "");
    const next = {};
    for (const each of Object.keys(gone ?? {})) {
        if (each !== key) {
            next[each] = gone[each];
        }
    }
    return next;
}

// Those that still stand, given the rows the sources give now: one whose
// row says something else now is let go, so it can't be held out later by
// what it once said; one no source gives now is kept, since a source
// starting again gives its row as it was.
function standing(gone, rows) {
    const next = {};
    const now = {};
    for (const row of rows ?? []) {
        now[String(row?.key ?? "")] = said(row);
    }
    for (const key of Object.keys(gone ?? {})) {
        if (!(key in now) || now[key] === gone[key]) {
            next[key] = gone[key];
        }
    }
    return next;
}

// What the sources give (ForYou.js's given) without what he took out:
// those still to do that he didn't, and those done as they were.
function without(given, gone) {
    return {
        waiting: (given?.waiting ?? []).filter(one => !isGone(gone, one.row)),
        done: given?.done ?? []
    };
}

// Those taken out as their file keeps them, what each said by its key;
// anything else there, or a file that isn't one, is none.
function read(text) {
    let parsed = null;
    try {
        parsed = JSON.parse(text);
    } catch (_unread) {
        parsed = null;
    }
    const whole = parsed !== null && typeof parsed === "object" && !Array.isArray(parsed);
    const held = whole ? parsed : {};
    const next = {};
    for (const key of Object.keys(held)) {
        if (typeof held[key] === "string" && key !== "" && key !== "__proto__") {
            next[key] = held[key];
        }
    }
    return next;
}

// Whether a row says an ending of its own among its actions, as the safe
// word's Leave It is, which d does and nothing here is added to.
function endsItself(row, actions) {
    return row?.act === "ending" || (actions ?? []).some(one => one?.act === "ending");
}
