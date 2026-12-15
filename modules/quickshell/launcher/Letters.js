// The letters on the cat's ledge as one pile Super+N goes through, a thing
// at a time (Joel, 2026-12-14: "i love the ability for me to actually go
// through that backlog going one at a time. i think Super+n might be better
// than Super+o for that"): which thing opens next and why, where he is in
// the pile, and what an opened one says of itself. An opened letter is the
// launcher's card holding one thing, called a card where it was drawn for
// him; here it's a letter, since a card is the frame every surface is drawn
// in (Card.qml). What it wants of him sets its kind, never where it came
// from: his answer, an act only he can do, or only to be read. Which thing
// is which is said by what For You and the margin's pieces hold
// (launcher/LetterPile.qml's things), each a plain `{ is, from, asks, does,
// since }`, so tests/letters.qml holds every rule here in Qt's own engine.
.pragma library
.import "Order.js" as Order

// The kinds in the order they open: somebody waiting on his word leads,
// then what only he can do, then what is only to read (E6N55C's ruling,
// 2026-12-15, from Joel's "i really only care to step through the
// important stuff", 2026-12-14).
const KINDS = ["answer", "do", "read"];

// Where each thing comes from that can say all six parts today, and so
// opens as a letter: what a session asks, a thing to do it left him, a
// meeting and the machine's own pieces. Anything else opens where it came
// from, as Super+N's rows did before (E6N55C, 2026-12-15): Slack's and
// mail's daemons don't hand over the lines around a message yet.
const OPENED = ["session", "todo", "meeting", "machine"];

// The blanks a line of an ask ends on, and a gap of more than one empty
// line, which taking the ask's own line out of the whole leaves behind.
const LINE_END = /\s+$/u;
const GAPS = /\n{3,}/gu;

// The six parts every opened letter says, in the order they're read: what
// triggered it, what it is, what led to it, what it holds up, what ends it
// and a way in (Joel, 2026-12-14: "it is also super important if I am
// given a choice dialog that I have the context needed to handle it in
// that dialog. ... i also don't have in my head the context the agent has
// been working through. or whatever triggered the notice").
const PARTS = ["triggered", "is", "led", "holds", "ends", "way"];

// What a thing wants of him: his answer where somebody waits on his word
// (`asks`), an act where only he can do it (`does`), and otherwise only to
// be read.
function kindOf(thing) {
    if (thing?.asks === true) {
        return "answer";
    }
    return thing?.does === true ? "do" : "read";
}

// The menu of For You a kind is filed in, which its path names: what
// needs him, or what is important.
function filedIn(kind) {
    return kind === "read" ? "important" : "needs";
}

// Whether a thing opens as a letter of its own, by where it comes from.
function opened(thing) {
    return OPENED.includes(String(thing?.from ?? ""));
}

// A time as milliseconds, from a number or an ISO time, or null.
function when(at) {
    if (typeof at === "number") {
        return Number.isFinite(at) ? at : null;
    }
    const read = typeof at === "string" && at !== "" ? Date.parse(at) : Number.NaN;
    return Number.isNaN(read) ? null : read;
}

// The pile: `things` each with its `kind`, in the order they open, a
// thing named twice kept once. His answers first, then what only he can
// do, then what is only to read; within a kind what people wait on him
// for leads the machine's own, as a meeting begun leads a battery about
// to go (E6N55C, 2026-12-15: "people wait on him there"), then the one
// that has waited longest, one saying no time after every one that does,
// and those alike in the order they came.
function pile(things) {
    const named = {};
    const once = (things ?? []).filter(thing => {
        const name = String(thing?.is ?? "");
        const fresh = name !== "" && named[name] !== true;
        named[name] = true;
        return fresh;
    }).map(thing => Object.assign({}, thing,
        { kind: kindOf(thing), since: when(thing.since) }));
    const machines = thing => (thing.from === "machine" ? 1 : 0);
    return Order.sorted(once, Order.then(
        (one, other) => KINDS.indexOf(one.kind) - KINDS.indexOf(other.kind),
        (one, other) => machines(one) - machines(other),
        Order.smaller(thing => thing.since)));
}

