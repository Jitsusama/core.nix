// This machine's folder's to-dos as the to-do daemon's records say them,
// for WaitingOnYou.qml. Before 2026-12-18 For You weighed each of them
// itself, from the node's telling of the folder and its own read of
// mission/settled.json, where the state of one a session on another
// machine says came from the daemon (WaitingAfar.js). The daemon keeps
// his done on a folder's to-do through a new raising until a session took
// it, and moves settled.json to that raising before it reads his word
// (modules/to-do's README, His Done on the Folder's). The raising reached
// the shell by the node and the moved file by the daemon, in no order, so
// a to-do he had marked done could show as raised anew and ring in the
// moment between; and nothing the daemon says on such a record reached a
// row: that nobody could be told his done, that its session turned it
// back, or where a done of his stands (O92WVB, 2026-12-18).
// - The node says which to-dos the folder holds and who keeps each. The
//   daemon's record of one, `to-do:<hypha>:<id>` with no `far`, says the
//   rest: the item as its file has it, whether he can do it now, what the
//   daemon found, and how his word stands on it. So one telling is one
//   judgement, and the node's item is never weighed by the daemon's word.
// - One whose record a telling lacks keeps the record last told for as
//   long as the node tells it: the daemon holds no record of a file it
//   couldn't read for a turn, as one being replaced.
// - One the daemon has told no record of is weighed as it was, from the
//   node and settled.json (Waiting.js's sorted), so a to-do the daemon
//   can't read, and a daemon that isn't there, hide nothing. That
//   weighing can still show a done to-do said again for the moment
//   before the file is read.
// - His word given here that the record doesn't say yet stands over it
//   (Waiting.js's toldWord), so a row goes at his press.
// - A clear of his keeps its to-do out of every list, as the daemon's
//   `cleared` says. One cleared that asks otherwise waits again as one
//   never answered: no surface says a clear yet.
// Kept apart from Quickshell's types, so the `needs-you-is-true` check
// runs it in Qt's own engine (tests/waiting-home.qml).
.pragma library
.import "Waiting.js" as Waiting
.import "WaitingAfar.js" as Afar

// The front of a to-do's key, as the to-do daemon gives them.
const TO_DO = "to-do:";

// His word as a row back under it names it, by the daemon's word for it.
// A clear is none of them.
const HOW = { done: "done", "not now": "notNow" };

// What a row back under his word says of it, from the record's `joel`
// and what the record says of a done turned back (WaitingAfar.js's
// turnedOf), as WaitingWord.js's wordOn says it of the file: { how, at,
// anew, changed }, with `untold` where it is raised anew after a done
// nobody could be told, and `turned` for a done its session turned back.
// That done has left settled.json, so the record says no word of his and
// `at` is null: when he gave it is known no longer. Null where his word
// holds, or he has given none.
function backOf(his, turned) {
    const mark = turned === null ? null
        : { at: turned.at, why: turned.why, times: turned.times };
    const how = HOW[his?.said];
    const waits = how !== undefined && typeof his.at === "number"
        && (his.anew === true || his.current === false);
    if (!waits) {
        return mark === null || his !== null ? null
            : { how: "done", at: null, anew: false, changed: [], turned: mark };
    }
    const anew = his.anew === true;
    const back = { how, at: his.at, anew,
        changed: anew || !Array.isArray(his.changed) ? [] : his.changed };
    if (anew) {
        return how === "done" && his.untold === true
            ? Object.assign(back, { untold: true }) : back;
    }
    return how !== "done" || mark === null || his.at >= turned.last ? back
        : Object.assign(back, { turned: mark });
}

// One record of the folder's as For You reads it: the `item` its file
// has; whether it is `gone` from his lists, done or cleared, a done still
// owed its session among them; whether it stands under `now`; whether he
// can do it (`ready`); what the daemon found (`verdict`); whether his
// put-off holds (`putOff`); what it is `back` under; when he gave the
// word the record says (`at`, null for none); and where a done of his
// stands, for History (`answered`, WaitingAfar.js's answeredOf).
function said(record) {
    const his = record.joel ?? null;
    const answered = Afar.answeredOf(record);
    const gone = record.state === "done" || record.state === "cleared"
        || answered?.stands === "owed";
    const putOff = !gone && his?.said === "not now" && his.current === true;
    // That nobody could be told his done is said on his word and on why
    // the row rose (modules/to-do's rose/untold.rs): either says it.
    const word = record.rose?.untold === true && his !== null
        ? Object.assign({}, his, { untold: true }) : his;
    return { item: record.item, gone, now: record.state === "now",
        ready: record.ready === true, verdict: record.verdict ?? null, putOff,
        back: gone || putOff ? null : backOf(word, Afar.turnedOf(record)),
        at: typeof his?.at === "number" ? his.at : null, answered };
}

// What the daemon says of each to-do the folder holds (`asked`, as the
// node serves them), by identity, from its records by key (`held`): one
// with no record keeps what was said of it before (`was`), and one never
// told is absent. Null until the daemon has answered (`heard`), so
// nothing is read from a watch that has said nothing.
function served(held, asked, was, heard) {
    if (!heard) {
        return null;
    }
    const told = {};
    for (const one of asked) {
        const id = Waiting.identity(one);
        const record = held?.[TO_DO + id];
        const titled = typeof record?.item?.title === "string" && record.item.title !== "";
        if (titled && record.far !== true) {
            told[id] = said(record);
        } else if (was?.[id] !== undefined) {
            told[id] = was[id];
        }
    }
    return told;
}

// Where his done stands on each to-do of the folder's the daemon tells
// (`told`), by identity, for History: { at, stands } as the record says
// it, null where it says no done of his. One the daemon tells nothing of
// is absent, and read from settled.json (launcher/ForYou.js's
// settledItems).
function answered(told) {
    const stands = {};
    for (const id of Object.keys(told ?? {})) {
        stands[id] = told[id].answered;
    }
    return stands;
}
