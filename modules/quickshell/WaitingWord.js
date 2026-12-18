// What Joel's word on a to-do holds to, for Waiting.js (the folder's) and
// WaitingAfar.js (those said on other machines): his done or his put-off
// is given on what the to-do asks of him, and stands while it asks the
// same, in whatever words its owner says the rest. Before 2026-12-17 it
// held to everything the to-do said, so one he had put off came back
// each time its owner reworded why it waits, as if it asked something
// new, and its row said nothing of why it was back (0AC8C136's ask;
// DM2UB0 and VV0WMB, 2026-12-17: "what it ASKS, not why").
// - The ask is its title, its steps, the time it is for, its deadline and
//   how it is known done. Why it waits, its detail, its when and its
//   minutes are its owner's words about the ask, the window is where,
//   and whether he can do it now is turned both ways by the harness as
//   sessions end and resume: none of them is the ask.
// - What is kept beside his word doesn't change shape: what the to-do
//   said then, whole (Waiting.js's `said`), read here by where each
//   field stands in it, and how it was known done beside it. So a word
//   kept before holds as it held, and nothing is lost at an update or
//   by going back. The same is kept of a done, in a map of its own
//   beside the moment he said it, and the raising either word was given
//   on beside it.
// - A to-do back under his word is one of five (VV0WMB, 2026-12-17),
//   which `letter` tells: (a) raised anew since his word, a new ask
//   that rings once; (b) asking otherwise than he put it off on, which
//   is drawn and counted and silent, since he chose Later and its
//   owner's edit gets no bell out of that; (c) put off, and the time it
//   is for moved to one that has come, which rings once as (a); (d)
//   said done and asking otherwise since, a new ask that rings once,
//   its time come or not (DM2UB0, 2026-12-18; before then it was
//   silent until its time had come); (e) said done, and its session
//   turned that done back, which rings once for the first turning
//   back its mark names: he believes it ended, and silence would hold
//   that session on him unheard, where a done given again and turned
//   back once more is a fault to cure, counted and not rung. The
//   journal is told each once, by its letter, so they can be counted
//   (`tended`), and one found the first time this is ever run, at the
//   update that brought it, rings nothing: a pile of bells then would
//   be a bell for the update. What turns one that merely waited into
//   one that holds a session's work would be (c) too, and is not
//   told: nothing a to-do says tells it.
// - A return standing whose time alone moves since, the time it is for
//   or its deadline, is the return it was: it rings nothing more and
//   keeps a bell still owed it. His done's rings again where what it
//   asks him to do changes as it stands (`doingOf`), though the same
//   parts of it read otherwise than his done was given on (DM2UB0,
//   2026-12-18; before it each move of its time rang again).
// Kept apart from Quickshell's types so its cases run in Qt's own engine
// (tests/waiting-on-you.qml, tests/waiting-afar.qml).
.pragma library
.import "WaitingTurned.js" as Turned

// Where in what an item says (Waiting.js's `said`) each thing it asks of
// Joel stands. The to-do daemon reads the same (modules/to-do's
// stream.rs, `ASKS`), so a field added here goes there.
const ASKS = { title: 0, steps: 7, at: 8, deadline: 9 };
// Where whether he can do it now stands in it.
const READY = 4;

// How an item is known done, in the one word a presence says it by (the
// harness's presence-to-dos.ts): person, check, or signal: and the
// signal's name; null where it doesn't say. Never a check's command, so a
// command mended is no news, nor whose check it is.
function doneWord(item) {
    const done = item.doneWhen;
    if (done?.by === "person") {
        return "person";
    }
    if (typeof done?.check === "string" || done?.by === "session") {
        return "check";
    }
    return typeof done?.signal === "string" ? `signal:${done.signal}` : null;
}

// What an item asks of Joel, as one text, so two that ask the same read
// the same: each thing of ASKS and how it is known done.
function asksOf(item) {
    return JSON.stringify(Object.keys(ASKS).map(name => item[name] ?? null)
        .concat([doneWord(item)]));
}

// What an item asks Joel to do, apart from when, as one text: its
// title, its steps and how it is known done.
function doingOf(item) {
    return JSON.stringify([item.title ?? null, item.steps ?? null, doneWord(item)]);
}

