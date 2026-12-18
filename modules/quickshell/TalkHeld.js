// Who has a line of Super+S's now, read one way by its list (TalkLine.js's past) and its
// thread (TalkThread.js's followed), which once each kept a rule of its own and named
// different holders for the same events (council 000005 over #8517).
// tests/talk-thread.qml holds it to its cases in Qt's own engine.
.pragma library

// The events after which someone named has the line: its routing, its taking up, and his
// reply, which the void sends on to whoever has it and writes under their name (8GYNJ6
// [0543317b]).
const HOLDING = ["routed", "taken", "replied"];
// The events after which nobody named has it: let go, taken back, answered, landed, and
// the end of the only cells begun for it (`ended`, as the list reads a gone cell's
// beginning; TalkThread.js's listedOf).
const ENDING = ["let-go", "undone", "answered", "landed", "ended"];

// A line's own events among all the void wrote, in the order written: `events` as the
// list reads them (TalkLine.js's eventsOf, TalkThread.js's listedOf), sorted by line once
// for each such list however many lines are asked of it, and again where the list has
// grown. The node tells the void's file whole each time the void writes a line, and
// asked a line at a time through every event, the lines he ever said each went through
// them all, twice over: 50 ms of one turn over 565 events, a chord heard 51 ms late
// behind it (Joel's journal, 2026-12-18), and four times that over twice the events.
// What it gives is the list's own, so a caller reads it and changes nothing of it. The
// last two lists asked of are kept sorted, the events as written and as listed, which
// the line asks of in turn; held by the lists themselves, since Qt's engine fell over
// keeping them in a WeakMap.
const SORTED = [];
function ownOf(events, key) {
    if (!Array.isArray(events)) {
        return [];
    }
    let sorted = SORTED.find(one => one.events === events && one.count === events.length);
    if (sorted === undefined) {
        sorted = { events, count: events.length, by: new Map() };
        for (const event of events) {
            const own = sorted.by.get(event.line);
            if (own === undefined) {
                sorted.by.set(event.line, [event]);
            } else {
                own.push(event);
            }
        }
        SORTED.unshift(sorted);
        SORTED.length = Math.min(SORTED.length, 2);
    }
    return sorted.by.get(key) ?? [];
}

// Where among a line's events in the order written whoever has it now was named: its last
// routing, taking up or reply with nothing ending it since; -1 for none.
function heldSince(own) {
    return own.reduce((since, event, index) => {
        if (ENDING.includes(event.event)) {
            return -1;
        }
        return HOLDING.includes(event.event) ? index : since;
    }, -1);
}

// Which of a line's events has it now: whichever came last of whoever was named
// (heldSince) and the cell begun for it at `cell`, -1 for none; -1 where neither. A cell
// begun is the line's work past a let-go or a taking back, which end only who was named,
// and gives way to anyone named after it, his reply's owner too. The file's order is the
// only one there is: a cell written after his reply has the line, though the void once
// wrote some beginnings late (8GYNJ6 [ccf26d10]).
function hasIt(own, cell) {
    return Math.max(heldSince(own), cell);
}

// Who the void's events name, mid-sentence: it writes "Your orchestrator", lower-cased here.
const YOUR = /^Your /u;
function midSentence(who) {
    return String(who ?? "").replace(YOUR, "your ");
}

// Who an event says has a line, mid-sentence: whoever the void named, and where the
// program wrote it (TalkVoid.js), the cell by its address and then what it's for, so he
// reads which cell has his line and not only a name for it (Joel, 2026-12-09, five times
// in one evening: "give me the cell id"). A cell the program began is its `cell`, and one
// it sent the line to its `owner`.
function holder(event) {
    const cell = event.event === "spawned" ? event.cell : event.owner;
    const address = event.by === "line" ? String(cell ?? "") : "";
    return [address, midSentence(event.who)].filter(part => part !== "").join(", ");
}

// The words a line is said in where its last event ends it (TalkLine.js's ended): undone,
// let go, or its only cell gone; and where the program found no cell for it, that none
// has it yet, or why the cell it was starting for it never began.
const ENDED = { undone: "taken", "let-go": "letGo", ended: "gone", unheld: "unheld",
    unstarted: "unstarted" };
