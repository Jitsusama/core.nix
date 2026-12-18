// What s does to the launcher's rows, as Operators.js says what d and y
// do: which of a row's acts saves it for later, what the foot says once
// some were saved, and what it says on a row of For You where s saves
// nothing, in place of the bare "nothing to save for later" every other
// row says: a menu holds entries and is none; History's entries are done
// with; an act inside an entry is the entry's, saved from the entry's
// own line; and what its owner keeps for later waits on its owner
// (O3RDTN's design, 2026-12-18: Later is one place, and ss the one key
// that puts an entry there or brings it back). And how an entry kept for
// later says so at its side. Apart from the view, so tests/for-you.qml
// holds it in Qt's own engine.
.pragma library

// For You's own row and its History's, by their keys (Now.qml's waiting
// and historyRow); a source's own History is keyed under the same.
const FOR_YOU = "on:waitingOnYou";
const HISTORY = "on:waiting:history";

// The act s does on a row: the one the row says saves it (`saves`, as
// Now.qml gives an entry with no act of its own for it), else the row
// itself or the first of its actions that is the key language's snooze
// (modules/keys/language.toml), as Save It for Later and Bring It Back
// are; null where it has none, or one with nothing to run.
function saveOf(row, actions) {
    if (typeof row.saves === "function") {
        return row.saves();
    }
    const saves = one => one.command === "snooze" && typeof one.run === "function";
    return saves(row) ? row : actions.find(saves) ?? null;
}

// What s is said to do with a save, at the foot and while it waits: the
// save's own word where it says one (`saves`), as Bring It Back says
// "bring back", else its verb, as Save It for Later's is "later".
function savesSaid(save, verb) {
    return save.saves ?? verb;
}

// Each row's save over the rows taken, with its place, rows with none
// left out: what s does there.
function savesIn(rows, actionsOf) {
    return rows
        .map(({ at, row }) => ({ at, action: saveOf(row, actionsOf(row)) }))
        .filter(save => save.action !== null);
}

// Whether a row holds entries and is none itself: a menu, which For You
// files nothing under as a thing of a kind (Now.qml's forYou), or a row
// whose rows are things of their own, as Desktop and To Look At are.
function holds(row) {
    return row.verb === "more" && (row.forYou === undefined || row.nested === true);
}

// Which refusal one row gives, by its name among the words (frame.json's
// operators.unsaved), or "" where it gives none. A row met with no step
// into For You gives none; within, a row that holds entries gives its
// own before anything else, History's entries are done with whatever
// they are, a row gives the one it says itself (`unsaved`, as a to-do
// its owner keeps for later does), and an act gives the entry's only
// where s on the entry's own line would save it (`saves`).
function refusal(trail, row, saves) {
    if (row.key !== FOR_YOU && !trail.some(step => step.key === FOR_YOU)) {
        return "";
    }
    if (holds(row)) {
        return "menu";
    }
    const holder = trail[trail.length - 1];
    if (String(holder?.key ?? "").startsWith(HISTORY)) {
        return "kept";
    }
    if (row.unsaved) {
        return row.unsaved;
    }
    return holder?.forYou !== undefined && saves(holder) ? "act" : "";
}

// What the foot says where s saved nothing over `rows`, the rows taken:
// one row's own refusal, with what it waits for where it says (`waits`),
// else that there was nothing to save. `trail` is the rows stepped into,
// outermost first, `saves` whether a row has a save of its own, and
// `words` the operators' words (frame.json).
function said(trail, rows, saves, words) {
    const row = rows.length === 1 ? rows[0] : null;
    const which = row === null ? "" : refusal(trail, row, saves);
    return waited(words.unsaved?.[which] ?? words.noSave ?? "", row);
}

// A refusal with what its row waits for put in, as its owner says it.
function waited(line, row) {
    return line.replace("{waits}", () => String(row?.waits ?? ""));
}

// What the foot says once s has done what u can take back, until the
// next key: one act's own line where it says one (`tells`), as an ask's
// says its session is told and one brought back says where it is; else
// how many were saved, or brought back where every one was (`back`),
// with how many rows were passed over where any was.
function doneSaid(actions, passed, words) {
    const line = actions.length === 1 && passed === 0 ? actions[0].tells ?? words.savedOne
        : passed > 0 ? words.savedSome
        : actions.every(action => action.back === true) ? words.backMany : words.saved;
    return (line ?? "").replace("{count}", String(actions.length))
        .replace("{passed}", String(passed));
}

// What u says once it has taken back one change that says its own word
// for that (`undone`), as a bring-back taken back says where the entry
// is again; "" for any other, which the launcher counts.
function undoneSaid(entries) {
    return entries.length === 1 ? entries[0].undone ?? "" : "";
}

// How an entry kept for later says so at its side, after the word: by
// him, with when where that is on record, today its time and before
// today its day (`say.day` and `say.time`, as For You says a moment);
// or by its owner, in its owner's words for what it waits for, a phrase
// of the launcher's own for a sign it waits on (`when`), or neither.
// `held` is { by, at, waits, when }; `words` For You's (on.json's said).
function side(held, now, say, words) {
    if (held.by === "you") {
        const at = Number(held.at ?? 0);
        if (!(at > 0)) {
            return words.laterYours ?? "";
        }
        const day = say.day(at, now);
        const when = day === "" ? say.time(at) : day;
        return (words.laterYoursAt ?? "").replace("{when}", () => when);
    }
    if ((held.waits ?? "") !== "") {
        return (words.laterWaits ?? "").replace("{waits}", () => held.waits);
    }
    return (held.when ?? "") !== ""
        ? (words.laterWhen ?? "").replace("{when}", () => held.when) : words.laterUnready ?? "";
}

// Which refusal an entry its owner keeps for later gives s and d, by its
// name among the words: its owner's words for what it waits for, a sign
// it waits on, or neither.
function ownersRefusal(held) {
    return (held.waits ?? "") !== "" ? "owner" : (held.when ?? "") !== "" ? "when" : "unready";
}

// The entries he saved for later himself, as Now.qml keeps those with no
// record of their own, by each one's name (an item's `is`) and when, in
// milliseconds: as their file keeps them, anything else there, or a file
// that isn't one, being none.
function read(text) {
    let parsed = null;
    try {
        parsed = JSON.parse(text);
    } catch (_unread) {
        parsed = null;
    }
    const held = parsed !== null && typeof parsed === "object" && !Array.isArray(parsed)
        ? parsed : {};
    const next = {};
    for (const name of Object.keys(held)) {
        if (Number.isFinite(held[name]) && name !== "__proto__") {
            next[name] = held[name];
        }
    }
    return next;
}

// How many are remembered at most, the newest kept, so the file they are
// kept in never grows without end as entries come and go. One is kept
// though its entry has gone: an entry is named by what it says, so one
// said again the same is the one he saved, and nothing here can tell an
// entry that ended from one whose source hasn't been heard yet.
const KEPT = 500;

// Those with one more, saved at `at`, the last saved kept last, and
// those without one.
function kept(was, name, at) {
    const next = {};
    for (const each of Object.keys(was ?? {}).filter(one => one !== name).slice(1 - KEPT)) {
        next[each] = was[each];
    }
    next[name] = at;
    return next;
}

function without(was, name) {
    const next = {};
    for (const each of Object.keys(was ?? {})) {
        if (each !== name) {
            next[each] = was[each];
        }
    }
    return next;
}
