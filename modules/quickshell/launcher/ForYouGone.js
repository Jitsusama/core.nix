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
// nothing that wasn't there, and is back whole once a row arrives inside
// that was not (Joel, 2026-12-06: every row at the top goes on one key
// "and stays gone").
const HELD = "on:waitingOnYou:kind:";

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
// forgotten, and back once another comes. Its key reads as a kind's, so
// the same record, letting go and counts hold it.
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
    if (then.includes(name)) {
        return true;
    }
    const now = wantOf(name);
    return now !== null && then.some(kept => {
        const was = wantOf(kept);
        return was !== null && was.cell === now.cell && (!was.visited || was.since === now.since);
    });
}

// Whether a row holding `names` is out: it holds something, and nothing
// that wasn't there when he took it out.
function holdsOnly(gone, key, names) {
    const then = holdsRows(key) ? heldThen(gone, key) : null;
    return then !== null && names.length > 0 && names.every(name => wasThere(then, name));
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
    return moved ? heldTaken(gone, key, next) : gone;
}

// The key Agents' row is kept out of For You by.
function agentsKey() {
    return `${HELD}agent`;
}

// The address of the one session whose own window has the keys, `focused`
// its id as niri says it: none where no session's window is that one, or
// where several are placed in it, which nothing here can tell apart.
function windowsOwner(sessions, focused) {
    const there = (sessions ?? [])
        .filter(one => one?.window && String(one.window.id) === String(focused));
    return there.length === 1 ? String(there[0].address ?? "").toUpperCase() : "";
}

// How long the keys stay in a window before he counts as having been at
// it, in milliseconds: the pointer crossing a window gives it the keys
// here, and so does each column a walk passes, for less than this.
const STAYED = 3000;

// Where the keys are, before any window is known to have had them:
// which `window`, `since` when, and from when a layer has had them
// (`awayAt`), null while none does.
function keysNowhere() {
    return { window: null, since: 0, awayAt: null };
}

// Where the keys are once niri says `focused` has them at `now`, none
// while a layer does; the window they `left` having stayed in it, or
// null; and `at` when they left it. He was at a window until the keys
// left it for another, so it's as they leave that he has been, to all
// it asked while he was there. A layer taking them is no leaving, the
// launcher's own among those, and the time it has them is none in the
// window: the stay goes on as they come back, and where they go on to
// another window it ended as the layer took them.
function keysMoved(keys, focused, now) {
    if (focused === null) {
        const awayAt = keys.awayAt ?? now;
        return { keys: { window: keys.window, since: keys.since, awayAt }, left: null, at: now };
    }
    const until = keys.awayAt ?? now;
    if (keys.window !== null && String(keys.window) === String(focused)) {
        const since = keys.since + (now - until);
        return { keys: { window: keys.window, since, awayAt: null }, left: null, at: now };
    }
    const stayed = keys.window !== null && until - keys.since >= STAYED;
    const left = stayed ? keys.window : null;
    return { keys: { window: focused, since: now, awayAt: null }, left, at: until };
}

// Where the keys are once he took a row out at `now`: the stay in the
// window he pressed d from begins again, so that window counts only if
// he stays on after, whether the launcher shuts over it or takes him on.
function keysCleared(keys, now) {
    return { window: keys.window, since: now, awayAt: keys.awayAt === null ? null : now };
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

// Those taken out with the row `key`, holding `names`, taken out too.
function heldTaken(gone, key, names) {
    return taken(gone, { key, forYou: { says: JSON.stringify(names) } });
}

// Those that still stand, given what each row that holds rows holds now,
// `held` the names by its key: one holding something that wasn't there is
// let go, so the row can't go out again as that leaves; one holding
// nothing now is kept, since the same rows may come back.
function heldStanding(gone, held) {
    const next = {};
    for (const key of Object.keys(gone ?? {})) {
        const names = held?.[key] ?? [];
        if (!holdsRows(key) || names.length === 0 || holdsOnly(gone, key, names)) {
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

// The names of everything inside the rows taken out, each true, given
// what each holds now (`held`): what For You and its counts leave out.
// Sessions to Reopen is one item whatever it holds, so out, it's that.
function hiddenBy(gone, held) {
    const hidden = {};
    for (const key of Object.keys(held ?? {})) {
        if (holdsOnly(gone, key, held[key])) {
            for (const name of key === REOPEN ? [REOPEN_ITEM] : held[key]) {
                hidden[name] = true;
            }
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
