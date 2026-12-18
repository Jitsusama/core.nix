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
//   with the saying it was given on: when its session first raised it,
//   what it says, whether it's ready apart, and how it is known done. It
//   holds for as long as the record under that key was raised then and
//   asks the same of him (WaitingWord.js), whoever says it,
//   however its session counts it and in whatever words it says why, so
//   a daemon started again, a record away and back, a session carried
//   to another machine or a why reworded brings no row back; only one
//   raised anew or asking something else waits on him again (DM2UB0,
//   2026-12-17: "his word is recorded at his side and nothing puts the
//   row back"), and its word is kept, so its row says what it is back
//   under (`backOf`). The daemon keeps his word in memory alone, by its
//   session's count, which moves each time the to-do is said: so it is
//   asked again for each word its record doesn't say (`owed`).
// - A put-off he takes back leaves his words at that press, and a word
//   that he took it back stands in its place only until the daemon's
//   record bears it out: the daemon is asked with the ask its record
//   gives for that (`back`, modules/to-do's acts/back.rs), and the word
//   goes once the record says no put-off (`unbacked`).
// - A done of his is handed to the to-do's session, which may turn it
//   back: it has nothing waiting for it any more, couldn't write it
//   down, or can't tell it is his. The daemon's record then says so
//   (`turnedBack`, modules/to-do's acts/turned.rs), and a done he gave
//   before that holds no longer: the row waits again under it, saying
//   that its session didn't take it and why, and the daemon is asked
//   nothing for it, which would only send the same done again. A done
//   he gives on the row that came back is a new one, and holds (DM2UB0,
//   2026-12-17: "handed is not taken").
// - The daemon is told each one For You draws, once a saying (`shown`):
//   it tells that session its to-do is laid at his side only on this
//   word, never for having served it (0AC8C136 and DM2UB0, 2026-12-17).
// - A session that ends with its work unfinished raises a to-do for it,
//   and where his machine wasn't heard in time asks him itself as well.
//   That is one hold, so while the agents daemon serves a want of that
//   session the to-do is held back, neither drawn, counted nor said as
//   drawn, and stands as any other once no want of it is served (VRRDKC,
//   2026-12-17: "a hold asked while his laptop slept shows once, as the
//   ask, and never twice"). Where he has had that ask, its bell was the
//   one bell of that hold, so a to-do seen held back for it is
//   remembered as said, and rises with no notice of its own (VV0WMB,
//   2026-12-17); where the ask had no bell here, as one that stood
//   before the shell began, the to-do rings once as it rises. One its
//   session raises anew under the same id while its row stands rings
//   nothing more (WaitingRises.js), and held back again for an ask he
//   has had, that ask is its one notice again (WaitingOnYou.qml's hush).
//
// What an act's ask carries as `said` is sent back as given and never
// read here (modules/to-do's README): a saying is told by the item's own
// fields. Kept apart from Quickshell's types, so the `needs-you-is-true`
// check runs it in Qt's own engine (tests/waiting-afar.qml).
.pragma library
.import "Waiting.js" as Waiting
.import "WaitingCleared.js" as Cleared
.import "WaitingWord.js" as Word

// The front of a to-do's key, as the to-do daemon gives them.
const TO_DO = "to-do:";

// How long his word on one that is told no longer is kept, should its
// record come back: a week.
const KEPT_FOR = 7 * 24 * 3600 * 1000;

// The most letters an address has (modules/to-do's far.rs): one longer,
// or of anything but letters and digits, is its session's own word and
// never said to the journal.
const ADDRESS_MOST = 12;
const ADDRESS = /^[A-Za-z0-9]+$/;

// The front of the id of the to-do a session raises as it ends with its
// work unfinished, as the harness names it.
const END_HOLD = "ends-unfinished-";

