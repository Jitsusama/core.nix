// What only Joel can do, for WaitingOnYou.qml and Sessions.qml (For You,
// VKCF3Z's, 2026-10-30), out of what the mycelium node serves of the files
// the agents keep: each quest's waiting/<address>.json, written by the
// session that needs him through mesh_wait, as `waiting` records; what the
// to do daemon found of each (verdicts.json, its alone), as `verdict`
// records; the quests still open, as `quest` records; and what Joel has
// said of each (the shell's own settled.json). Each item is written once,
// by its owner, and says how it knows it's done, so this decides which
// stand, now or later:
// one goes once its check passes or its signal comes, its quest ends, its
// owner takes it out or Joel says it's done; one is ready once its owner or
// a verdict says so. Nothing goes by its age. Where the to-do daemon has
// told a record of one, that record says all of it in the files' place:
// its item, whether he can do it now and how his word stands
// (WaitingHome.js says why), and the files are read only for one it has
// told nothing of. Kept apart from Quickshell's
// types, so the `needs-you-is-true` check runs it in Qt's own engine
// (tests/waiting-on-you.qml).
.pragma library
.import "PiSource.js" as Pi
.import "QuestId.js" as QuestId
.import "WaitingWord.js" as Word

// A quest's status that means it's over, so nothing of it waits.
const ENDED = ["concluded", "retired"];

// A quest's id (QuestId.shaped), which the harness's index of quests stands
// behind; an item of anything else, as Slack's sign-in is, has no quest to end.
// The front of each kind's keys, as the node gives them (mycelium's
// PROTOCOL.md, The Daemon Interface): `waiting:<quest>:<id>`, a folder's
// file keying its records by its `quest`, and by the title of one with
// no id (serves.nix); `verdict:<quest>:<id>`; and `quest:<id>`. Only the
// key's quest is read here, so which names the rest doesn't matter.
const WAITING = "waiting:";
const VERDICT = "verdict:";
const QUEST_KEY = "quest:";

// The kind of want a secret ask is, as the harness says it and mycelium's node
// reads it. A miss falls to the kinds that are Joel's, so a check holds this
// line, the agents daemon's and the locked node's to one spelling
// (modules/agents/checks.nix).
const SECRET_ASK = "secret-ask";

// A quest's short address, its id's last part, as the harness names its
// file and its sessions by it: `from`, who keeps an item.
function addressOf(quest) {
    return (quest.split("-").pop() ?? quest).toUpperCase();
}

// A record as For You reads it: without when the node last heard it,
// which moves for every record each time a file is written again, and
// which nothing here says. So a list told again unchanged reads the same
// (kept), and no row can show a time that a kept record left behind.
function unheard(record) {
    const copy = {};
    for (const field of Object.keys(record)) {
        if (field !== "heard") {
            copy[field] = record[field];
        }
    }
    return copy;
}

// What `now` says, or what `was` keeps under `name` where that says the
// same, kept in its place. The node tells each kind again whole whenever
// a file of it is written, every record's `heard` moved and nothing else,
// and each time every binding below For You weighed and made its rows
// again, about 600 ms of the shell's main thread with the launcher shut
// (2026-11-10). A binding that gives back the same value notifies
// nothing, so what reads it is left as it was. `was` is a plain object,
// so keeping in it notifies nothing either.
function kept(was, name, now) {
    if (!Pi.alike(was[name], now)) {
        was[name] = now;
    }
    return was[name];
}

// Each item the node serves, from its `waiting` records by key, with its
// quest, the file's unless the item names its own, and who keeps it; one
// with no title says nothing. They're in the order their owners raised
// them within each quest, which is how its file lists them, since the
// node gives a file's records by id.
function served(held) {
    const listed = [];
    for (const key of Object.keys(held ?? {}).sort()) {
        const raw = held[key];
        if (!key.startsWith(WAITING) || typeof raw?.title !== "string" || raw.title === "") {
            continue;
        }
        const rest = key.slice(WAITING.length);
        const file = rest.slice(0, rest.indexOf(":"));
        const quest = typeof raw.quest === "string" ? raw.quest : file;
        listed.push({ file, raised: typeof raw.raisedAt === "string" ? raw.raisedAt : "",
            at: listed.length,
            item: Object.assign(unheard(raw), { quest, from: addressOf(file) }) });
    }
    return listed.sort((one, other) => one.file.localeCompare(other.file)
        || one.raised.localeCompare(other.raised) || one.at - other.at).map(one => one.item);
}

