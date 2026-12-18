// What the asks Joel cleared with dd say (WantsLeft.js says what one
// holds): that he cleared it, written at his side at the press, and
// whether its session has been told so, which it is owed once and from
// this record, so a shell that stops before the telling still owes it
// (DM2UB0's terms, 2026-12-18: his clearing is recorded at his side and
// ends the thing everywhere; nothing puts its row back unless what it
// asks changed). One cleared stands in no list of his but History, where
// one saved stands in Later, and both are kept in the one record. A
// clear on an ask still served is never let go for room. Apart from
// Sessions.qml, so tests/wants-cleared.qml holds it in Qt's own engine.
.pragma library
.import "WantsSaved.js" as Saved

// `entry`, one as WantsLeft.js reads it, with what `from`, the one it was
// read or made from, says of a clearing: that it is one.
function carried(entry, from) {
    return from?.cleared === true ? Object.assign(entry, { cleared: true }) : entry;
}

// The asks kept with the one named `known` of the session at `address`
// cleared and owed its telling, as it is from the press. One he had
// saved for later is cleared from there, and owed this telling too.
function clearing(was, address, known) {
    return Saved.changed(was, address, known,
        entry => Object.assign({}, entry, { cleared: true, told: false }));
}

// Each ask he cleared, with its session's address and when he did, in
// milliseconds.
function each(was) {
    return [].concat(...Object.keys(was ?? {}).map(address => Saved.each(was[address])
        .filter(entry => entry?.cleared === true)
        .map(entry => ({ address, known: String(entry.known ?? ""), at: entry.at ?? 0,
            told: entry.told }))));
}

// Each of those whose session is owed its telling.
function owed(was) {
    return each(was).filter(one => one.told === false);
}

// What the telling of a clearing comes to for its session as it is
// listed: "tell" for one awake in reach, which takes a turn to read it;
// "unreached" for one whose machine is out of reach; "parked" for one
// whose process gave back its memory, which is not woken for it and
// reads it as it wakes; and "gone" for one the node lists no more.
// `lists` gives the addresses of each, in capitals: `awake`, `parked`
// and, of either, `unreached`.
function telling(address, lists) {
    const where = String(address).toUpperCase();
    if (lists.unreached.includes(where)) {
        return "unreached";
    }
    return lists.awake.includes(where) ? "tell" : lists.parked.includes(where) ? "parked" : "gone";
}

// How many addresses whose asks are served no more keep a clearing at
// most, the newest kept, so the file never grows without end as
// sessions end with a clearing kept.
const KEPT_UNSERVED = 500;

// The record without the oldest addresses past that bound among those
// that keep a clearing and are none of `served`, the addresses the
// agents daemon serves an ask of now: only a clearing whose ask is
// served no more is let go for room. The same record where none is past.
function fitted(was, served) {
    const clears = address => Saved.each(was[address]).some(entry => entry?.cleared === true);
    const unserved = Object.keys(was ?? {})
        .filter(address => clears(address) && !served.includes(address));
    const past = unserved.slice(0, Math.max(0, unserved.length - KEPT_UNSERVED));
    if (past.length === 0) {
        return was ?? {};
    }
    const next = {};
    for (const address of Object.keys(was).filter(one => !past.includes(one))) {
        next[address] = was[address];
    }
    return next;
}

// The journal's sentences of an ask he cleared, each of one ask,
// { address, since } as its session's record says them, quoted whole as
// every text the shell was handed is: that he cleared it; that its
// session is told, or is owed the telling still and why (`how`, as
// `telling` says, "told" once the node has put it and "untold" where it
// didn't); that his u took the clearing back; and that it is back in
// what needs him, asking something new, `at` when he cleared it.
function clearedSaid(ask) {
    return `launcher: an ask of ${JSON.stringify(ask.address)} raised at `
        + `${JSON.stringify(ask.since)} cleared by him`;
}

function toldSaid(ask, how) {
    return `launcher: an ask of ${JSON.stringify(ask.address)} raised at `
        + `${JSON.stringify(ask.since)} cleared: `
        + `${how === "told" ? "its session is told"
            : how === "parked" ? "its session is parked, so it is told once it wakes"
            : how === "gone" ? "its session is listed no more, so it is told once it is"
            : how === "unreached" ? "its machine is out of reach, so it is told once it is back"
            : "its session took no telling, so it is owed one still"}`;
}

function undoneSaid(ask) {
    return `launcher: an ask of ${JSON.stringify(ask.address)} raised at `
        + `${JSON.stringify(ask.since)} cleared no longer, undone`;
}

function backSaid(ask) {
    return `launcher: an ask of ${JSON.stringify(ask.address)} cleared at `
        + `${JSON.stringify(ask.at > 0 ? new Date(ask.at).toISOString() : "")} is back, `
        + "asking something new";
}