// The names of the pile as it's held while the launcher is open: those it
// held (`was`) that still stand, in the order they stood, and each
// newcomer of `now` at the end, so no letter is reordered under him
// (E6N55C's ruling, 2026-12-15: the count holds still while the launcher
// is open, and a newcomer joins at the end). One that left, answered,
// done or put off, is counted no more, so the one after an answer of
// "1 of 3" is "1 of 2" (the same day: "once his answer is sent that
// letter is gone"). It's asked only as a letter opens, so the count
// never moves on the letter he reads.
function held(was, now) {
    const stands = (now ?? []).map(String);
    const kept = (was ?? []).map(String).filter(name => stands.includes(name));
    return kept.concat(stands.filter(name => !kept.includes(name)));
}

// Where a letter is in the pile held, `{ at, of }`, counted from one, or
// null for one it doesn't hold.
function placed(names, name) {
    const at = names.indexOf(String(name));
    return at < 0 ? null : { at: at + 1, of: names.length };
}

// The name of the letter that opens once `from` is done with: the first
// still `standing` after it in the pile held, a newcomer counting as
// after all it held, else the first standing before it, so one stepped
// past is come back to, else "". With no `from` it's the first standing,
// as Super+N opens.
function nextOf(names, standing, from) {
    const stands = name => standing.includes(name);
    const all = names.concat(standing.filter(name => !names.includes(name)));
    const at = all.indexOf(String(from ?? ""));
    return all.slice(at + 1).find(stands) ?? all.slice(0, Math.max(at, 0)).find(stands) ?? "";
}

// The name of the letter beside `from`, the next still standing (`by` 1)
// or the one before (-1), as ]b and [b step, or "" at either end: a step
// leaves the letter lying and never wraps, so the pile has an end he can
// find.
function besideOf(names, standing, step) {
    const at = names.indexOf(String(step.from));
    if (at < 0) {
        return "";
    }
    const side = step.by < 0 ? names.slice(0, at).reverse() : names.slice(at + 1);
    return side.find(name => standing.includes(name)) ?? "";
}

// Which of a letter's `rows` is its way in, where Return on what it is
// goes: its session for what a session asks, where a thing to do is done
// or else its session, a meeting's first act, which joins its call or
// opens it, and for the machine's own the act that goes into a place of
// the launcher's. Never an answer, nor an act that changes how things
// stand, since Super+N then Return was a habit before a letter opened and
// must send nothing unread (E6N55C, 2026-12-15, from Joel's "it is quite
// dangerous how in insert mode i can type in a name of a wifi network and
// then hitting enter disconnects from it", 2026-11-04); null with none.
function wayOf(from, rows) {
    const keyed = id => rows.find(row => String(row.key ?? "")
        .startsWith(`verb:on:waiting:${id}:`)) ?? null;
    if (from === "session") {
        return keyed("go");
    }
    if (from === "todo") {
        return keyed("go") ?? keyed("deal");
    }
    if (from === "meeting") {
        return rows[0] ?? null;
    }
    return rows.find(row => String(row.into ?? "") !== "") ?? null;
}

// What led to an ask, out of its `whole` question: everything it says but
// its own `line`, which the letter already says as what it is; "" where
// the whole says no more than the line, so the letter says its session
// left it out.
function ledBy(line, whole) {
    const asked = String(line ?? "").trim();
    const all = String(whole ?? "").trim();
    if (all === "" || all === asked) {
        return "";
    }
    const at = asked === "" ? -1 : all.indexOf(asked);
    const rest = at < 0 ? all : `${all.slice(0, at)}\n${all.slice(at + asked.length)}`;
    return rest.split("\n").map(each => each.replace(LINE_END, ""))
        .join("\n").replace(GAPS, "\n\n").trim();
}

// A phrase of the vocabulary's, its blanks filled, each as it stands.
function filled(words, blanks) {
    let said = String(words ?? "");
    for (const key of Object.keys(blanks)) {
        said = said.replace(`{${key}}`, () => String(blanks[key]));
    }
    return said;
}