// The to do daemon's verdicts, from its `verdict` records by key, as
// { items: { identity: { state, at, how } } }, with no prototype, so an
// item named "__proto__" or "constructor" is an item of its own.
function verdictsOf(held) {
    const items = Object.create(null);
    for (const key of Object.keys(held ?? {})) {
        if (key.startsWith(VERDICT)) {
            items[key.slice(VERDICT.length)] = unheard(held[key]);
        }
    }
    return { items };
}

// Each quest `named` that the index holds, by id, as its status and
// title; null for a long id it doesn't, since it holds only the quests
// still open, so one gone from it has ended. A short id is found under
// its own key or a long key it ends, and one found under neither is left
// unknown, never ended: six capitals also name a session's address, which
// a wait file may be named by, and an index keyed long may not yet hold a
// quest minted bare. Before the node has answered, `index` is null, and
// nothing is known of any.
function owners(index, named) {
    const known = {};
    if (index === null || index === undefined) {
        return known;
    }
    const keys = Object.keys(index);
    for (const quest of named) {
        const short = !quest.startsWith("QEST-") && !quest.startsWith("HYPH-");
        const key = short
            ? keys.find(one => one === QUEST_KEY + quest
                || (one.startsWith(QUEST_KEY) && one.endsWith(`-${quest}`)))
            : QUEST_KEY + quest;
        const record = key === undefined ? undefined : index[key];
        if (record) {
            known[quest] = { status: String(record.status ?? ""),
                title: String(record.title ?? "") };
        } else if (!short) {
            known[quest] = null;
        }
    }
    return known;
}

// Each quest the index holds, by id, as its title; none before the node
// has answered. A look's row names who asks by it (Now.qml's lookAsker),
// and it's kept while the titles read the same (WaitingOnYou.qml's
// titles), so a quest's other fields moving remakes no row.
function titles(index) {
    const named = {};
    for (const key of Object.keys(index ?? {})) {
        if (key.startsWith(QUEST_KEY)) {
            named[key.slice(QUEST_KEY.length)] = String(index[key]?.title ?? "");
        }
    }
    return named;
}

// Whether Joel can do an item now: once the to do daemon found it ready,
// else as its owner says, `ready`, or, in a file older than that, its when
// saying now.
function readyOf(item, verdict) {
    if (verdict?.state === "ready") {
        return true;
    }
    if (typeof item.ready === "boolean") {
        return item.ready;
    }
    return typeof item.when === "string" && item.when.trim().toLowerCase() === "now";
}

// When an item is for, or Infinity for one for no time in particular.
function timeOf(item) {
    const at = Date.parse(item.at ?? "");
    return Number.isNaN(at) ? Number.POSITIVE_INFINITY : at;
}

// The order Joel does them in (VKCF3Z, 2026-10-30): anything for a time
// first, soonest first, then the quickest, so a few minutes free always
// finds something; never by age, and two alike stay as their files list
// them (`listed`, since Qt's engine may not keep a sort's ties in order).
function before(one, other) {
    const times = timeOf(one) - timeOf(other);
    if (times !== 0 && !Number.isNaN(times)) {
        return times;
    }
    const minutes = item => (typeof item.minutes === "number" ? item.minutes
        : Number.POSITIVE_INFINITY);
    const quicker = minutes(one) - minutes(other);
    return quicker !== 0 && !Number.isNaN(quicker) ? quicker : one.listed - other.listed;
}

// The order sessions wanting Joel stand in: the oldest ask first, and
// those asking since the same moment by address. Sessions elsewhere are
// listed with the one that changed last first, so ordered by when they
// asked alone, ties keep that listing, and a turn of one would move it
// ahead of another asking since the same moment: For You would draw its
// rows again, swapped.
function askedBefore(one, other) {
    const since = session => String(session.presence?.wants?.since ?? "");
    const asked = since(one).localeCompare(since(other));
    if (asked !== 0) {
        return asked;
    }
    const address = session => String(session.address ?? "");
    if (address(one) === address(other)) {
        return 0;
    }
    return address(one) < address(other) ? -1 : 1;
}

// Who an item is, across every file: its quest and its id.
function identity(item) {
    return `${item.quest}:${item.id ?? item.title}`;
}

// What an item says, whole, as it is kept beside Joel's put-off on it,
// which holds to what of this the item asks of him (WaitingWord.js). The
// to-do daemon writes the same (modules/to-do/src/stream.rs, `SAID`), so
// a field added here goes there.
function said(item) {
    return JSON.stringify([item.title, item.why ?? null, item.detail ?? null, item.when ?? null,
        item.ready ?? null, item.minutes ?? null, item.window ?? null, item.steps ?? null,
        item.at ?? null, item.deadline ?? null]);
}