// Which of what an item asks Joel to do reads otherwise than `was`,
// that text as it was kept, by the names asksOtherwise gives them: none
// where it reads the same, or where what was kept can't be read.
function doingOtherwise(was, item) {
    const now = JSON.parse(doingOf(item));
    try {
        const then = JSON.parse(was);
        return ["title", "steps", "done"]
            .filter((_name, at) => JSON.stringify(then[at]) !== JSON.stringify(now[at]));
    } catch (_unread) {
        return [];
    }
}

// Which of what an item asks reads otherwise than when Joel's `word` was
// given on it, by name, in ASKS' order and then `done`: none while it
// asks the same, so his word stands; null where what was kept can't be
// read. `word` is { said, done }: what the item said then, whole, and
// how it was known done, which a word kept before his word held to the
// ask doesn't say, and an item may not: either counts as unchanged.
function asksOtherwise(word, item) {
    let was = null;
    try {
        was = JSON.parse(word?.said);
    } catch (_unread) {
        was = null;
    }
    if (!Array.isArray(was)) {
        return null;
    }
    const same = name => JSON.stringify(was[ASKS[name]] ?? null)
        === JSON.stringify(item[name] ?? null);
    const moved = Object.keys(ASKS).filter(name => !same(name));
    const done = doneWord(item);
    return typeof word.done === "string" && done !== null && word.done !== done
        ? moved.concat(["done"]) : moved;
}

// Whether an item says another raising than the one Joel's `word` was
// given on; null where the word keeps no raising, as one kept before a
// word kept its raising. One that said no raising then and says one now
// is raised anew.
function raisedSince(word, item) {
    return word?.raised === undefined ? null : (item.raisedAt ?? null) !== word.raised;
}

// How Joel's word stands on an item of the folder's, from when he said
// it done (`done`), what it asked then (`on`, { said, done, at, raised },
// read only under the moment of that done) and his put-off of it
// (`put`, { said, done, at, raised }), each undefined where there is
// none: `gone`, said done and standing; `putOff`, his put-off holding;
// and `back`, for one that waits again under a word of his that holds no
// longer, { how, at, anew, changed }: which word and when he gave it,
// whether its owner raised it anew since, and else what of its ask
// changed. His word holds under the raising it was given on while the
// item asks the same: raised anew it is an ask he has never seen, and
// asking otherwise it is one he has not answered. A done kept before
// what its item asked was kept beside it holds whatever the item says
// after, until it is raised after that done, and a put-off kept before
// its raising was kept holds through any raising. The later of the two
// is his word: a put-off he gives on a done that came back is read, not
// that done. The to-do daemon weighs the same (modules/to-do's
// stream.rs, `joel`).
function wordOn(item, done, put, on) {
    const asked = done !== undefined && on?.at === done ? on : undefined;
    const anew = done !== undefined
        && (raisedSince(asked, item) ?? Date.parse(item.raisedAt ?? "") > done);
    if (done !== undefined && !anew) {
        const changed = asked === undefined ? null : asksOtherwise(asked, item);
        if (changed === null || changed.length === 0) {
            return { gone: true, putOff: false, back: null };
        }
        if (!(put?.at > done)) {
            return { gone: false, putOff: false,
                back: { how: "done", at: done, anew: false, changed } };
        }
    }
    if (put !== undefined && !(anew && done > put.at)) {
        if (raisedSince(put, item) === true) {
            return { gone: false, putOff: false,
                back: { how: "notNow", at: put.at, anew: true, changed: [] } };
        }
        const otherwise = asksOtherwise(put, item);
        const holds = otherwise !== null && otherwise.length === 0;
        return { gone: false, putOff: holds, back: holds ? null
            : { how: "notNow", at: put.at, anew: false, changed: otherwise ?? [] } };
    }
    return { gone: false, putOff: false,
        back: anew ? { how: "done", at: done, anew: true, changed: [] } : null };
}

// A key the journal may be told: a quest's id and an item's, of letters,
// digits and the marks an id is made with. Any other is its session's
// own words.
const PLAIN_KEY = /^[A-Za-z0-9._:-]{1,120}$/;

// A to-do as the journal names it: by its key where that is a plain
// one, and by who says it (`who`: a session by its address, or this
// machine's folder).
function named(key, who) {
    return `a to-do ${PLAIN_KEY.test(key) ? key : "whose key is no plain name"} of ${who}`;
}