// A chord as the launcher draws one (Launcher.qml's chordText), from its
// keys as Shortcuts holds them: "Super+N".
function chordSaid(keys) {
    return (keys ?? []).map((key, at) => (at === 0 ? key.text
        : `${key.after === true ? " " : "+"}${key.text}`)).join("");
}

// Where he is in the pile, in words, "1 of 4", and while a letter stands
// after it the key that opens that one, "1 of 4 \u00b7 Super+N next": going
// through them is one press he can see, where ]b is one he'd have to know
// (E6N55C, 2026-12-15: "the way to the next one is nowhere on the
// screen"). `more` is that chord as it's drawn, or "" with none after.
function countSaid(place, said, more) {
    if (place === null) {
        return "";
    }
    const count = filled(said.count, place);
    return String(more ?? "") === "" ? count : filled(said.next, { count, chord: more });
}

// A time with how long ago it was, as a drawer's fact says since when:
// "22:32 \u00b7 12 min ago". `clock` and `ago` say each as the launcher does.
function sinceSaid(at, clock, ago) {
    return `${clock(at)} \u00b7 ${ago(at)}`;
}

// A letter's drawer's small line: which kind it is and what triggered it,
// "yours to do \u00b7 from Battery"; the kind alone where its line already
// names that, as a meeting's "Design Review now" does, so nothing is said
// twice.
function fromSaid(letter, kind, said) {
    const from = String(letter.triggered ?? "");
    return from === "" || String(letter.is ?? "").includes(from) ? kind
        : filled(said.from, { from, kind });
}

// A letter's drawer's facts, each under its name: what it holds up and
// since when it has waited, or for what began, as a meeting, who it's
// with and when it began. `since` is that time said, "" with none; a
// part it doesn't have is no fact.
function factsSaid(letter, names, since) {
    const began = letter.began === true;
    const who = String(letter.holds ?? "");
    return (who === "" ? [] : [{ label: began ? names.by : names.holds, value: who }])
        .concat(since === "" ? [] : [{ label: began ? names.began : names.since, value: since }]);
}

// What a letter says after its line, the one thing that tells him how it
// stands: what he's to do, where it says (`does`), as a battery's "plug in
// to keep going"; for what began (`began`), as a meeting, when and who is
// in it, "began 2 min ago \u00b7 Ada Lovelace and 2 others"; and else what
// it holds up and since when, "holds up Receipts Filed by Trip \u00b7 12 min
// ago". A part it doesn't have isn't said, never as "nobody" or by naming
// the thing again (E6N55C, 2026-12-15: "no part says a thing twice or
// says nothing"). `ago` says a time as the launcher does (Ago.js's ago).
function holdsSaid(letter, said, ago) {
    if (String(letter.does ?? "") !== "") {
        return String(letter.does);
    }
    const waits = String(letter.holds ?? "");
    const since = when(letter.since);
    const aged = since === null ? "" : ago(since);
    const parts = letter.began === true
        ? [aged === "" ? "" : filled(said.began, { ago: aged }), waits]
        : [waits === "" ? "" : filled(said.holds, { name: waits }), aged];
    return parts.filter(part => part !== "").join(" \u00b7 ");
}

// Which of the six parts a letter leaves out, by name, in the order
// they're read: one it says as nothing, or as no end at all. A session's
// ask that doesn't say what led to it still opens, and says so (leftSaid),
// until the tool it asks through refuses one (E6N55C, 2026-12-15).
function leftOut(letter) {
    const says = part => (Array.isArray(letter?.[part]) ? letter[part].length > 0
        : String(letter?.[part] ?? "").trim() !== "");
    return PARTS.filter(part => !says(part));
}

// What a letter says in place of what led to it, where its source left
// that out: plainly, whose it was to say (Joel, 2026-12-11: "the iteeem
// tells me nothing about what they are wanting to let me know").
function leftSaid(letter, said) {
    return leftOut(letter).includes("led") ? filled(said.ledLeftOut,
        { name: String(letter.triggered ?? "") }) : "";
}