// What an item not ready yet waits for, from what its owner said makes it
// ready: a signal as { signal, value } ("switch", or "device" and "dock"),
// a check as { check }, its own session's among them, as one raised on
// another machine says it (`by: "session"`, modules/to-do's far.rs), or,
// in a file older than that, its when as { words }; null when it says
// nothing.
function waitsFor(item) {
    const ready = item.readyWhen;
    if (typeof ready?.signal === "string") {
        const colon = ready.signal.indexOf(":");
        return colon < 0 ? { signal: ready.signal, value: "" }
            : { signal: ready.signal.slice(0, colon), value: ready.signal.slice(colon + 1) };
    }
    if (typeof ready?.check === "string" || ready?.by === "session") {
        return { check: true };
    }
    return typeof item.when === "string" && item.when !== "" ? { words: item.when } : null;
}

// How an item will be known done, from what its owner said of it: a
// signal as { signal, value }, a check as { check }, its own session's
// among them, only Joel's word as { person }, or null when it says
// nothing, as a file older than that.
function doneBy(item) {
    const done = item.doneWhen;
    if (typeof done?.signal === "string") {
        const colon = done.signal.indexOf(":");
        return colon < 0 ? { signal: done.signal, value: "" }
            : { signal: done.signal.slice(0, colon), value: done.signal.slice(colon + 1) };
    }
    if (typeof done?.check === "string" || done?.by === "session") {
        return { check: true };
    }
    return done?.by === "person" ? { person: true } : null;
}

// Whether anything will see an item done but Joel: the to do daemon, by
// its check or its signal, or its owner's session, while one is live
// (`live`, the addresses of those running). One only Joel can say is done
// and whose session has gone sits as though tracked, so it's said to be
// watched by nobody (VKCF3Z, 2026-10-30).
function watched(item, live) {
    const done = item.doneWhen;
    if (typeof done?.check === "string" || typeof done?.signal === "string") {
        return true;
    }
    const owner = item.owner?.address ?? item.from;
    return live[owner] === true;
}

// Whether a quest has ended, from what the index of quests said: unknown
// until the node answers, so a shell just started drops nothing; ended
// once the index no longer holds it, or says it's concluded or retired.
function ended(known, quest) {
    const owner = known[quest];
    return owner === null || (typeof owner?.status === "string" && ENDED.includes(owner.status));
}

// Everything that waits, in two lists: `now`, what Joel can do now; and
// `later`, what he can't yet or has put off; each in the order he does
// them (`before`). Joel's `settled` is { done: { identity: when }, doneOn:
// { identity: { said, done, at, raised } }, notNow: { identity: { said,
// done, at, raised } } }: one done stays gone and one put off waits
// under Later, each until it asks something else of him or its owner
// raises it anew (WaitingWord.js); one that waits again under his word
// says so (`back`). The to do
// daemon's `verdicts` are { items: { identity: { state, at, how } } }: one
// done is gone, one ready is for now. One the to-do daemon told a record
// of (`told`, by identity, as WaitingHome.js's served gives them, or
// none) is drawn as that record says, its item too, under the list the
// record names, and his word there is the record's (`toldWord`); only
// whether its quest has ended is still the index's to say, and who keeps
// it the node's.
function sorted(items, known, settled, verdicts, told) {
    const now = [];
    const later = [];
    const found = verdicts?.items ?? {};
    items.forEach((one, listed) => {
        const says = told?.[identity(one)];
        if (says !== undefined) {
            const drawn = toldItem(one, says);
            const word = toldWord(settled, drawn, says);
            if ((QuestId.shaped(one.quest) && ended(known, one.quest)) || word.gone) {
                return;
            }
            const item = Object.assign(drawn, { listed, ready: says.ready,
                verdict: says.verdict, putOff: word.putOff, back: word.back });
            (says.now && !word.putOff ? now : later).push(item);
            return;
        }
        const verdict = found[identity(one)] ?? null;
        const word = wordOn(settled, one);
        const gone = (QuestId.shaped(one.quest) && ended(known, one.quest))
            || word.gone || verdict?.state === "done";
        if (gone) {
            return;
        }
        const item = Object.assign({}, one, { listed, ready: readyOf(one, verdict), verdict,
            putOff: word.putOff, back: word.back });
        (item.ready && !item.putOff ? now : later).push(item);
    });
    return { now: now.sort(before), later: later.sort(before) };
}