// His word in the journal's words.
function wordSaid(how) {
    return how === "done" ? "done" : how === "clear" ? "clear" : "put-off";
}

// Each thing a to-do asks, in the journal's words.
const ASKED = { title: "its title", steps: "its steps", at: "its time",
    deadline: "its deadline", done: "how it is known done" };

// Some of the things a to-do asks, as the journal lists them.
function askedSaid(things) {
    return things.map(one => ASKED[one] ?? one).join(", ");
}

// Which return a to-do back under his word is, at `now`: "a", raised
// anew; "c", put off and the time it is for moved to one that has
// come; "d", said done and asking otherwise since; else "b". A turning
// back is weighed apart (tended), since one that rings nothing pays no
// bell a changed ask is owed.
function letter(item, now) {
    const back = item.back;
    if (back.anew) {
        return "a";
    }
    if (back.how === "done") {
        return back.changed.length > 0 ? "d" : "b";
    }
    return back.changed.includes("at") && Date.parse(item.at ?? "") <= now ? "c" : "b";
}

// What tells one return of a to-do from another: which word of his it
// is back under, its raising, what of its ask changed and the time it
// is for (`plainToken`); and, for a done its session turned back, when
// it first did, so one that waited otherwise and is then turned back is
// another return. One with no turning is told as it was before any
// was, so what was remembered then is still known.
function plainToken(item) {
    const back = item.back;
    return [back.how, back.at, item.raisedAt ?? null, back.changed, item.at ?? null];
}
function token(item) {
    const turned = item.back.turned ?? null;
    return JSON.stringify(turned === null ? plainToken(item)
        : plainToken(item).concat([turned.at]));
}

// What an item said, whole, without whether he can do it now, which the
// harness turns both ways under one saying; as given where it can't be
// read.
function steady(said) {
    try {
        const was = JSON.parse(said);
        if (Array.isArray(was)) {
            was[READY] = null;
            return JSON.stringify(was);
        }
    } catch (_unread) {
        return said;
    }
    return said;
}

// What the journal is told as a to-do comes back, the `which` of the
// five it is and whether it rings; none does that is found the `first`
// time ever, nor one whose time `alone` moved as it stood. One that
// was back already, and is back otherwise now, `still` waits: it is no
// return to count.
function backLine(name, item, told) {
    const back = item.back;
    const rings = told.alone ? "its time alone moved since, so it rings nothing"
        : { a: "a new ask, so it rings once", b: "silent",
            c: "its time has come, so it rings once", d: "a changed ask, so it rings once",
            e: Turned.TURN_RINGS[told.turn] }[told.which];
    const bell = told.first && told.which !== "b" ? "found at the update, so not rung" : rings;
    const waits = told.still ? "still waits" : "waits again";
    if (back.anew) {
        return `${name} ${waits}, raised anew since the person's ${wordSaid(back.how)} was`
            + ` given on it (${told.which}), ${bell}`;
    }
    // Its session turned his done back: how often, and never that
    // session's why, which is its own words. One told by its changed
    // ask says that ask.
    if ((back.turned ?? null) !== null && (told.which === "e" || back.changed.length === 0)) {
        const often = back.turned.times > 1 ? `, ${back.turned.times} times` : "";
        return `${name} ${waits}, the person's done turned back by its session${often}`
            + ` (${told.which}), ${bell}`;
    }
    const asks = back.changed.length === 0 ? "what it asked then can't be read"
        : askedSaid(back.changed);
    return `${name} ${waits}, asking otherwise than the person's ${wordSaid(back.how)} was`
        + ` given on: ${asks} (${told.which}), ${bell}`;
}

// The word a return is back under, read out of what tells it apart
// (`token`): which word, when he gave it, the raising it is of and the
// turning back it was told with, undefined for none; null where that
// can't be read.
function under(kept) {
    try {
        const [how, at, raised, , , turned] = JSON.parse(kept.token);
        return { how, at, raised, turned };
    } catch (_unread) {
        return null;
    }
}

