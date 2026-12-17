// The to-dos sessions on other machines say, for WaitingOnYou.qml, so one
// raised on a cloud machine waits on Joel as one of this machine's does
// (Joel, 2026-12-10: "cloud machines and non cloud machines need to be
// treated the same"). The to-do daemon reads each from its session's
// presence and serves it as a `to-do` record marked `far`, with who says
// it (`of`) and its acts' asks (modules/to-do's far.rs and acts.rs). This
// decides what of them stands beside the folder's own (Waiting.js):
//
// - One is judged by the daemon's record alone, done, ready or put off,
//   and never by the index of quests, which may not hold a quest another
//   machine keeps: a quest absent there reads as ended (Waiting.js's
//   `ended`), and every one would go.
// - A key the folder's items hold is the folder's, as the daemon holds it
//   too (far.rs's `beside`), so one item never stands twice in the moment
//   the two sources disagree.
// - Joel's word on one, done or put off, is kept at his side by its key
//   with the saying it was given on: when its session first raised it and
//   what it says, whether it's ready apart. It holds for as long as the
//   record under that key is that saying, whoever says it and however its
//   session counts it, so a daemon started again, a record away and back,
//   or a session carried to another machine brings no row back; only one
//   raised anew or said in other words waits on him again (DM2UB0,
//   2026-12-17: "his word is recorded at his side and nothing puts the
//   row back"). The daemon keeps his word in memory alone, so it is asked
//   again for each word its record doesn't say (`owed`).
//
// What an act's ask carries as `said` is sent back as given and never
// read here (modules/to-do's README): a saying is told by the item's own
// fields. Kept apart from Quickshell's types, so the `needs-you-is-true`
// check runs it in Qt's own engine (tests/waiting-afar.qml).
.pragma library
.import "Waiting.js" as Waiting

// The front of a to-do's key, as the to-do daemon gives them.
const TO_DO = "to-do:";

// How long his word on one that is told no longer is kept, should its
// record come back: a week, as what was said as a notice is.
const KEPT_FOR = 7 * 24 * 3600 * 1000;

// The most letters an address has (modules/to-do's far.rs): one longer,
// or of anything but letters and digits, is its session's own word and
// never said to the journal.
const ADDRESS_MOST = 12;
const ADDRESS = /^[A-Za-z0-9]+$/;

// The ask of one of a record's acts, as the daemon laid it, or null
// where the record bears no such act: one served without the launcher's
// words bears none, and one whose session gives no address and name
// bears the put-off alone.
function askOf(record, act) {
    const acts = Array.isArray(record.acts) ? record.acts : [];
    const found = acts.find(one => one?.ask?.act === act);
    return found === undefined ? null : found.ask;
}

// Each to-do a session on another machine says, from the daemon's
// `to-do` records by key: its item as its session said it, with who
// keeps it (`from`), whether the daemon finds it ready, and under `far`
// what only a far one has: its key, who says it, whether the daemon
// tells it done or put off, each act's ask, and a done owed its session.
// The folder's own records, and one with no title or quest, say nothing.
// They're listed by quest, then as raised, then by key.
function served(held) {
    const listed = [];
    for (const key of Object.keys(held ?? {})) {
        const record = held[key];
        const item = record?.item;
        if (!key.startsWith(TO_DO) || record.far !== true || typeof item?.title !== "string"
            || item.title === "" || typeof item.quest !== "string") {
            continue;
        }
        const address = typeof item.owner?.address === "string" ? item.owner.address : "";
        listed.push(Object.assign({}, item, {
            from: address === "" ? Waiting.addressOf(item.quest) : address.toUpperCase(),
            ready: record.ready === true,
            far: {
                key: key.slice(TO_DO.length),
                of: typeof record.of === "string" ? record.of : "",
                done: record.state === "done",
                putOff: record.joel?.said === "not now" && record.joel.current === true,
                asks: { done: askOf(record, "done"), notNow: askOf(record, "notNow") },
                owed: record.owed ?? null
            }
        }));
    }
    const raised = item => (typeof item.raisedAt === "string" ? item.raisedAt : "");
    return listed.sort((one, other) => one.quest.localeCompare(other.quest)
        || raised(one).localeCompare(raised(other)) || one.far.key.localeCompare(other.far.key));
}

// The saying of an item his word is given on: when its session first
// raised it, which stays as it says it again and moves once it is settled
// and raised anew, and what it says, whether it's ready apart, since its
// session turns that under one saying.
function saying(item) {
    return {
        raised: typeof item.raisedAt === "string" ? item.raisedAt : "",
        steady: Waiting.said(Object.assign({}, item, { ready: null }))
    };
}

// Whether his `word` was given on the saying `item` is now.
function stands(word, item) {
    if (word === undefined || word === null) {
        return false;
    }
    const now = saying(item);
    return word.raised === now.raised && word.steady === now.steady;
}

// His word `how`, "done" or "notNow", on `item` at `at`, added to the
// words kept.
function worded(words, item, how, at) {
    const now = saying(item);
    return Object.assign({}, words, {
        [item.far.key]: { how, raised: now.raised, steady: now.steady, at }
    });
}

// The words kept without the one on `key`.
function unworded(words, key) {
    const next = Object.assign({}, words);
    delete next[key];
    return next;
}

