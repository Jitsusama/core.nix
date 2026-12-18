// What the asks Joel cleared with dd say (WantsLeft.js says what one
// holds): that he cleared it, written at his side at the press, and
// whether its session has been told so, which it is owed once and from
// this record, so a shell that stops before the telling still owes it
// (DM2UB0's terms, 2026-12-18: his clearing is recorded at his side and
// ends the thing everywhere; nothing puts its row back unless what it
// asks changed). One cleared stands in no list of his but History, where
// one saved stands in Later, and both are kept in the one record. A
// clear on an ask still served is never let go for room. And what he
// took out of For You by dd on Agents' row, before dd on a row that
// holds rows was refused, is carried into the record as cleared, so
// nothing he took out returns because a program changed its rule.
// Apart from Sessions.qml, so tests/wants-cleared.qml holds it in Qt's
// own engine.
.pragma library
.import "WantsSaved.js" as Saved

// `entry`, one as WantsLeft.js reads it, with what `from`, the one it was
// read or made from, says of a clearing: that it is one, and the row it
// was carried from where it says one whole (rowOf).
function carried(entry, from) {
    const cleared = from?.cleared === true ? Object.assign(entry, { cleared: true }) : entry;
    const row = rowRead(from?.row);
    return row === null ? cleared : Object.assign(cleared, { row });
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

// How a session's ask was named in the record of what Agents' row held
// as he took it out (launcher/ForYouAsks.js's wantNamed, kept by
// launcher/ForYouGone.js until dd on that row was refused): its
// session's address, the kind of ask and since when, behind a mark of
// when he cleared it or that he had been to its session since.
const WANT = "want:";
const VISITED = "visited ";
const CLEARED = "cleared ";
const WANT_PARTS = 3;

// How long such a name stood for what its session raised, from his d,
// in milliseconds: the twelve hours it was kept under, read here only to
// carry it as what it stood for then.
const STOOD_FOR = 43_200_000;

// What such a name says, or null where it names no session's ask.
function named(name) {
    const visited = name.startsWith(VISITED);
    const marked = name.startsWith(CLEARED);
    const rest = visited ? name.slice(VISITED.length) : marked ? name.slice(CLEARED.length) : name;
    const cut = marked ? rest.indexOf(" ") : -1;
    const bare = rest.slice(cut + 1);
    if (!bare.startsWith(WANT)) {
        return null;
    }
    const parts = bare.split(":");
    const at = marked ? Number(rest.slice(0, Math.max(cut, 0)) || Number.NaN) : Number.NaN;
    return { bare, address: parts[1], kind: parts[2], visited,
        since: parts.slice(WANT_PARTS).join(":"), at: Number.isFinite(at) ? at : null };
}

// Whether a name Agents' row kept is a session's ask.
function isAsk(name) {
    return named(String(name)) !== null;
}

// The record with each ask among `names` carried in as cleared and owed
// its telling, as any clear is, and how many were (`count`). Each
// stands for what its name stood for (`row`): one he had been to since,
// the ask of that very start; any other, an ask of its kind raised
// within twelve hours of his d, or of its own start where it says no d,
// or whenever where it says no time at all. It takes the name and the
// sum of the ask it stands for once that is served (WantsLeft.js's
// standing). A session's other entries are kept beside it.
function carriedIn(was, names) {
    const next = Object.assign({}, was);
    let count = 0;
    for (const one of names.map(name => named(String(name)))
        .filter(read => read !== null && read.address !== "__proto__")) {
        const began = one.at ?? Date.parse(one.since);
        const until = Number.isFinite(began) ? began + STOOD_FOR : null;
        const entry = { known: `carried ${one.bare}`, kind: one.kind,
            at: Number.isFinite(began) ? began : 0, cleared: true, told: false,
            row: one.visited ? { since: one.since } : { until } };
        const beside = Saved.each(next[one.address])
            .filter(kept => !(typeof kept === "object" && kept?.known === entry.known));
        next[one.address] = beside.length === 0 ? entry : beside.concat([entry]);
        count += 1;
    }
    return { record: next, count };
}

// The row a carried entry says it came from, read: null where it says
// none whole, as anything else in a file anyone can write.
function rowRead(row) {
    if (typeof row?.since === "string") {
        return { since: row.since };
    }
    return row !== null && typeof row === "object"
        && (row.until === null || Number.isFinite(row.until)) ? { until: row.until } : null;
}

// Whether `ask`, the daemon's want record, is what `entry`, one carried
// from Agents' row, stands for.
function stoodFor(entry, ask) {
    if (entry.kind !== String(ask?.wants ?? "")) {
        return false;
    }
    const since = String(ask?.since ?? "");
    return typeof entry.row.since === "string" ? entry.row.since === since
        : entry.row.until === null || !(Date.parse(since) > entry.row.until);
}

// The journal's sentences of an ask he cleared, each of one ask,
// { address, since } as its session's record says them, quoted whole as
// every text the shell was handed is: that he cleared it; that its
// session is told, or is owed the telling still and why (`how`, as
// `telling` says, "told" once the node has put it and "untold" where it
// didn't); that his u took the clearing back; that it is back in what
// needs him, asking something new, `at` when he cleared it; and how
// many were carried in from Agents' row.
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

function carriedSaid(count) {
    return `launcher: ${Number(count)} ${count === 1 ? "ask" : "asks"} taken out earlier by dd `
        + `on Agents' row ${count === 1 ? "is" : "are"} carried into the record of asks cleared`;
}