// The ask of one of a record's acts, as the daemon laid it, or null
// where the record bears no such act: one served without the launcher's
// words bears none, and one whose session gives no address and name
// bears the put-off alone.
function askOf(record, act) {
    const acts = Array.isArray(record.acts) ? record.acts : [];
    const found = acts.find(one => one?.ask?.act === act);
    return found === undefined ? null : found.ask;
}

// That its session turned his done back, as the daemon's `record` says
// it: when it first (`at`, null where that can't be read) and last did,
// in milliseconds, that session's own why and how often; null where the
// record says none, or says when it last did in no time that can be
// read.
function turnedOf(record) {
    const mark = record.turnedBack;
    const last = Date.parse(mark?.last ?? "");
    if (Number.isNaN(last)) {
        return null;
    }
    const at = Date.parse(mark.at ?? "");
    return { at: Number.isNaN(at) ? null : at, last,
        why: typeof mark.why === "string" ? mark.why : "",
        times: typeof mark.times === "number" ? mark.times : 1 };
}

// Whether his `word` on `item` is a done its session turned back: one
// given before the record's mark was last laid. One given since is his
// answer to the row that came back.
function turnedBack(word, item) {
    const turned = item.far?.turned ?? null;
    return turned !== null && word.how === "done" && word.at < turned.last;
}

// Each to-do a session on another machine says, from the daemon's
// `to-do` records by key: its item as its session said it, with who
// keeps it (`from`), whether the daemon finds it ready, and under `far`
// what only a far one has: its key, who says it, whether the daemon
// tells it done, put off or cleared (WaitingCleared.js), each act's ask,
// those that take a word of his back among them where the record gives
// one, and a done owed its session.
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
                cleared: Cleared.toldOf(record),
                clears: Cleared.asksOf(record),
                asks: { done: askOf(record, "done"), notNow: askOf(record, "notNow"),
                    back: record.back?.ask ?? null },
                owed: record.owed ?? null,
                turned: turnedOf(record)
            }
        }));
    }
    const raised = item => (typeof item.raisedAt === "string" ? item.raisedAt : "");
    return listed.sort((one, other) => one.quest.localeCompare(other.quest)
        || raised(one).localeCompare(raised(other)) || one.far.key.localeCompare(other.far.key));
}

// The saying of an item his word is given on: when its session first
// raised it, which stays as it says it again and moves once it is settled
// and raised anew; what it says, whether it's ready apart, since its
// session turns that under one saying; and how it is known done, in one
// word, where it says.
function saying(item) {
    const done = Word.doneWord(item);
    return Object.assign({
        raised: typeof item.raisedAt === "string" ? item.raisedAt : "",
        steady: Waiting.said(Object.assign({}, item, { ready: null }))
    }, done === null ? {} : { done });
}

// Which of what `item` asks reads otherwise than when his `word` was
// given, by name: none while it asks the same, null where what was kept
// can't be read.
function otherwise(word, item) {
    return Word.asksOtherwise({ said: word.steady, done: word.done }, item);
}

// Whether his `word` holds on `item` as it is now: raised when his word
// was given and asking the same of him, in whatever words it says the
// rest, and no done its session turned back since.
function stands(word, item) {
    if (word === undefined || word === null || turnedBack(word, item)) {
        return false;
    }
    const moved = otherwise(word, item);
    return word.raised === saying(item).raised && moved !== null && moved.length === 0;
}

// What a row back under his `word` says of it, as WaitingWord.js's
// wordOn says the folder's: { how, at, anew, changed }, which word and when he
// gave it, whether its session raised it anew since, and else what of its
// ask changed; and, for a done its session turned back, `turned`: when
// it first did, which its one bell goes by, that session's why and how
// often.
function backOf(word, item) {
    const anew = word.raised !== saying(item).raised;
    const back = { how: word.how, at: word.at, anew,
        changed: anew ? [] : otherwise(word, item) ?? [] };
    if (anew || !turnedBack(word, item)) {
        return back;
    }
    const { at, why, times } = item.far.turned;
    return Object.assign(back, { turned: { at, why, times } });
}