// How a return that leaves what is remembered ended, for the journal.
// `word` is his word on that to-do now, { at, stands }, undefined where
// he has none: given at another moment than the one it was back under,
// he answered it; standing, it asks again as that word was given on.
// Else, where it is `drawn` still, it waits on and is back no longer,
// his word on it lost or held by the daemon alone; and where it isn't,
// it left For You with no word of his, taken back by its owner or gone
// with it.
function ended(before, word, drawn) {
    const was = under(before);
    if (word !== undefined && word.at !== was?.at) {
        return "until the person answered it";
    }
    if (word?.stands === true) {
        return `until it asked again as the person's ${wordSaid(was?.how)} was given on,`
            + " which stands";
    }
    return drawn ? "and waits on, no longer back under the person's word"
        : "and left For You with no word of the person's on it";
}

// What the journal is told as a return leaves what is remembered, at
// `now`: which of the four it was, how long it stood, and `how` it
// ended. Before 2026-12-17 only one back silent was told as it left, in
// one line whether he answered it or not, so a bell rung for a row its
// session then took back could not be counted (MJ1XJC).
function leftLine(before, how, now) {
    const stood = ((now - before.at) / 1000).toFixed(1);
    return `${before.name}, back${before.letter === "b" ? " silent" : ""}`
        + ` (${before.letter}), stood ${stood} s ${how}`;
}

// Whether two memories by id hold the same, in whatever order.
function alike(one, other) {
    const ids = Object.keys(one);
    return ids.length === Object.keys(other).length
        && ids.every(id => JSON.stringify(one[id]) === JSON.stringify(other[id]));
}

