// What an act's rows will be once the daemon it asks has done it, laid over
// what the rows say now, so the launcher draws the change on the key's own
// frame rather than when the daemon says so (Joel, 2026-11-07: "it should
// show right away. the launcher needs to be as live as possible for good
// ux"). An act that asks a daemon, as Wi-Fi's Disconnect asks wifid, says
// the row it becomes; that's held by the row's key until the row its source
// makes reads the same, and taken back if the source refuses, or hasn't
// agreed in time. Each held is { key, row, at }, row null for one that
// goes, as a recording stopped does, or what makes it of the row its
// source makes now, where only that row says what it keeps, as a cell
// woken keeps what it spent. An act whose outcome its source can't
// foretell, as a session woken may come back listening or at work, says
// how it knows it's done instead, `done(row)` given the row its source
// makes now or null; and one slower than a daemon, as a pi starting, how
// long it waits, `within` ms.
.pragma library

// The rows as they'll be: each held row laid over the one with its key, the
// fields the launcher added to it kept, and one that goes left out. A row
// that already reads as it was to become is agreed, its hold done with, as
// `agrees` says, so one already drawn over agrees with nothing here either.
// `reads(held, row)` says how a row reads, as its source compares them.
function laid(rows, holds, reads) {
    const agreed = [];
    const shown = [];
    for (const row of rows) {
        const one = holds[row.key ?? ""];
        if (!one) {
            shown.push(row);
        } else if (one.row !== null) {
            if (agrees(one, row, reads)) {
                agreed.push(one.key);
                shown.push(row);
            } else {
                shown.push(Object.assign({}, row, becomingOf(one, row), { becoming: true }));
            }
        }
    }
    return { rows: shown, agreed };
}

// Whether the row its source makes now, or null where it makes none, is what
// a hold was to become. A row drawn as it will be is the hold's own, never
// its source's, so it agrees with nothing.
function agrees(one, now, reads) {
    if (now !== null && now.becoming === true) {
        return false;
    }
    if (typeof one.done === "function") {
        return one.done(now);
    }
    if (one.row === null || now === null) {
        return one.row === now;
    }
    return reads(one, Object.assign({}, now, becomingOf(one, now))) === reads(one, now);
}

// The fields a hold lays over the row its source makes now.
function becomingOf(one, now) {
    return typeof one.row === "function" ? one.row(now) : one.row;
}

// The row its source made with `key`, of `rows` the launcher holds, which
// may be drawn through the holds, as a step's are: null where none is, and
// undefined where the only one is drawn as it will be, which can't say what
// its source made.
function made(rows, key) {
    const found = rows.filter(row => row.key === key && !row.gone);
    const own = found.find(row => row.becoming !== true);
    return own ?? (found.length > 0 ? undefined : null);
}

// The holds with these keys let go of.
function without(holds, keys) {
    const kept = Object.assign({}, holds);
    for (const key of keys) {
        delete kept[key];
    }
    return kept;
}

// The keys of the holds no source has agreed to within `within` ms of `now`,
// or a hold's own.
function late(holds, now, within) {
    return Object.values(holds).filter(one => one.at + (one.within ?? within) <= now)
        .map(one => one.key);
}

// When the next hold comes due, in ms from `now`, or -1 for none held.
function nextDue(holds, now, within) {
    const ats = Object.values(holds).map(one => one.at + (one.within ?? within) - now);
    return ats.length === 0 ? -1 : Math.max(0, Math.min(...ats));
}

// What the launcher's timer does as it fires at `now`: each hold late by
// then, and still the hold found late, is given to `settle`, which puts it
// back or lets it go, and it says when to come again for the holds left,
// in ms, or -1 for none. Settling changes the holds, so each is read afresh
// from `held()`. QML's Timer runs on the animation timer, which steps with
// frames rather than Date.now (qqmltimer.cpp), so it can fire a little
// before a hold is due, finding none late; it must still come again, or
// that hold is never put back nor said (goes-places, 2026-11-18).
function fire(held, now, within, settle) {
    const found = held();
    for (const key of late(found, now, within)) {
        // One let go or made afresh while another settled isn't late.
        const one = held()[key];
        if (one === found[key]) {
            settle(one);
        }
    }
    return nextDue(held(), now, within);
}

// What a source's refusal of an act on its row `key` comes to: the hold it
// takes back, where the launcher holds that row becoming, which names the row
// and the act itself; else what's said of it, `asked` as the source gives it,
// { name, act }, since a row no act drew is held nowhere for its name to be
// found (Timers' Pause, Spend's Start the Watch); else null, for a source
// that named neither, whose refusal there's nothing to say by. A key is
// matched among the holds' own, never one every object has.
function refusal(holds, key, asked) {
    if (Object.keys(holds).includes(key)) {
        return { held: holds[key] };
    }
    return asked?.name ? { told: { name: asked.name, act: asked.act ?? "" } } : null;
}

// What `act` did, as words.json's `did` says it, else `done`: a daemon's
// own word for an act is never said to Joel (PN2VZC, 2026-11-12: "Optimize
// for Conferencing and Gaming not sqm yet", and Power's "not
// charge-limit yet").
function did(words, act, done) {
    const known = words ?? {};
    // Its own words alone, as Qt's engine has no Object.hasOwn.
    return Object.keys(known).includes(act) ? known[act] : done;
}

// What parts a name into its words, for the count the foot's cut keeps.
const NAME_PARTS = /\s+/u;
// What's said of an act on `name` that wasn't done, `why` in its source's
// words or "" for no word yet, as { what, why, named } in the vocabulary's
// `becoming` words, `words`. Both fields are filled in one pass, each
// put in as it is, so a name holding `$&`, `$'` or `{did}` is said as typed
// rather than read as a pattern or filled twice. `named` is how many of
// what's opening words are the name, where the vocabulary opens with it,
// and 0 where it doesn't: the words the foot's cut keeps longest
// (Standing.toldCut).
function notDone(words, name, act, why) {
    const said = words ?? {};
    const shape = (why === "" ? said.late : said.refused) ?? "";
    const filled = { object: name, did: did(said.did, act, said.done ?? "") };
    return {
        what: shape.replace(/\{(object|did)\}/g, (_, field) => filled[field]),
        why: why === "" ? said.noAnswer ?? "" : why,
        named: shape.startsWith("{object}")
            ? name.split(NAME_PARTS).filter(word => word !== "").length : 0,
    };
}

// What the foot says of a hold taken back, in the order the foot's keys are
// given, Return's end first: why, muted, then the failed mark beside what
// wasn't done, in the alert (VKCF3Z, 2026-11-07 [1150c969]), as "Home-5G not
// disconnected · not connected". Each says as one text, so its words keep
// the foot's own spaces between them. Where what wasn't done opens with
// the thing's name (`said.named` words of it, notDone's), its entry says
// so past its colours, after the place a key says its ending lasts in
// (Standing.js), which no tell does.
function told(said, colours) {
    const whole = text => text.replace(/ /g, "\u00a0");
    const what = [said.mark, whole(said.what), colours.what, colours.what];
    const named = said.named ?? 0;
    return [[whole(said.why), "", colours.why], named > 0 ? what.concat([false, named]) : what];
}