// One of the folder's as the to-do daemon's record tells it (`says`):
// the item its file has, with the quest and the keeper the node gives
// `one`, which the record's item may not say.
function toldItem(one, says) {
    return Object.assign({}, says.item, { quest: one.quest, from: one.from });
}

// How his word stands on `one` of the folder's that the to-do daemon
// told a record of (`says`): as the record says it, gone, put off or
// back, and when he gave it (`at`, null for none). A word he gave here
// since the one the record says, which holds on the to-do as the record
// tells it, stands over the record until the daemon tells it too, so a
// row goes at his press. One no later than the record's never does: the
// daemon moves his done in settled.json to a new raising, and what was
// read of that file before the move would bring the row back.
function toldWord(settled, one, says) {
    const id = identity(one);
    const given = Math.max(settled?.done?.[id] ?? 0, settled?.notNow?.[id]?.at ?? 0);
    if (given > (says.at ?? 0)) {
        const word = wordOn(settled, one);
        if (word.gone || word.putOff) {
            return { gone: word.gone, putOff: word.putOff, back: null, at: given };
        }
    }
    return { gone: says.gone, putOff: says.putOff, back: says.back, at: says.at };
}

// How his word stands on `one` of the folder's, by what he `settled`
// (WaitingWord.js's wordOn).
function wordOn(settled, one) {
    const id = identity(one);
    return Word.wordOn(one, settled?.done?.[id], settled?.notNow?.[id], settled?.doneOn?.[id]);
}

// Each of `asked` a word of Joel's holds on though it is said in other
// words than it was given on, so the journal can be told his word
// stands through them: its identity, which word, and what it says now,
// whether he can do it now apart, since the harness turns that both
// ways under one saying. A done kept before what its to-do asked was
// kept beside it, or beside an older done of his, names none.
function reworded(asked, settled) {
    const held = one => {
        const id = identity(one);
        const word = wordOn(settled, one);
        const on = settled?.doneOn?.[id];
        const given = !word.gone ? settled?.notNow?.[id]
            : on?.at === settled?.done?.[id] ? on : undefined;
        const stands = (word.gone || word.putOff) && typeof given?.said === "string"
            && Word.steady(given.said) !== Word.steady(said(one));
        return stands ? (word.gone ? "done" : "notNow") : null;
    };
    return asked.map(one => ({ id: identity(one), how: held(one),
        says: Word.steady(said(one)), item: one })).filter(one => one.how !== null);
}

// His word on each of the folder's to-dos he has one on, by identity:
// when he gave it (`at`, the later of his done and his put-off) and
// whether it `stands` on that to-do as it is `asked` now. It is what
// tells one back under his word that leaves For You as answered, as
// under his word again, or as gone with no word of his (WaitingWord.js's
// tended). On one the to-do daemon told a record of (`told`, as `sorted`
// takes it) his word is the record's, and none where it says none.
function wordNow(asked, settled, told) {
    const done = settled?.done ?? {};
    const notNow = settled?.notNow ?? {};
    const words = {};
    for (const id of Object.keys(done).concat(Object.keys(notNow))) {
        words[id] = { at: Math.max(done[id] ?? 0, notNow[id]?.at ?? 0), stands: false };
    }
    for (const one of asked) {
        const id = identity(one);
        const says = told?.[id];
        if (says !== undefined) {
            const word = toldWord(settled, toldItem(one, says), says);
            if (word.at === null) {
                delete words[id];
            } else {
                words[id] = { at: word.at, stands: word.gone || word.putOff };
            }
        } else if (words[id] !== undefined) {
            const word = wordOn(settled, one);
            words[id].stands = word.gone || word.putOff;
        }
    }
    return words;
}

// Joel's word on an item, added to what he's said: done, or not now, with
// what the item says, whole, how it is known done where it says, and
// the raising his word is given on. When he said done stays a moment
// alone, and what the item said then lies beside it under that moment,
// as the to-do daemon keeps it (modules/to-do's settle.rs).
function settle(settled, item, how, at) {
    const next = { done: Object.assign({}, settled?.done ?? {}),
        doneOn: Object.assign({}, settled?.doneOn ?? {}),
        notNow: Object.assign({}, settled?.notNow ?? {}) };
    const done = Word.doneWord(item);
    const word = Object.assign({ said: said(item) }, done === null ? {} : { done },
        { at, raised: item.raisedAt ?? null });
    if (how === "done") {
        next.done[identity(item)] = at;
        next.doneOn[identity(item)] = word;
    } else {
        next.notNow[identity(item)] = word;
    }
    return next;
}