// What is remembered of the to-dos back under his word and of those said
// in other words, once what waits is weighed at `now`, with what the
// journal is told of it (`lines`), each thing once. `memory` is { since,
// back, same }: when this was first ever run; each to-do back, by its
// id, as { token, letter, at, name, far, owed, doing }, the return it
// is, when it came back, whether a bell is owed it still and what it
// asked him to do when last weighed; and what each to-do
// his word holds on says now, { says, far }, where that is other words
// than his word was given on. `heard` is what waits: `rows`, each to-do
// drawn, { id, name, far, item }; `held`, each of those his word holds
// on, { id, name, far, how, says }; `whole`, whether the folder's
// (`home`) and those said on other machines (`afar`) were each heard
// whole, so one not among them is gone rather than unread; and `words`,
// his word on each to-do he has one on, by its id, { at, stands }, the
// folder's (`home`) apart from the far ones' (`afar`) since a key may be
// both (Waiting.js's and WaitingAfar.js's wordNow), which tells how a
// return that leaves ended. `memory` is given back itself where nothing
// moved.
function tended(memory, heard, now) {
    const { rows, held, whole } = heard;
    const wordOf = (id, far) => (far ? heard.words?.afar : heard.words?.home)?.[id];
    const first = typeof memory?.since !== "number";
    // What a shell from before this bell kept holds no count of
    // turnings, which every one with it keeps from its first.
    const older = !first && memory.turns === undefined;
    const was = { back: memory?.back ?? {}, same: memory?.same ?? {},
        turned: memory?.turned ?? {}, turns: memory?.turns ?? Turned.NO_TURNS };
    const next = { since: first ? now : memory.since, back: {}, same: {} };
    let turned = was.turned;
    let turns = was.turns;
    const unread = one => !(one.far ? whole.afar : whole.home);
    const lines = [];
    const drawn = {};
    for (const row of rows) {
        drawn[row.id] = true;
        const before = was.back[row.id];
        if ((row.item.back ?? null) === null) {
            continue;
        }
        // What it asks him to do, kept beside a return from 2026-12-18:
        // one kept before then takes it as it stands.
        const doing = doingOf(row.item);
        const asksMore = row.item.back.how === "done" && (before?.doing ?? doing) !== doing;
        if (before?.token === token(row.item) && !asksMore) {
            next.back[row.id] = before.doing === doing ? before
                : Object.assign({}, before, { doing });
            continue;
        }
        const mark = row.item.back.turned ?? null;
        // Drawn back by a shell that told no turning apart, it was
        // said then, in silence: the update that brings this bell
        // rings for none that stood before it.
        if (older && mark !== null && before?.token === JSON.stringify(plainToken(row.item))) {
            next.back[row.id] = Object.assign({}, before, { token: token(row.item) });
            turned = mark.at === null ? turned : Turned.turnKept(turned, row.id, mark.at);
            continue;
        }
        const kept = before === undefined ? null : under(before);
        // Back under another word of his than before, he answered the
        // return remembered, and this is one more.
        const answered = before !== undefined && kept?.at !== row.item.back.at;
        // Raised anew once more under the same word, the raising
        // remembered is over and this is one more.
        const raisedAgain = before !== undefined && !answered && row.item.back.anew
            && kept?.raised !== (row.item.raisedAt ?? null);
        if (answered) {
            lines.push(leftLine(before, "until the person answered it", now));
        } else if (raisedAgain) {
            lines.push(leftLine(before, "until it was raised anew", now));
        }
        const still = before !== undefined && !answered && !raisedAgain;
        // A turning is news where this return wasn't remembered with
        // it. It is the return's kind where it is a first one, or
        // where the ask is owed no bell of its own; else the ask is,
        // and the turning is counted beside it.
        const turn = mark !== null && (!still || kept?.turned !== mark.at)
            ? Turned.turnOf(turned, row.id, mark) : null;
        const plain = letter(row.item, now);
        // Its time alone moved as it stood, rung or owed its bell: it
        // is the return it was.
        if (still && turn === null && before.doing === doing
            && plain !== "b" && before.letter !== "b") {
            next.back[row.id] = Object.assign({}, before, { token: token(row.item) });
            lines.push(backLine(row.name, row.item, { which: plain, still, alone: true }));
            continue;
        }
        const which = turn !== null && (turn === "first" || plain === "b") ? "e" : plain;
        const owed = !first && (which === "e" ? turn === "first" : which !== "b");
        next.back[row.id] = { token: token(row.item), letter: which,
            at: still && before.letter === "b" && which === "b" ? before.at : now,
            name: row.name, far: row.far, owed, doing };
        lines.push(backLine(row.name, row.item, { which, first, still, turn }));
        if (turn !== null) {
            turned = mark.at === null ? turned : Turned.turnKept(turned, row.id, mark.at);
            // One bell stands for both where the changed ask wasn't
            // remembered so already.
            const rang = which === "e" && owed;
            turns = Turned.turnCounted(turns, turn, rang,
                rang && plain === "d" && !(still && before.letter === "d"));
            lines.push(Turned.turnsLine(turns));
        }
    }
    for (const id of Object.keys(was.back).filter(one => next.back[one] === undefined)) {
        const before = was.back[id];
        if (unread(before) && drawn[id] !== true) {
            next.back[id] = before;
        } else {
            lines.push(leftLine(before,
                ended(before, wordOf(id, before.far), drawn[id] === true), now));
        }
    }
    for (const one of held) {
        next.same[one.id] = { says: one.says, far: one.far };
        if (was.same[one.id]?.says === one.says) {
            continue;
        }
        lines.push(first && one.how === "notNow"
            ? `${one.name} went back under the person's put-off at the update: it asks the`
                + " same in other words"
            : `${one.name} was said in other words and asks the same, so the person's`
                + ` ${wordSaid(one.how)} stands`);
    }
    for (const id of Object.keys(was.same)) {
        if (next.same[id] === undefined && unread(was.same[id]) && drawn[id] !== true) {
            next.same[id] = was.same[id];
        }
    }
    // The count is kept from the first, which says a shell with this
    // bell wrote it; the first turnings only once there is one.
    Object.assign(next, Object.keys(turned).length > 0 ? { turned, turns } : { turns });
    const same = !first && !older && alike(next.back, was.back) && alike(next.same, was.same)
        && turned === was.turned && turns === was.turns;
    return { memory: same ? memory : next, lines };
}

// What the journal is told as the bell owed a return raised anew is let
// go: its session's own ask to him was the one notice of that raising.
function unrungLine(name) {
    return `${name}, back (a), rings nothing after all: that session's ask, which the`
        + " person has had, was that raising's one notice";
}

// Whether a bell is owed the to-do `id` for the return `item` is.
function owes(memory, id, item) {
    const kept = memory?.back?.[id];
    return (item.back ?? null) !== null && kept?.owed === true && kept.token === token(item);
}

// What is remembered once the bell owed the to-do `id` has rung.
function rung(memory, id) {
    const back = Object.assign({}, memory.back);
    back[id] = Object.assign({}, back[id], { owed: false });
    return Object.assign({}, memory, { back });
}