// Everything that waits, the folder's own as Waiting.js sorted them
// (`home`) with those said on other machines (`afar`) among them, in the
// order he does them. `asked` is every item the folder holds, whose keys
// are the folder's. One his word (`words`) was given on is as his word
// says, done or put off; any other is as the daemon tells it.
function weighed(home, asked, afar, words) {
    const folders = {};
    for (const one of asked) {
        folders[Waiting.identity(one)] = true;
    }
    const now = home.now.slice();
    const later = home.later.slice();
    let listed = asked.length;
    for (const one of afar) {
        if (folders[one.far.key] === true) {
            continue;
        }
        const word = words[one.far.key];
        const kept = stands(word, one);
        if (kept ? word.how === "done" : one.far.done) {
            continue;
        }
        const putOff = kept ? word.how === "notNow" : one.far.putOff;
        const item = Object.assign({}, one, { listed, verdict: null, putOff });
        listed += 1;
        (item.ready && !putOff ? now : later).push(item);
    }
    return { now: now.sort(Waiting.before), later: later.sort(Waiting.before) };
}

// Each word of his the daemon's record doesn't say yet, to ask it for:
// the record's own ask for that act, with `of` and `said` as it gave
// them. None for a record that is another saying, that bears no such
// act, or whose ask the daemon refused as it stands (`refused`, by key,
// the `said` of the ask refused), until the record reads otherwise.
function owed(words, afar, refused) {
    const asks = [];
    for (const item of afar) {
        const word = words[item.far.key];
        if (!stands(word, item)) {
            continue;
        }
        const told = word.how === "done" ? item.far.done : item.far.putOff;
        const ask = item.far.asks[word.how] ?? null;
        if (told || ask === null || refused[item.far.key] === ask.said) {
            continue;
        }
        asks.push({ key: item.far.key, how: word.how, ask, at: word.at, item });
    }
    return asks;
}

// His words as they stand once `afar` is heard, at `now`: one whose
// record is another saying is his word no longer, and its to-do waits
// again (`returned`); one whose record is told no longer, once the
// daemon's answer is `whole`, is marked as gone since then (`left`) and
// forgotten a week on, kept until then should its record come back.
// `words` is given back itself where nothing moved.
function tended(words, afar, whole, now) {
    const held = {};
    for (const item of afar) {
        held[item.far.key] = item;
    }
    const next = {};
    const returned = [];
    const left = [];
    let moved = false;
    for (const key of Object.keys(words)) {
        const word = words[key];
        const item = held[key];
        if (item !== undefined && !stands(word, item)) {
            returned.push({ key, how: word.how, item });
            moved = true;
        } else if (item !== undefined && word.gone !== undefined) {
            next[key] = { how: word.how, raised: word.raised, steady: word.steady, at: word.at };
            moved = true;
        } else if (item !== undefined || !whole) {
            next[key] = word;
        } else if (word.gone === undefined) {
            next[key] = Object.assign({}, word, { gone: now });
            left.push({ key, how: word.how, after: now - word.at });
            moved = true;
        } else if (now - word.gone > KEPT_FOR) {
            moved = true;
        } else {
            next[key] = word;
        }
    }
    return { words: moved ? next : words, returned, left };
}

// How many are served and how many of them For You draws, now and later,
// as one line's worth: the rest are done, the folder's, or under his word.
function counted(afar, lists) {
    const far = list => list.filter(item => item.far !== undefined).length;
    return { served: afar.length, now: far(lists.now), later: far(lists.later) };
}

// What the journal is told of those counts, its words agreeing at one
// (KP0L6A, 2026-12-17).
function countedSaid(counts) {
    const drawn = counts.now + counts.later;
    return `the to-do daemon serves ${counts.served} to-do${counts.served === 1 ? "" : "s"}`
        + ` said on other machines, and For You draws ${drawn} of them, ${counts.now} now and`
        + ` ${counts.later} later`;
}

// What the journal is told the first time the daemon's are ever heard,
// of the `hushed` that stood then and rang no notice.
function firstSaid(hushed) {
    return "to-dos said on other machines were heard here for the first time, and the"
        + ` ${hushed} that stood ${hushed === 1 ? "is" : "are"} remembered as said with no`
        + " notice";
}

// Each of those drawn before (`drawn`, by key, who said each) that is
// served no longer and holds no word of his: taken back by its session,
// or gone with its session's presence, which nothing here tells apart.
function gone(drawn, afar, words) {
    const held = {};
    for (const item of afar) {
        held[item.far.key] = true;
    }
    return Object.keys(drawn).filter(key => held[key] !== true && words[key] === undefined)
        .map(key => drawn[key]);
}

// Who says each of those drawn (`lists`), by key, as the journal names
// them (`sayer`).
function drawnBy(lists) {
    const by = {};
    for (const item of lists.now.concat(lists.later)) {
        if (item.far !== undefined) {
            by[item.far.key] = sayer(item);
        }
    }
    return by;
}

// Who says a far item, as the journal may name them: its session's
// address where that has an address's shape, else "a session". A key, a
// title and a name are their session's own words, and are never said
// there.
function sayer(item) {
    const address = String(item.far?.of ?? "").split("/")[0];
    const shaped = address.length > 0 && address.length <= ADDRESS_MOST
        && ADDRESS.test(address);
    return shaped ? `the session ${address}` : "a session";
}

// Those said on other machines parted into the ones that stand and the
// end holds held back. Named here for the cases that hold it to that;
// it holds none back yet.
function parted(afar, wanted) {
    return { stand: afar, held: wanted === undefined ? afar : [] };
}

// The asks that tell the daemon which far to-dos For You draws. Named
// here for the cases; it asks nothing yet.
function shown(lists, told) {
    return lists === told ? [lists] : [];
}

// What the journal is told of the end holds held back. Named here for
// the cases; it tells nothing yet.
function heldTold(before, held, lists, afar) {
    return { held: before, lines: [held, lists, afar].filter(one => one === before) };
}