// His word `how`, "done", "notNow" or that he took his put-off back
// ("back"), on `item` at `at`, added to the words kept.
function worded(words, item, how, at) {
    return Object.assign({}, words, {
        [item.far.key]: Object.assign({ how }, saying(item), { at })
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
// are the folder's. One his word (`words`) holds on is as his word says,
// done or put off; any other is as the daemon tells it, one he cleared
// gone unless he put it off since, and one that waits again under a
// word of his that holds no longer says so (`back`).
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
        if (Cleared.hides(one, kept ? word : null) || (kept ? word.how === "done" : one.far.done)) {
            continue;
        }
        const putOff = kept ? word.how === "notNow" : one.far.putOff;
        const under = Cleared.farBack(one);
        const back = kept || putOff ? null
            : word === undefined || under?.at > word.at ? under : backOf(word, one);
        const item = Object.assign({}, one, { listed, verdict: null, putOff, back });
        listed += 1;
        (item.ready && !putOff ? now : later).push(item);
    }
    return { now: now.sort(Waiting.before), later: later.sort(Waiting.before) };
}

// Those said on other machines parted: the ones that `stand` to be
// weighed, and the end holds `held` back, each one its session asks him
// itself (`askedItself`) that the daemon doesn't tell as done. `wanted`
// is the addresses of the sessions the agents daemon serves a want of,
// in capitals, null until it has answered.
function parted(afar, wanted) {
    const held = afar.filter(one => !one.far.done && askedItself(one, wanted));
    return { stand: afar.filter(one => !held.includes(one)), held };
}

// Whether a far to-do is an end hold its session puts to him itself: its
// id is an end hold's, its session gives an address, and the agents
// daemon serves a want of that address (`wanted`, in capitals), rung or
// put off, or hasn't said its wants yet (null). One whose session gives
// no address can be matched to no want, and stands as any other.
function askedItself(item, wanted) {
    if (typeof item.id !== "string" || !item.id.startsWith(END_HOLD)) {
        return false;
    }
    const address = typeof item.owner?.address === "string" ? item.owner.address : "";
    return address !== "" && (wanted === null || wanted.includes(address.toUpperCase()));
}

// The asks that tell the daemon which far to-dos For You draws (`lists`),
// now or later, each once a saying: `told` is the `said` last sent of
// each key. An ask is the record's own act's, its item, who says it and
// what it says as given, under the name `drawn`; one whose record bears
// no act has nothing to be told by.
function shown(lists, told) {
    const asks = [];
    for (const item of lists.now.concat(lists.later)) {
        const given = item.far === undefined ? null : item.far.asks.done ?? item.far.asks.notNow;
        if (given === null || given === undefined || told[item.far.key] === given.said) {
            continue;
        }
        asks.push({ key: item.far.key,
            ask: { ask: "drawn", item: given.item, of: given.of, said: given.said } });
    }
    return asks;
}

// Each word of his the daemon's record doesn't say yet, to ask it for:
// the record's own ask for that act, with `of` and `said` as it gave
// them. None for a record that is another saying, that bears no such
// act, or whose ask the daemon refused as it stands (`refused`, by key,
// the `said` of the ask refused), until the record reads otherwise. A
// put-off taken back is owed while the record says the put-off still.
function owed(words, afar, refused) {
    const asks = [];
    for (const item of afar) {
        const word = words[item.far.key];
        if (!stands(word, item)) {
            continue;
        }
        const told = word.how === "done" ? item.far.done
            : word.how === "back" ? !item.far.putOff : item.far.putOff;
        const ask = item.far.asks[word.how] ?? null;
        if (told || ask === null || refused[item.far.key] === ask.said) {
            continue;
        }
        asks.push({ key: item.far.key, how: word.how, ask, at: word.at, item });
    }
    return asks;
}

// His words as they stand once `afar` is heard, at `now`: one whose
// record is told is kept, holding or not, since a to-do back under his
// word says which word (`backOf`) until he answers it again; one whose
// record is told no longer, once the daemon's answer is `whole`, is
// marked as gone since then (`left`) and forgotten a week on, kept until
// then should its record come back. `words` is given back itself where
// nothing moved.
function tended(words, afar, whole, now) {
    const held = {};
    for (const item of afar) {
        held[item.far.key] = item;
    }
    const next = {};
    const left = [];
    let moved = false;
    for (const key of Object.keys(words)) {
        const word = words[key];
        const item = held[key];
        if (item !== undefined && word.gone !== undefined) {
            // Unset rather than taken out: written down, it is the same.
            next[key] = Object.assign({}, word, { gone: undefined });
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
    return { words: moved ? next : words, left };
}

// His words without each taking back that is his word no longer: one
// whose record the daemon tells with no put-off, which bears it out, or
// in another saying, which no word of his stands on. One whose record
// isn't told is kept, to be asked for once it is. `words` itself where
// none goes.
function unbacked(words, afar) {
    const spent = afar.filter(item => words[item.far.key]?.how === "back"
        && !(item.far.putOff && stands(words[item.far.key], item)));
    return spent.reduce((next, item) => unworded(next, item.far.key), words);
}

// Each of `afar` his word holds on though it is said in other words than
// it was given on, as Waiting.js's reworded gives the folder's: its key,
// which word, and what it says now, whether it's ready apart. A put-off
// taken back is no word a row stands under, so it is none of them.
function reworded(afar, words) {
    return afar.filter(item => stands(words[item.far.key], item)
        && words[item.far.key].how !== "back"
        && words[item.far.key].steady !== saying(item).steady)
        .map(item => ({ id: item.far.key, how: words[item.far.key].how,
            says: saying(item).steady, item }));
}

// His word on each far to-do he has one on, by its key, as Waiting.js's
// wordNow gives the folder's: when he gave it and whether it stands on
// that to-do as the daemon tells it now (`afar`).
function wordNow(afar, words) {
    const now = {};
    for (const key of Object.keys(words)) {
        now[key] = { at: words[key].at, stands: false };
    }
    for (const item of afar) {
        if (stands(words[item.far.key], item)) {
            now[item.far.key].stands = true;
        }
    }
    return now;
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

// What the journal is told of the end holds held back (`held`): each as
// it is first held back, and each held before (`told.held`, by key, as
// it was named) that is now drawn (`lists`), or that the daemon tells no
// longer (`afar`), so every such hold can be counted as shown once. One
// drawn that was remembered as said while it was held back
// (`told.hushed`, by key) is said to rise with no notice of its own;
// those still held back are given back as `hushed`. One is named by its
// key where that is a plain one, and by its session's address.
function heldTold(told, held, lists, afar) {
    const before = told.held;
    const named = item => Word.named(item.far.key, sayer(item));
    const now = {};
    const lines = [];
    for (const item of held) {
        now[item.far.key] = before[item.far.key] ?? named(item);
        if (before[item.far.key] === undefined) {
            lines.push(`${now[item.far.key]}, an end left unfinished, is held back from For`
                + " You while that session's ask stands there");
        }
    }
    const drawn = drawnBy(lists);
    const heard = {};
    for (const item of afar) {
        heard[item.far.key] = true;
    }
    for (const key of Object.keys(before).filter(one => now[one] === undefined)) {
        const was = `${before[key]}, held back while that session's ask stood,`;
        if (drawn[key] !== undefined) {
            lines.push(`${was} is drawn in For You now${told.hushed[key] === true
                ? " with no notice of its own: the ask was that hold's one notice" : ""}`);
        } else if (heard[key] !== true) {
            lines.push(`${was} left the to-do daemon's list undrawn`);
        }
    }
    const hushed = {};
    for (const key of Object.keys(told.hushed).filter(one => now[one] !== undefined)) {
        hushed[key] = true;
    }
    return { held: now, lines, hushed };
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
