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

// How long a name stands unlisted, whole read after whole read, before
// its thing is taken as ended, in milliseconds: half a minute. A file
// replaced takes its thing away for an instant, and a daemon starting
// again says it has read a moment before its looks are taken, and
// neither has ended anything.
const ENDED_AFTER = 30_000;

// What the name of a session's ask shown as a look starts with
// (LookWants.js). It's listed from the sessions' presence, which says
// nothing of a whole read, so it's never let go as unlisted.
const WANT_LOOK = "look:want:";
// And of a look a session's presence says stands (LookStands.js), listed from the same
// presence, so never let go as unlisted either: a seat started again is unheard a while.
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

// Whether a row says an ending of its own among its actions, as the safe
// word's Leave It is, which d does and nothing here is added to.
function endsItself(row, actions) {
    return row?.act === "ending" || (actions ?? []).some(one => one?.act === "ending");
}

// A row that holds rows, as For You's Agents, To Look At, To Try and To
// Read do, is taken out as a row too, nothing it holds ended: kept by its
// key with the names of what it held then, it stays out while it holds
// nothing that wasn't there (Joel, 2026-12-06: every row at the top goes
// on one key "and stays gone"). A kind's is back holding only what comes
// that wasn't, the rest staying out name by name: back whole, an ask he
// had cleared led again once another session asked (WCJQSG, 2026-12-07).
const HELD = "on:waitingOnYou:kind:";

// How many names a kind's row keeps at most of what it no longer holds,
// the newest kept, so its record never grows without end as what he
// clears comes and goes. What it holds now is kept however many, so
// what the row holds never decides how much of the rest is forgotten.
const HELD_NAMES = 200;

// One of Lately's rows, Desktop's or Slack's, stands in For You while
// its source holds a critical notice unread, and is taken out the same
// way, by the critical notices it held then: out, it stands among Now's
// own rows again, nothing read, and is back in For You once a critical
// notice comes that wasn't there. Mail's row never stands there so: a
// notice is Slack's or the desktop's (Lately.js's sourceOf), so one
// about mail lifts Desktop.
const LATELY = "on:waitingOnYou:lately:";

// Sessions to Reopen stands at For You's top as one row, and says an
// ending of its own only for the last boot's (Not Now): holding a session
// another machine carried here, or one pi's host gave back, it took no d.
// It's taken out as a row that holds rows is, by the sessions it held
// then: out while it holds none that wasn't there, none of them
// forgotten, and back whole once another comes, being one row whatever
// it holds. Its key reads as a kind's, so the same record and counts
// hold it.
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

// The name a critical notice is kept by: its id, when it came and when
// it was last raised, none of its words. A store begun afresh gives an
// old id again at another time, and a notice that tells something new
// while it's open is said again under its id and raised (Notices.qml's
// raise), so each of those is one that wasn't there. One said again in
// place and not raised is the same notice, as the notices daemon holds
// it, its place and whether it's read staying: the shell's own count
// their minutes down that way (Arrivals.qml's follow), and a row he
// cleared mustn't come back at every tick.
function noticeNamed(notice) {
    return `${notice?.id} ${notice?.at ?? ""} ${notice?.raisedAt ?? ""}`;
}

// The key one of Lately's rows is kept out of For You by, for its source.
function latelyKey(source) {
    return `${LATELY}${source}`;
}

