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
