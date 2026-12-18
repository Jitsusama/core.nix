// What the asks Joel put off (WantsLeft.js says what one holds) say of
// For You's Later, where each stands from the press that put it off:
// whether its session has been told so, which it is owed once and from
// this record, so a shell that stops before the telling still owes it
// (DM2UB0's terms, 2026-12-18: the saving is written at his side at the
// press, and its telling is owed from that record); when he saved it,
// which its row in Later says at its side; and the record without one
// he brought back. One kept before any was told says nothing of a
// telling and is owed none, so a switch to this tells no session of an
// ask he put off days ago. And what he took out of For You by dd on
// Agents' row, before dd on a row that holds rows was refused, is
// carried into Later as saved, its session told nothing: that press
// meant out for now, and in Later he sees it and can bring it back
// (DM2UB0's ruling, 2026-12-18). Apart from Sessions.qml, so
// tests/wants-saved.qml holds it in Qt's own engine.
.pragma library

// `entry`, one as WantsLeft.js reads it, with what `from`, the one it was
// read or made from, says of its telling, where it says anything, and
// the row it was carried from where it says one whole (rowRead).
function carried(entry, from) {
    const read = typeof from?.told === "boolean" ? Object.assign(entry, { told: from.told })
        : entry;
    const row = rowRead(from?.row);
    return row === null ? read : Object.assign(read, { row });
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
// saved it; with it told, where it is still what the telling was sent
// of, a saving or (`cleared`) a clearing: a saving's line answered
// after he cleared the ask marked the clearing told, which was never
// sent (a council, 2026-12-18); and without the ask, as he brings it back.
function owing(was, address, known) {
    return changed(was, address, known, entry => Object.assign({}, entry, { told: false }));
}

function told(was, address, known, cleared) {
    return changed(was, address, known, entry => (entry.cleared === true) === (cleared === true)
        ? Object.assign({}, entry, { told: true }) : entry);
}

function without(was, address, known) {
    return changed(was, address, known, () => null);
}

// Each ask he saved whose session is owed its telling, with its
// session's address. One he cleared is owed another (WantsCleared.js).
function owed(was) {
    return [].concat(...Object.keys(was ?? {}).map(address => each(was[address])
        .filter(entry => typeof entry === "object" && entry !== null && entry.told === false
            && entry.cleared !== true)
        .map(entry => ({ address, known: String(entry.known ?? "") }))));
}

// When he saved the ask named `known` of the session at `address`, in
// milliseconds: 0 where none is kept, or it says no time.
function savedAt(was, address, known) {
    const entry = each(was?.[String(address).toUpperCase()]).find(one => named(one, known));
    return Number.isFinite(entry?.at) ? entry.at : 0;
}

// How many asks stand saved, each thing a session asks counted by
// itself, none he cleared among them.
function count(was) {
    return Object.keys(was ?? {}).reduce((sum, address) => sum + each(was[address])
        .filter(entry => entry?.cleared !== true).length, 0);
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
function rowNamed(name) {
    const visited = name.startsWith(VISITED);
    const marked = name.startsWith(CLEARED);
    const rest = visited ? name.slice(VISITED.length) : marked ? name.slice(CLEARED.length) : name;
    const cut = marked ? rest.indexOf(" ") : -1;
    const bare = rest.slice(cut + 1);
    if (!bare.startsWith(WANT)) {
        return null;
    }
    const parts = bare.split(":");
    if (!parts[1] || !parts[2]) {
        return null;
    }
    const at = marked ? Number(rest.slice(0, Math.max(cut, 0)) || Number.NaN) : Number.NaN;
    return { bare, address: parts[1], kind: parts[2], visited,
        since: parts.slice(WANT_PARTS).join(":"), at: Number.isFinite(at) ? at : null };
}

// Whether a name Agents' row kept is a session's ask.
function isAsk(name) {
    return rowNamed(String(name)) !== null;
}

// The record with each ask among `names` carried in as saved for later,
// from his d where its name says when, and how many were (`many`). It
// says nothing of a telling, so its session is owed none. Each stands
// for what its name stood for (`row`): one he had been to since, the
// ask of that very start; any other, an ask of its kind raised within
// twelve hours of his d, or of its own start where it says no d, or
// whenever where it says no time at all. It takes the name and the sum
// of the ask it stands for once that is served (WantsLeft.js's
// standing). A session's other entries are kept beside it.
function carriedIn(was, names) {
    const next = Object.assign({}, was);
    let many = 0;
    for (const one of names.map(name => rowNamed(String(name)))
        .filter(read => read !== null && read.address !== "__proto__")) {
        const began = one.at ?? Date.parse(one.since);
        const until = Number.isFinite(began) ? began + STOOD_FOR : null;
        const entry = { known: `carried ${one.bare}`, kind: one.kind,
            at: Number.isFinite(began) ? began : 0,
            row: one.visited ? { since: one.since } : { until } };
        const beside = each(next[one.address])
            .filter(kept => !(typeof kept === "object" && kept?.known === entry.known));
        next[one.address] = beside.length === 0 ? entry : beside.concat([entry]);
        many += 1;
    }
    return { record: next, many };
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

// The journal's sentences of an ask saved for later, each of one ask,
// { address, since } as its session's record says them, quoted whole as
// every text the shell was handed is: that he saved it, with how many
// asks then stand in Later; that its session is told, or is owed the
// telling still and why; that it left Later, by `why`, his bringing it
// back ("back"), his u ("undone"), the daemon keeping as many as it will
// and so not this one ("full"), his clearing it there ("cleared") or
// its session asking it no more; that it is back in what needs him,
// asking something new, `at` when he saved it, said as no time where
// its record says none, as the daemon's alone does; and how many were
// carried in from Agents' row.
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
            : why === "cleared" ? "cleared there"
            : "its session asks it no more"}; asks standing in Later: ${Number(standing)}`;
}

function backSaid(ask) {
    return `launcher: an ask of ${JSON.stringify(ask.address)} saved for later at `
        + `${JSON.stringify(ask.at > 0 ? new Date(ask.at).toISOString() : "")} is back, `
        + "asking something new";
}

function carriedSaid(many) {
    return `launcher: ${Number(many)} ${many === 1 ? "ask" : "asks"} taken out earlier by dd `
        + `on Agents' row ${many === 1 ? "is" : "are"} carried into Later as saved`;
}