// Whether he took any of Lately's rows out of For You.
function anyLately(gone) {
    return Object.keys(gone ?? {}).some(key => key.startsWith(LATELY));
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

// Whether a key is a row's that holds rows, a kind's or one of Lately's,
// which alone is kept by the names it held: a given row's record, in the
// same file, says its own words, which read as names too.
function holdsRows(key) {
    return String(key).startsWith(HELD) || String(key).startsWith(LATELY);
}

// Whether what the row `key` holds stays out name by name, as a kind's
// does: Sessions to Reopen and each of Lately's rows are out or back whole.
function partly(key) {
    return String(key).startsWith(HELD) && String(key) !== REOPEN;
}

// Those taken out with the row `key` kept as holding `names`.
function heldKept(gone, key, names) {
    return taken(gone, { key, forYou: { says: JSON.stringify(names) } });
}

// Those taken out with the row `key`, holding `names`, taken out too.
// A kind's row keeps what it held before beside them: of `names` only
// those that weren't there are new to it. Of what it kept, what it
// holds no more goes first, the oldest of those dropped past the most.
function heldTaken(gone, key, names) {
    const before = partly(key) ? heldThen(gone, key) ?? [] : [];
    const there = Asks.thereIn(before);
    const fresh = names.filter(name => !there(name));
    const [anew, live] = [Asks.among(fresh), Asks.among(names)];
    const kept = before.filter(old => !anew(old));
    const left = kept.filter(old => !live(old));
    return heldKept(gone, key, left.slice(Math.max(0, left.length - HELD_NAMES))
        .concat(kept.filter(live), fresh));
}

// Those taken out with what one d took of the row `key` put back, `was`
// what the row said before that d and `took` what it said after: what u
// puts back. Of a kind's row only what that d added leaves, and what it
// took the place of returns, so a
// look a link put back stays as it is now, the row's whole record
// where links put back all of it. Left keeping nothing, the row is kept
// no more, as a link leaves it. Any other row is as it was.
function heldUntaken(gone, key, was, took) {
    const [before, after, now] = [{ [key]: was }, { [key]: took }, gone]
        .map(kept => partly(key) ? heldThen(kept, key) : null);
    if (after === null) {
        const next = putBack(gone, { key });
        return typeof was === "string" ? Object.assign(next, { [key]: was }) : next;
    }
    const earlier = before ?? [];
    const added = Asks.among(after.filter(name => !earlier.includes(name)));
    const left = (now ?? []).filter(name => !added(name));
    const still = Asks.among(left);
    // What returns goes first, as the older it is: his next d forgets the
    // oldest of what the row holds no more, never a newer one in its place.
    const next = earlier.filter(name => !(after.includes(name) || still(name))).concat(left);
    return next.length === 0 ? putBack(gone, { key }) : heldKept(gone, key, next);
}

// Those taken out without the names whose things have ended, as
// `gone`, and the names found unlisted with since when, as `absent`,
// to be given again at the next asking. `listed` gives, by what a name
// starts with ("item:", "look:"), the names its source lists at `now`,
// in milliseconds, and only where its last read was whole. A kept name
// starting so and unlisted from one asking to another half a minute on
// is a thing that ended, kept no more, so the same id listed again is
// one that wasn't there. A start `listed` doesn't give ends nothing,
// and it is the caller's to leave out a source that can't tell having
// read nothing from having nothing: a daemon that blinks must bring no
// cleared row back. A kind's row left keeping nothing is kept no more.
// A name kept before names were stamped takes the stamp its thing is
// listed with, so it's unlisted only once its thing is.
function heldEnded(gone, listed, absent, now) {
    const starts = Object.keys(listed ?? {});
    const lists = starts.map(start => Asks.among(listed[start]));
    const all = [].concat(...starts.map(start => listed[start]));
    const unlisted = name => {
        const at = name.startsWith(WANT_LOOK) || name.startsWith(STOOD_LOOK) ? -1
            : starts.findIndex(start => name.startsWith(start));
        return at >= 0 && !lists[at](name);
    };
    const since = Object.create(null);
    let next = gone ?? {};
    for (const key of Object.keys(next).filter(partly)) {
        const kept = heldThen(next, key) ?? [];
        const then = Asks.restamped(kept, all);
        const out = then.filter(unlisted);
        const ended = out.filter(name => now - (absent?.[name] ?? now) >= ENDED_AFTER);
        for (const name of out.filter(one => !ended.includes(one))) {
            since[name] = absent?.[name] ?? now;
        }
        const left = then.filter(name => !ended.includes(name));
        if (ended.length > 0 || then !== kept) {
            next = left.length === 0 ? putBack(next, { key }) : heldKept(next, key, left);
        }
    }
    return { gone: next, absent: since };
}

// How long a name stands unlisted before its thing is taken as ended,
// for what asks again once that has passed.
function endedAfter() {
    return ENDED_AFTER;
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

// Those that still stand, given what each row that holds rows holds now,
// `held` the names by its key. A kind's always does, what he took out of
// it staying out as other things arrive. One that is a single thing is let
// go once it holds something that wasn't there, so it can't go out again
// as that leaves, and kept holding nothing, since the same may come back.
function heldStanding(gone, held) {
    const next = {};
    for (const key of Object.keys(gone ?? {})) {
        const names = held?.[key] ?? [];
        const stands = !holdsRows(key) || partly(key) || names.length === 0;
        if (stands || holdsOnly(gone, key, names)) {
            next[key] = gone[key];
        }
    }
    return next;
}

// Whether he took any kind's row out, so nothing is asked of what each
// holds in the bands while he took none; one of Lately's holds notices,
// which the bands never do (anyLately).
function anyHeld(gone) {
    return Object.keys(gone ?? {}).some(key => key.startsWith(HELD));
}

// The names the row `key` leaves out of what it holds now, `names`: of a
// kind's row those that were there as he took them out, of one that is a
// single thing all or none, and of Sessions to Reopen the one item it is.
function heldOut(gone, key, names) {
    if (partly(key)) {
        const then = heldThen(gone, key);
        return then === null ? [] : names.filter(Asks.thereIn(then));
    }
    if (!holdsOnly(gone, key, names)) {
        return [];
    }
    return key === REOPEN ? [REOPEN_ITEM] : names;
}

// The names of everything the rows taken out leave out, each true, given
// what each holds now (`held`): what For You and its counts leave out.
function hiddenBy(gone, held) {
    const hidden = {};
    for (const key of Object.keys(held ?? {})) {
        for (const name of heldOut(gone, key, held[key])) {
            hidden[name] = true;
        }
    }
    return hidden;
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
    const read = held.filter(sessionsLook);
    const settled = rows.length === 0 || rows.length === 1 && rows[0] === LOOKS_READ
        && read.length > 0 && read.length === held.length;
    if (settled) {
        return { gone: was, later: [], cleared: [] };
    }
    let next = {};
    for (const key of Object.keys(was).filter(each => !rows.includes(each))) {
        next[key] = was[key];
    }
    for (const name of read) {
        next = lookRead(next, name);
    }
    return { gone: next, later: held.filter(name => !sessionsLook(name)),
        cleared: namesOf(LATELY).map(noticeEntry) };
}

// The name a critical notice's own entry is cleared by, from the name
// one of Lately's rows kept it by (noticeNamed): its id, when it came
// and when it was last raised, each as that name spelt it.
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
