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
//   by going back.
// Kept apart from Quickshell's types so its cases run in Qt's own engine
// (tests/waiting-on-you.qml, tests/waiting-afar.qml).
.pragma library

// Where in what an item says (Waiting.js's `said`) each thing it asks of
// Joel stands. The to-do daemon reads the same (modules/to-do's
// stream.rs, `ASKS`), so a field added here goes there.
const ASKS = { title: 0, steps: 7, at: 8, deadline: 9 };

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
    } catch (error) {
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

// How Joel's word stands on an item of the folder's, from when he said
// it done (`done`) and his put-off of it (`put`, { said, done, at }),
// either undefined: `gone`, said done and not raised since; `putOff`,
// his put-off holding; and `back`, for one that waits again under a word
// of his that holds no longer, { how, at, anew, changed }: which word
// and when he gave it, whether its owner raised it anew since, and else
// what of its ask changed. A done holds whatever the item says after,
// until its owner settles it and raises it anew, which is an ask he has
// never seen; a put-off holds while it asks the same. The later of the
// two is his word.
function wordOn(item, done, put) {
    const anew = done !== undefined && Date.parse(item.raisedAt ?? "") > done;
    if (done !== undefined && !anew) {
        return { gone: true, putOff: false, back: null };
    }
    if (put !== undefined && !(anew && done > put.at)) {
        const otherwise = asksOtherwise(put, item);
        const holds = otherwise !== null && otherwise.length === 0;
        return { gone: false, putOff: holds, back: holds ? null
            : { how: "notNow", at: put.at, anew: false, changed: otherwise ?? [] } };
    }
    return { gone: false, putOff: false,
        back: anew ? { how: "done", at: done, anew: true, changed: [] } : null };
}

// Stubs, so the cases that hold what is told and rung as a to-do waits
// again fail by what they assert: the code is the next commit's.
function named(_key, _who) {
    return "";
}
function tended(_memory, _heard, now) {
    return { memory: { since: now, back: {}, same: {} }, lines: [] };
}
function owes(_memory, _id, _item) {
    return false;
}
function rung(memory, _id) {
    return memory;
}
