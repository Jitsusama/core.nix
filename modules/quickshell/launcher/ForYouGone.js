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
// clears comes and goes. What it holds now is kept however many.
const HELD_NAMES = 200;

// A session's ask among those names says its session, the kind of ask
// and since when it has stood (wantNamed). The since is no part of what
// makes it the same ask: pi's harness stamps a new one each time a
// session takes a turn and ends wanting him again, the same need in new
// words, so held to it the row he took out was back at every such turn
// (four times in 106 minutes from one session, 2026-12-07). A session he
// cleared stays out through those, until he has been to it: from then
// its name is marked, and only the ask that stood as he was last there
// is the one he cleared, so what it asks after is one that wasn't.
const WANT = "want:";
const VISITED = "visited ";
// How many parts of a want's name come before its since, which holds
// colons of its own.
const WANT_PARTS = 3;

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
// is offered by that `boot`, and one carried here or given back by when
// it was, so the same session left by a later boot, or carried here
// again, is one that wasn't there.
function reopenNamed(session, boot) {
    const apart = session?.carried?.at ?? session?.released?.at;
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

// The name a session's ask is kept by: its address, the kind of ask and
// since when.
function wantNamed(address, kind, since) {
    return [`${WANT}${String(address).toUpperCase()}`, kind ?? "", since ?? ""].join(":");
}

// What a name says of a session's ask, or null where it's no such name:
// the session and kind it's the same ask by (`cell`), its `address`,
// `since` when, and whether he has been to it since he took it out.
function wantOf(name) {
    const been = name.startsWith(VISITED);
    const bare = been ? name.slice(VISITED.length) : name;
    if (!bare.startsWith(WANT)) {
        return null;
    }
    const parts = bare.split(":");
    const [, address] = parts;
    return {
        cell: parts.slice(0, WANT_PARTS).join(":"),
        address,
        since: parts.slice(WANT_PARTS).join(":"),
        visited: been
    };
}

// Whether a row's name was among `then`, those it held as he took it
// out: the same name, or a session's ask of the same kind, whenever it
// was raised, until he has been to that session, and after that only
// the one that stood as he went.
function wasThere(then, name) {
    return thereIn(then)(name);
}

// What says whether a name was among `then`, read once for every name
// asked of it: a kind's row is asked for each thing it holds whenever a
// session moves, for as long as he keeps anything out of it.
function thereIn(then) {
    const plain = {};
    const open = {};
    for (const kept of then) {
        const was = wantOf(kept);
        if (was === null || was.visited) {
            plain[was === null ? kept : `${was.cell}:${was.since}`] = true;
        } else {
            open[was.cell] = true;
        }
    }
    return name => plain[name] === true || open[wantOf(name)?.cell ?? ""] === true;
}

// Whether a row holding `names` is out: it holds something, and nothing
// that wasn't there when he took it out.
function holdsOnly(gone, key, names) {
    const then = holdsRows(key) ? heldThen(gone, key) : null;
    return then !== null && names.length > 0 && names.every(thereIn(then));
}

// Those taken out once he has been to the session at `address`, the row
// `key` holding `names` now: each ask of that session's the row held as
// he took it out is marked, with the since it stands by now, or its own
// where it asks nothing now. So going there never brings back the ask
// that stands as he goes, and the next it raises does. One marked
// already keeps its mark, or a second look would take in the ask raised
// since the first. The same where the row isn't out or held nothing of
// that session's he hadn't been to.
function visited(gone, key, address, names) {
    const then = heldThen(gone, key);
    const cell = String(address).toUpperCase();
    const asking = {};
    for (const name of names ?? []) {
        const now = wantOf(name);
        if (now !== null && now.address === cell) {
            asking[now.cell] = now.since;
        }
    }
    let moved = false;
    const next = (then ?? []).map(kept => {
        const was = wantOf(kept);
        if (was === null || was.visited || was.address !== cell) {
            return kept;
        }
        const marked = `${VISITED}${was.cell}:${asking[was.cell] ?? was.since}`;
        moved = moved || marked !== kept;
        return marked;
    });
    return moved ? heldKept(gone, key, next) : gone;
}

// The key Agents' row is kept out of For You by.
function agentsKey() {
    return `${HELD}agent`;
}

// Those of `names` that stood by `at`, in milliseconds: a session's ask
// raised after the keys left its window is none he saw there. A since
// that says no time stood always.
function stoodBy(names, at) {
    return names.filter(name => !(Date.parse(wantOf(name)?.since ?? "") > at));
}

// The addresses of the sessions whose asks the row `key` held as he took
// it out and that he hasn't been to since, for what watches where he goes
// to ask of those alone.
function unvisited(gone, key) {
    const cells = {};
    for (const kept of heldThen(gone, key) ?? []) {
        const was = wantOf(kept);
        if (was !== null && !was.visited) {
            cells[was.address] = true;
        }
    }
    return Object.keys(cells);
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

// Those taken out with the row `key`, holding `names`, taken out too. A
// kind's row keeps what it held before beside them: of `names` only
// those that weren't there are new to it, and a session's ask among
// them takes the place of the one kept for that session. Of what it
// kept, what it holds no more goes first, so those are the ones dropped.
function heldTaken(gone, key, names) {
    const before = partly(key) ? heldThen(gone, key) ?? [] : [];
    if (before.length === 0) {
        return heldKept(gone, key, names);
    }
    const there = thereIn(before);
    const fresh = names.filter(name => !there(name));
    const cellOf = name => wantOf(name)?.cell ?? name;
    const among = list => {
        const cells = {};
        for (const one of list) {
            cells[cellOf(one)] = true;
        }
        return name => cells[cellOf(name)] === true;
    };
    const [anew, live] = [among(fresh), among(names)];
    const kept = before.filter(old => !anew(old));
    const held = kept.filter(live);
    const left = kept.filter(old => !live(old));
    const room = Math.max(0, HELD_NAMES - held.length - fresh.length);
    return heldKept(gone, key, left.slice(Math.max(0, left.length - room)).concat(held, fresh));
}

// Those taken out with the row `key` as it was kept before a taking, `was`
// what it said then, or without it where it said nothing: what u puts back.
function heldRestored(gone, key, was) {
    const next = putBack(gone, { key });
    return typeof was === "string" ? Object.assign(next, { [key]: was }) : next;
}

// Those taken out with `name` no longer among what the row `key` keeps,
// and the row itself where it kept nothing else; the same where it never
// kept it.
function heldBack(gone, key, name) {
    const then = holdsRows(key) ? heldThen(gone, key) : null;
    const left = (then ?? []).filter(kept => !wasThere([kept], name));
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
        return then === null ? [] : names.filter(thereIn(then));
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

// For You's bands (ForYou.js's banded) without the items `hidden` names,
// each by its `is`, in the order they had; the same bands with none.
function shown(bands, hidden) {
    if (Object.keys(hidden).length === 0) {
        return bands;
    }
    const left = band => band.filter(item => hidden[item.is] !== true);
    const now = left(bands.now);
    const agent = left(bands.agent);
    const lighter = now.findIndex(item => item.weight < (agent[0]?.weight ?? 0));
    return {
        now,
        agent,
        agentAt: lighter < 0 ? now.length : lighter,
        all: left(bands.all),
        look: left(bands.look),
        try: left(bands.try),
        read: left(bands.read)
    };
}
