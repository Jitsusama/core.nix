// What Joel took out of For You with d, of the rows other sources give it
// (ForYou.js's given), which say no ending of their own: every row that
// stands in For You asking for him goes on one key and stays gone until
// the thing itself changes in a way that matters to him (Joel,
// 2026-12-06: rows "that are not removable"). Kept by each row's key with
// what it said when he took it out, so the same thing said again stays
// out and one that says something new is back. Apart from the view, so
// tests/for-you.qml holds it in Qt's own engine.
.pragma library
.import "ForYouAsks.js" as Asks

// How many are remembered at most, the newest kept, so the file they are
// kept in never grows without end.
const KEPT = 500;

// What the name of a session's ask shown as a look starts with
// (LookWants.js), listed from the sessions' presence.
const WANT_LOOK = "look:want:";
// And of a look a session's presence says stands (LookStands.js), listed
// from the same presence.
const STOOD_LOOK = "look:stood:";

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

// What the key of a record kept by names starts with: the names of what
// was held as he took it out, under one key. Sessions to Reopen is kept
// so, and the looks he read (LOOKS_READ). Until no row in For You held
// rows but a menu, each row that did (Agents, To Look At, To Try and To
// Read) was taken out so too, and what an older record keeps under their
// keys is carried (carried).
const HELD = "on:waitingOnYou:kind:";

// How many looks he read are kept at most, the newest kept, so the
// record never grows without end as looks come and go.
const HELD_NAMES = 200;

// What the key started with that one of Lately's rows, Desktop's or
// Slack's, was kept out of For You by, while such a row stood there for
// its source's critical notices unread: kept by the notices it held
// then. Each critical notice is an entry of its own now, and what an
// older record keeps under these keys is carried (carried).
const LATELY = "on:waitingOnYou:lately:";

// Sessions to Reopen stands at For You's top as one row, and says an
// ending of its own only for the last boot's (Not Now): holding a session
// another machine carried here, or one pi's host gave back, it took no d.
// It's taken out as a row that holds rows is, by the sessions it held
// then: out while it holds none that wasn't there, none of them
// forgotten, and back whole once another comes, being one row whatever
// it holds.
const REOPEN = `${HELD}reopen`;

// What For You bands Sessions to Reopen as: one thing, however many
// sessions it holds, so out, that one item is what's left out.
const REOPEN_ITEM = "agents:to-reopen";

// The key Sessions to Reopen is kept out of For You by.
function reopenKey() {
    return REOPEN;
}

// What names Sessions to Reopen among For You's items.
function reopenItem() {
    return REOPEN_ITEM;
}

// The name one of its sessions is kept by: its id with the offer it came
// in, since pi's id for a session stays its own. One of the last boot's
// is offered by that `boot`, and one carried here, given back, or whose
// window here shut under it, by when it was, so the same session left by
// a later boot, carried here again, or cut from its window again, is one
// that wasn't there.
function reopenNamed(session, boot) {
    const apart = session?.carried?.at ?? session?.released?.at ?? session?.shut?.at;
    return `${session?.id} ${apart === undefined ? `boot ${boot}` : `apart ${apart}`}`;
}

// The names a row held when Joel took it out, or null where he didn't.
function heldThen(gone, key) {
    let names = null;
    try {
        names = JSON.parse(gone?.[key] ?? "null");
    } catch (_unread) {
        names = null;
    }
    return Array.isArray(names) ? names.map(String) : null;
}

// Whether a row holding `names` is out: it holds something, and nothing
// that wasn't there when he took it out (ForYouAsks.js's thereIn).
function holdsOnly(gone, key, names) {
    const then = holdsRows(key) ? heldThen(gone, key) : null;
    return then !== null && names.length > 0 && names.every(Asks.thereIn(then));
}

// The key Agents' row was kept out of For You by, while dd on it took
// out what it held: its record keeps the names of what it held then,
// and those of sessions' asks are carried out of it into Later as
// saved (heldWithout; Now.qml's heldCarried).
function agentsKey() {
    return `${HELD}agent`;
}

// Those taken out with the row `key` keeping only `left` of the names
// it held, and kept no more where that is none.
function heldWithout(gone, key, left) {
    return left.length === 0 ? putBack(gone, { key }) : heldKept(gone, key, left);
}

// Whether a key is a record's kept by the names it held, which alone is
// read as names: a given row's record, in the same file, says its own
// words, which read as names too.
function holdsRows(key) {
    return String(key).startsWith(HELD) || String(key).startsWith(LATELY);
}

// Those taken out with the row `key` kept as holding `names`, as dd on
// Sessions to Reopen takes it out holding its sessions.
function heldKept(gone, key, names) {
    return taken(gone, { key, forYou: { says: JSON.stringify(names) } });
}

// Those taken out with what one d took of the row `key` put back, `was`
// what its record said before that d: the row as it was kept then, or
// not at all where it wasn't. What u puts back.
function heldUntaken(gone, key, was) {
    const next = putBack(gone, { key });
    return typeof was === "string" ? Object.assign(next, { [key]: was }) : next;
}

