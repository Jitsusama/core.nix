// What the shell still works out of a notice itself: what its sender
// offers on its card, its sender's own Read, and the line of what it
// said that holds what was typed, as a search lists it. Its rows, their
// drawers and their acts are the notices daemon's (modules/notices'
// row.rs). Apart from the shell, so tests/notice.qml can hold it in Qt's
// own engine.
.pragma library

// What a notice offers, from its sender's actions: every one but the one
// that opens what it's about, each its identifier and text.
function offers(actions) {
    return actions
        .filter((action) => action.identifier !== "default")
        .map((action) => ({ identifier: action.identifier, text: action.text }));
}

// Its sender's own Read, where it offers one among its actions, by its
// identifier or its words, else null: what d sends at once as it's done
// with a notice on its card.
const READ_ACT = /^(mark[-_ ]?(as[-_ ]?)?)?read$/i;
function readOffer(actions) {
    return actions.find((action) => READ_ACT.test(action.identifier) || READ_ACT.test(action.text))
        ?? null;
}

// How a notice's row is named, the same in every list (VKCF3Z,
// 2026-11-08): by its title, its note the line of its body holding what
// was typed, or its body's first line while nothing typed is only there.
// One with no title is named by its body's first line, with nothing in
// its note. `typed` holds the words typed, and `holds(text, word)` says
// whether a text holds one as the search finds it (Fuzzy.js), so the line
// shown is the one that was found.
function named(summary, body, typed, holds) {
    const lines = String(body ?? "")
        .split("\n")
        .map((line) => line.trim())
        .filter((line) => line !== "");
    const first = lines.length > 0 ? lines[0] : "";
    const title = String(summary ?? "").trim();
    if (title === "") {
        return { name: first, note: "" };
    }
    const bodyOnly = typed.filter((word) => !holds(title, word));
    if (bodyOnly.length === 0) {
        return { name: title, note: first };
    }
    // The line holding the most of them, the first among equals.
    let best = first;
    let most = 0;
    for (const line of lines) {
        const held = bodyOnly.filter((word) => holds(line, word)).length;
        if (held > most) {
            best = line;
            most = held;
        }
    }
    return { name: title, note: best };
}

// Each row as a copy, its note (`count`) the line of its body named
// holds the words typed, worked out only once something reads it. A
// search finds every notice that holds what's typed, but the main search
// shows only its best, the rest behind one row, so lining each at once
// spent 40 to 90 ms of a letter over 800 notices, more than all else the
// search does. Anything that reads every found row's note, a sort by it
// or a copy of them all, gives that back, so read only the rows shown.
// Each is a copy, so a search or a program's row never
// changes the note of a row shown elsewhere, its fields read from the
// row's getters: copying their descriptors instead, to leave them
// unread, took three to four times as long in Qt's engine. Its note is
// made a getter before any field is copied, never after: Qt 6.12 keeps
// the slot of a field's setter once for every shape grown from the one
// it was first turned in, so turning the row's own `count` into a
// getter wrote that setter over another field, or past the copy's end,
// which crashed the shell at 11:09 on 2026-11-11.
function lined(rows, typed, holds) {
    return rows.map((row) => {
        const copy = {};
        let note = null;
        Object.defineProperty(copy, "count", {
            enumerable: true,
            configurable: true,
            get: () => {
                if (note === null) {
                    note = named(row.title, row.wrote, typed, holds).note;
                }
                return note;
            },
            set: (said) => {
                note = said;
            },
        });
        for (const field of Object.keys(row)) {
            if (field !== "count") {
                copy[field] = row[field];
            }
        }
        return copy;
    });
}

// A row's copy for every search to list, its note the line of its body
// that holds the words `searched` says were typed last, worked out once
// it's read for those words. Made once for each row and kept, where a
// copy made for each row found on each key (lined) spent 35 of the 36
// ms "c" took over 1,000 notices, in Qt's engine offscreen (2026-11-11).
// A search lists only its own words' rows, so one copy shared by every
// search never shows another's note. Its note is a getter made before
// any field is copied, as lined's is.
function lining(row, searched, holds) {
    const copy = {};
    let words = null;
    let note = "";
    Object.defineProperty(copy, "count", {
        enumerable: true,
        configurable: true,
        get: () => {
            if (words !== searched.words) {
                words = searched.words;
                note = named(row.title, row.wrote, words, holds).note;
            }
            return note;
        },
        set: (said) => {
            words = searched.words;
            note = said;
        },
    });
    for (const field of Object.keys(row)) {
        if (field !== "count") {
            copy[field] = row[field];
        }
    }
    return copy;
}

