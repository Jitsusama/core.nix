.pragma library

// The asks Joel put off with Not Now, as Sessions.qml keeps them through
// the shell's restarts: one for each session, by its address in capitals.
// Each says the name of the ask he put off, as the agents daemon names one
// (who asks, and its own id or its kind and when it began: its `known`),
// its kind, and whether he has been to that session since.
//
// pi's harness stamps a new beginning each time a session takes a turn
// and ends wanting him again, so held to the name alone an ask he put off
// was back at each (four times in 106 minutes from one session,
// 2026-12-07; Joel, 2026-12-06: a row he takes out "stays gone"). Until
// he has been to its session, an ask of the same kind there is the same
// ask. Once he has, the name standing then is the one put off, and what
// the session asks after needs him: the same rule a session's ask under
// For You's Agents keeps once that row is taken out
// (launcher/ForYouGone.js).
//
// One kept before kinds were is a bare name, held to that name alone.

// How many are remembered at most, the newest kept, so the file they are
// kept in never grows without end as sessions come and go.
const KEPT = 500;

// One as it's kept, read: null where it's none.
function entryOf(kept) {
    if (typeof kept === "string") {
        return kept === "" ? null : { known: kept, kind: "", visited: true };
    }
    const known = typeof kept?.known === "string" ? kept.known : "";
    if (known === "") {
        return null;
    }
    return { known, kind: String(kept.kind ?? ""), visited: kept.visited === true };
}

// Whether `ask` there, the daemon's want record (its `known` and, as
// `wants`, its kind), is the one put off.
function same(entry, ask) {
    const known = String(ask?.known ?? "");
    if (entry === null || known === "") {
        return false;
    }
    if (entry.known === known) {
        return true;
    }
    return !entry.visited && entry.kind !== "" && entry.kind === String(ask?.wants ?? "");
}

// Whether Joel put off the ask the session at `address` stands on.
function isLeft(was, address, ask) {
    return same(entryOf(was?.[String(address).toUpperCase()]), ask);
}

// The asks put off with one more, the last put off kept last; one with no
// name leaves them as they were.
function left(was, address, ask) {
    const known = String(ask?.known ?? "");
    const at = String(address).toUpperCase();
    if (known === "") {
        return was ?? {};
    }
    const next = {};
    const others = Object.keys(was ?? {}).filter(each => each !== at);
    for (const each of others.slice(-KEPT)) {
        next[each] = was[each];
    }
    next[at] = { known, kind: String(ask?.wants ?? ""), visited: false };
    return next;
}

// Those that still stand, given the daemon's want records by address: one
// whose session now asks something else is let go; one whose session says
// no want now is kept, since one starting again says its ask as it was.
function standing(was, records) {
    const next = {};
    for (const at of Object.keys(was ?? {})) {
        const now = records?.[at];
        if (now === undefined || same(entryOf(was[at]), now)) {
            next[at] = was[at];
        }
    }
    return next;
}

// The same once Joel has been to the session at `address`, `ask` what it
// stands on then, if anything: the one put off is from then that name
// alone, so what stands stays out and the next it raises needs him.
// Where he was there until `at`, in milliseconds, an ask begun after is
// none he saw, and the name he put off is kept. One been to already, or
// a session with none put off, changes nothing, and `was` itself is given
// back.
function visited(was, address, ask, at) {
    const where = String(address).toUpperCase();
    const entry = entryOf(was?.[where]);
    if (entry === null || entry.visited) {
        return was ?? {};
    }
    const seen = same(entry, ask) && !(Date.parse(String(ask?.since ?? "")) > at);
    const next = Object.assign({}, was);
    const known = seen ? String(ask.known) : entry.known;
    next[where] = { known, kind: entry.kind, visited: true };
    return next;
}

// The addresses whose ask is put off and whose session he hasn't been to
// since, for what watches where he goes to ask of those alone.
function unvisited(was) {
    return Object.keys(was ?? {}).filter(at => entryOf(was[at])?.visited === false);
}

// The asks put off as their file keeps them; anything else there, or a
// file that isn't one, is none.
function read(text) {
    let parsed = null;
    try {
        parsed = JSON.parse(text);
    } catch (_unread) {
        parsed = null;
    }
    const next = {};
    const held = parsed !== null && typeof parsed === "object" && !Array.isArray(parsed)
        ? parsed : {};
    for (const at of Object.keys(held)) {
        const entry = entryOf(held[at]);
        if (entry !== null && at !== "__proto__") {
            next[at] = typeof held[at] === "string" ? held[at] : entry;
        }
    }
    return next;
}