// Those taken out with `name` no longer among what the row `key` keeps,
// and the row itself where it kept nothing else; the same where it never
// kept it. The thing is asked for by its name whatever it says, so
// whichever stamp it was kept with goes.
function heldBack(gone, key, name) {
    const then = holdsRows(key) ? heldThen(gone, key) : null;
    const left = (then ?? []).filter(kept => Asks.unstamped(kept) !== Asks.unstamped(name));
    if (then === null || left.length === then.length) {
        return gone ?? {};
    }
    return left.length === 0 ? putBack(gone, { key }) : heldKept(gone, key, left);
}

// Those that still stand, given what Sessions to Reopen holds now,
// `held` its sessions' names by its key. Being one thing whatever it
// holds, it is let go once it holds a session that wasn't there, so it
// can't go out again as that one leaves, and kept holding nothing, since
// the same may come back. Every other record stands whatever is held.
function heldStanding(gone, held) {
    const next = {};
    for (const key of Object.keys(gone ?? {})) {
        const names = held?.[key] ?? [];
        if (key !== REOPEN || names.length === 0 || holdsOnly(gone, key, names)) {
            next[key] = gone[key];
        }
    }
    return next;
}

// A look he read that waits only on its session hearing so leaves his
// list at that press (Now.qml's lookLeaves), kept out by its name under
// one key until its session lowers it: the key To Look At's row was
// taken out by while For You had such a row, where each was kept then,
// so what an older record keeps of them stands.
const LOOKS_READ = `${HELD}look`;

// The key the looks he read are kept out by.
function looksReadKey() {
    return LOOKS_READ;
}

// Whether a kept name is a look's that a session's presence lists, its
// ask shown as a look or one its presence says stands: the looks he
// reads off his list, and no other name is kept so.
function sessionsLook(name) {
    return String(name).startsWith(WANT_LOOK) || String(name).startsWith(STOOD_LOOK);
}

// Those taken out with the look `name` read: kept last among the looks
// he read, once, whichever stamp it was kept with before, the oldest
// dropped past the most a record keeps.
function lookRead(gone, name) {
    const others = (heldThen(gone, LOOKS_READ) ?? [])
        .filter(kept => Asks.unstamped(kept) !== Asks.unstamped(name));
    return heldKept(gone, LOOKS_READ,
        others.slice(Math.max(0, others.length + 1 - HELD_NAMES)).concat([name]));
}

// Which of `names` are out as looks he read (ForYouAsks.js's thereIn).
function readOut(gone, names) {
    const then = heldThen(gone, LOOKS_READ);
    return then === null ? [] : names.filter(Asks.thereIn(then));
}

// What an older record keeps of rows For You holds no more, carried so
// that nothing he took out comes back to him by an update (Y2YBTS,
// 2026-12-18). Until no row in For You held rows but a menu (O3RDTN's
// design, ruled by VV0WMB, 2026-12-18), dd on Agents, To Look At, To Try
// or To Read took out what the row held, and on Desktop's or Slack's row
// the critical notices it held. `later` is the names a kind's row kept,
// each his to find in Later as saved, but for the looks he read, which
// were kept under those rows and stay out under their own key
// (sessionsLook); `cleared` the name each of those notices' own entry is
// cleared by (ForYouAsks.js's noticeNamed), so it stands cleared from For
// You, nothing read; and `gone` the record without those rows, the same
// record where nothing is carried. Sessions to Reopen is one entry still
// and keeps its record, as each row another source gives does. A record
// out of shape under one of those keys carries nothing and is let go.
function carried(gone) {
    const was = gone ?? {};
    const rows = Object.keys(was).filter(key => holdsRows(key) && key !== REOPEN);
    const namesOf = starts => rows.filter(key => key.startsWith(starts))
        .reduce((names, key) => names.concat(heldThen(was, key) ?? []), []);
    const held = namesOf(HELD);
    const looksRead = held.filter(sessionsLook);
    const settled = rows.length === 0 || rows.length === 1 && rows[0] === LOOKS_READ
        && looksRead.length > 0 && looksRead.length === held.length;
    if (settled) {
        return { gone: was, later: [], cleared: [] };
    }
    let next = {};
    for (const key of Object.keys(was).filter(each => !rows.includes(each))) {
        next[key] = was[key];
    }
    for (const name of looksRead) {
        next = lookRead(next, name);
    }
    return { gone: next, later: held.filter(name => !sessionsLook(name)),
        cleared: namesOf(LATELY).map(noticeEntry) };
}

// The name a critical notice's own entry is cleared by, from the name
// one of Lately's rows kept it by: its id, when it came and when it was
// last raised, a space between each, as that name spelt them.
function noticeEntry(kept) {
    const [id, at, raisedAt] = String(kept).split(" ");
    return Asks.noticeNamed({ id, at: at ?? "", raisedAt: raisedAt ?? "" });
}

// For You's bands (ForYou.js's banded) without the items `hidden` names,
// each by its `is`, in the order they had; the same bands with none.
function shown(bands, hidden) {
    if (Object.keys(hidden).length === 0) {
        return bands;
    }
    const left = band => band.filter(item => hidden[item.is] !== true);
    return { all: left(bands.all), due: left(bands.due), interest: left(bands.interest) };
}