// Each shape of notice met, by what says it, and the word its rows share:
// at most MOST_SHAPES, none said in more than LONGEST_SHAPE characters,
// since a sender words its own acts and a shape met is kept while the
// shell runs. A notice past either says no word, so it's weighed itself.
const SHAPES = Object.create(null);
const MOST_SHAPES = 256;
const LONGEST_SHAPE = 2048;
let shapes = 0;

// What the foot at rest says Return on a notice does and ends, beside its
// verb alone, or "" where the verb says enough: `act` is the first the
// daemon served it, which Return does, and `said` that act's words
// (words/notices.json's `said`). Unread, the act reads it as it's done,
// every act on a notice marking it read (the daemon's row.rs), so the
// foot says so with the act's word, "open, read" or "go to it, read": a
// notice is read only by a key whose foot said it would be. One whose
// first act is its details has nothing to open or go to, and Return
// steps in among its acts, which reads nothing and says nothing more.
function returnSaid(read, act, said) {
    if (read || act === undefined || act.step === "drawer") {
        return "";
    }
    return String(said.reads ?? "");
}

// What of an act the foot's keys can turn on: its key, the name its
// sender gave it, how it's done, whether it closes the launcher, the
// program it opens in, whether what it opens, goes to or copies is
// there to act on, and which fields it holds, never the rest of what
// they hold, which is the notice's own.
function actShape(act) {
    const held = Object.keys(act).filter((field) => act[field] !== undefined);
    const there = (field) => typeof act[field] === "string" && act[field] !== "";
    return [act.key, act.name ?? "", act.step ?? "", act.ask?.ask ?? "", act.costly ?? "",
        act.token ?? "", act.closes === true, act.in ?? "", there("open"), there("go"),
        typeof act.copy, held.join(" ")];
}

// The word a notice's row says its keys are alike by (Pacing.js's
// weighedAt), from the `row` its daemon served and the notice it `held`:
// the foot names a row's keys from its acts and from whether it's unread,
// follows to a program, asks to be sure, is gone, has a drawer, holds its
// acts alone and, in `history`, whose For You it's in, never from what
// it said. Two alike in those weigh the same, so the foot weighs one:
// each of Joel's 1,063 unread weighed as he stepped into Desktop took 66
// of the step's 135 ms (2026-12-06). Each shape met is numbered, so a
// row holds a short word, and said as JSON, so no words of a sender's
// can make one shape read as another.
function alike(row, held, history) {
    const says = [held.read !== true, typeof held.entry === "string" && held.entry !== "",
        row.sure === true, row.gone === true, !!row.drawer, row.actsOnly === true,
        history ? `${row.forYou?.kind} ${row.forYou?.source}` : ""];
    const said = JSON.stringify(says.concat((row.acts ?? []).map(actShape)));
    if (said in SHAPES) {
        return SHAPES[said];
    }
    if (said.length > LONGEST_SHAPE || shapes >= MOST_SHAPES) {
        return "";
    }
    shapes += 1;
    SHAPES[said] = `notice:${shapes}`;
    return SHAPES[said];
}

// Each row's copy with nothing typed, as `lined` makes one, `kept` by its
// key while its row is the same, so a place listed again hands back the
// rows it held: each listing of Desktop copied every unread notice anew,
// so the launcher laid and weighed all 668 of the lab's again at each
// step into it and each time one was read (2026-12-06). A copy not yet
// held is kept only while `keeping`, so a listing made while the
// launcher is shut, which nothing shows, holds no row that then goes.
function linedOnce(kept, rows, holds, keeping) {
    return rows.map((row) => {
        if (kept[row.key]?.row === row) {
            return kept[row.key].copy;
        }
        const copy = lined([row], [], holds)[0];
        if (keeping) {
            kept[row.key] = { row, copy };
        }
        return copy;
    });
}
