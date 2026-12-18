// What the asks Joel put off (WantsLeft.js says what one holds) say of
// For You's Later, where each stands from the press that put it off:
// whether its session has been told so, which it is owed once and from
// this record, so a shell that stops before the telling still owes it
// (DM2UB0's terms, 2026-12-18: the saving is written at his side at the
// press, and its telling is owed from that record); when he saved it,
// which its row in Later says at its side; and the record without one
// he brought back. One kept before any was told says nothing of a
// telling and is owed none, so a switch to this tells no session of an
// ask he put off days ago. Apart from Sessions.qml, so tests/wants-saved.qml
// holds it in Qt's own engine.
.pragma library

// `entry`, one as WantsLeft.js reads it, with what `from`, the one it was
// read or made from, says of its telling, where it says anything.
function carried(entry, from) {
    return typeof from?.told === "boolean" ? Object.assign(entry, { told: from.told }) : entry;
}

// Those kept for one session, as they are kept: one, a list, or none.
function each(kept) {
    return Array.isArray(kept) ? kept : kept === undefined || kept === null ? [] : [kept];
}

// Whether `entry`, as kept, is the ask named `known`.
function named(entry, known) {
    return typeof entry === "object" && entry !== null && entry.known === String(known ?? "");
}

// The asks put off with the one named `known` of the session at
// `address` made what `change` gives of it, or taken out where that is
// null; one as itself and more as a list, as WantsLeft.js keeps them. The
// same record where no such ask is kept.
function changed(was, address, known, change) {
    const where = String(address).toUpperCase();
    const kept = each(was?.[where]);
    if (!kept.some(entry => named(entry, known))) {
        return was ?? {};
    }
    const now = kept.map(entry => named(entry, known) ? change(entry) : entry)
        .filter(entry => entry !== null);
    const next = {};
    for (const at of Object.keys(was)) {
        if (at !== where) {
            next[at] = was[at];
        } else if (now.length > 0) {
            next[at] = now.length === 1 ? now[0] : now;
        }
    }
    return next;
}

// The same with that ask's telling owed, as it is from the press that
// saved it; with it told; and without the ask, as he brings it back.
function owing(was, address, known) {
    return changed(was, address, known, entry => Object.assign({}, entry, { told: false }));
}

function told(was, address, known) {
    return changed(was, address, known, entry => Object.assign({}, entry, { told: true }));
}

function without(was, address, known) {
    return changed(was, address, known, () => null);
}

// Each ask whose session is owed its telling, with its session's address.
function owed(was) {
    return [].concat(...Object.keys(was ?? {}).map(address => each(was[address])
        .filter(entry => typeof entry === "object" && entry !== null && entry.told === false)
        .map(entry => ({ address, known: String(entry.known ?? "") }))));
}

// When he saved the ask named `known` of the session at `address`, in
// milliseconds: 0 where none is kept, or it says no time.
function savedAt(was, address, known) {
    const entry = each(was?.[String(address).toUpperCase()]).find(one => named(one, known));
    return Number.isFinite(entry?.at) ? entry.at : 0;
}

// How many asks stand put off, each thing a session asks counted by itself.
function count(was) {
    return Object.keys(was ?? {}).reduce((sum, address) => sum + each(was[address]).length, 0);
}

// What the telling of the ask named `known` comes to for its session as
// it is listed: "tell" for one awake, "parked" for one whose process
// gave back its memory, which a line would wake to do nothing, and
// "gone" for one the node lists no more. `awake` and `parked` are the
// addresses of each, in capitals.
function telling(address, awake, parked) {
    const where = String(address).toUpperCase();
    return awake.includes(where) ? "tell" : parked.includes(where) ? "parked" : "gone";
}

// Which asks stand saved for later, as the journal counts them: each by
// its session's address and its kind, on a line of its own, in order. By
// the kind and never the ask's name, which its session makes anew at each
// turn while the ask is the same (WantsLeft.js), so one raised again is
// not said to have left and come.
function standingSaid(asks) {
    return asks.map(ask => `${String(ask.address).toUpperCase()} ${ask.kind}`).sort().join("\n");
}

// Those of `was`, as standingSaid says them, that `is` holds no more.
function gone(was, is) {
    const held = is === "" ? [] : is.split("\n");
    return (was === "" ? [] : was.split("\n")).filter(line => !held.includes(line));
}

// Why an ask he saved is back in what needs him, where its session asks
// something that isn't it: he has been to its session since, so what it
// asks after needs him ("visited"); the ask was raised twelve hours or
// more after he saved it ("aged", WantsLeft.js's OUT_FOR, `outFor`); or
// what it asks changed ("changed"). `kept` is { at, visited } of the one
// saved and `since` when the one standing was raised, in milliseconds.
function backWhy(kept, since, outFor) {
    return kept.visited ? "visited" : kept.at > 0 && since >= kept.at + outFor ? "aged" : "changed";
}

// The journal's sentences of an ask saved for later, each of one ask,
// { address, since } as its session's record says them, quoted whole as
// every text the shell was handed is: that he saved it, with how many
// asks then stand in Later; that its session is told, or is owed the
// telling still and why; that it left Later, by `why`, his bringing it
// back ("back"), his u ("undone"), the daemon keeping as many as it will
// and so not this one ("full") or its session asking it no more; and
// that it is back in what needs him, by backWhy, `at` when he saved it,
// said as no time where its record says none, as the daemon's alone does.
function savedSaid(ask, standing) {
    return `launcher: an ask of ${JSON.stringify(ask.address)} raised at `
        + `${JSON.stringify(ask.since)} saved for later by him; asks standing in Later: `
        + `${Number(standing)}`;
}

function toldSaid(ask, how) {
    return `launcher: an ask of ${JSON.stringify(ask.address)} raised at `
        + `${JSON.stringify(ask.since)} saved for later: `
        + `${how === "told" ? "its session is told"
            : how === "parked" ? "its session is parked, so it is told once it wakes"
            : how === "gone" ? "its session is listed no more, so it is told once it is"
            : "its session took no telling, so it is owed one still"}`;
}

function leftSaid(ask, why, standing) {
    return `launcher: an ask of ${JSON.stringify(ask.address)} raised at `
        + `${JSON.stringify(ask.since)} left Later, `
        + `${why === "back" ? "brought back by him" : why === "undone" ? "undone"
            : why === "full" ? "the agents daemon saving it no longer"
            : "its session asks it no more"}; asks standing in Later: ${Number(standing)}`;
}

function backSaid(ask, why) {
    return `launcher: an ask of ${JSON.stringify(ask.address)} saved for later at `
        + `${JSON.stringify(ask.at > 0 ? new Date(ask.at).toISOString() : "")} is back, `
        + `${why === "visited" ? "he has been to its session since"
            : why === "aged" ? "raised again twelve hours on" : "asking something new"}`;
}