// The quests the items name, whose place in the index says whether
// they've ended.
function quests(items) {
    const named = {};
    for (const item of items) {
        named[item.quest] = true;
    }
    return Object.keys(named).filter(quest => QuestId.shaped(quest)).sort();
}

// Who has something Joel can do now, by every name a session's presence
// might give them: the quest and the file's own address.
function standing(now) {
    const by = {};
    for (const item of now) {
        by[item.quest] = true;
        by[item.from] = true;
    }
    return by;
}

// Whether a session's want is truly on Joel. A yes it waits for, or a run
// stuck without him, only his keys answer. An action stands only while
// its quest has something he can do now, since a session's presence
// mirrors every item it keeps, ready or not. A question is his whoever
// carries its session, since the harness leads a presence only with a want
// it marks his (joels.rs says why the rule on who orchestrates it went).
// A secret a session asks for isn't, as a
// want: the ask itself is put to him where his yes releases it, here among
// For You's things to do (modules/secret-asks' Asks.qml) or, once a node is
// given the command for it, by the node at home, so its want beside that
// would ask him twice (the agents daemon's joels.rs, its twin, says the
// rest).
function asksJoel(presence, by) {
    const wants = presence?.wants;
    if (!wants) {
        return false;
    }
    if (wants.kind === "action") {
        const names = (presence.owns ?? []).concat(presence.addresses ?? []);
        return names.some(name => by[name] === true);
    }
    return wants.kind !== SECRET_ASK;
}

// Whether Joel can act on a session's want from here, as Sessions.qml's `running` and
// `parked` list one, `answers` what the agents daemon serves of it: it runs on this machine;
// it has a window or kitty here; its node gives words that join it in a window here, as a held
// one's on a cloud room has (Sessions.qml's joinElsewhere); or the daemon serves answers For
// You gives through the node (Now.qml's answerRow). One on a room with no holder and nothing to
// answer has none of these, and one whose machine is out of reach (PiSource.js's `reachable`)
// has none whatever it holds, its window a dead view and its answers going nowhere, so a press
// on its want went nowhere (Joel, 2026-12-02 18:53: "we can't have things waiting on me that i
// can't interact with"): it waits on nobody here, his steward hearing it on the mesh, and
// comes back the moment it has one again.
function reachable(session, answers) {
    if (session?.reachable === false) {
        return false;
    }
    const words = session?.attach;
    return session?.here !== false || !!session?.window || !!session?.kitty
        || (Array.isArray(words) ? words.length > 0 : !!words)
        || (answers !== null && answers !== undefined);
}

// Which addresses moved between two lists of sessions, each a string of addresses split by
// spaces as Sessions.qml's `unreached` is: `left`, those newly off it,
// and `back`, those no longer, so the journal says only what moved as a machine flaps.
function moved(earlier, latest) {
    const listed = addresses => (addresses === "" ? [] : addresses.split(" "));
    const was = listed(earlier);
    const is = listed(latest);
    return {
        left: is.filter(address => !was.includes(address)),
        back: was.filter(address => !is.includes(address))
    };
}

// Where dealing with an item takes Joel, from what the shell knows
// (`known`: niri's open windows and the sessions running and parked): the window the item names by its exact
// title while it's open, else the session it's from, running, with a
// window or none, held or hosted, or parked, to be woken first; nobody
// when it's from no session the shell knows. Sessions start in no window,
// so most have none (Joel, 2026-11-17 00:12: "when i hit deal with it
// when a window is not loaded from the launcher, nothing happens").
function dealsIn(item, known) {
    const named = item.where?.window ?? item.window;
    const titled = typeof named === "string" && named !== ""
        ? (known.windows ?? []).find(window => window.title === named) : undefined;
    if (titled) {
        return { to: "window", window: titled };
    }
    const own = sessionOf(item, known);
    return own === null ? { to: "nobody" } : { to: "session", session: own.session, wake: own.wake };
}

// The session an item is from, by its owner's address, else its file's,
// matched in any case against each session's address or the others it
// goes by: one running as { session, wake: false },
// else one parked as { session, wake: true }, else null.
function sessionOf(item, known) {
    const address = item.owner?.address ?? item.from;
    if (typeof address !== "string" || address === "") {
        return null;
    }
    const wanted = address.toUpperCase();
    const goesBy = one => String(one.address ?? "").toUpperCase() === wanted
        || (one.presence?.addresses ?? []).some(other => String(other).toUpperCase() === wanted);
    const running = (known.running ?? []).find(goesBy);
    if (running) {
        return { session: running, wake: false };
    }
    const parked = (known.parked ?? []).find(goesBy);
    return parked ? { session: parked, wake: true } : null;
}

