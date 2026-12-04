// An opening's felt record (Pacing.js's feltBegun and feltTicked) watched
// on past the moment it became usable, so a stall that comes later is
// still seen. The record stops at the first `calmFor` ms with no late
// tick, and an opening whose first tenth of a second was calm said its
// longest stall then, whatever the thread ran after: 16 of Joel's 54
// openings from 3 to 4 Dec 2026 stalled 60 to 219 ms, 116 ms or more
// after the ask, and each was seen only because its start wasn't calm,
// its fill and its wake still running, so nothing says how many of the
// other 38 stalled unseen. Watched, it's `{ first, late, from, done }`:
// `first` the record as it was, kept once usable; `late` one begun then,
// which only counts stalls; `from` when it began; and `done` once
// `pace.watchFor` ms have passed since and the thread has been calm
// `pace.calmFor`, or `pace.watchMost` have, calm or not, so a thread that
// never calms doesn't hold the record open. A pace with no `watchFor` is
// done as it's usable, as before. Once usable, what Joel does is his own:
// a key, a click or the card's closing, read with the tick's clocks as
// `acted`, ends the watch before
// that tick is counted, since a letter's search or a pick's closing holds
// the thread as a stall of the opening's would, and each has a line of
// its own that times it.
.pragma library
.import "Pacing.js" as Pacing

function begun(now, clocks = {}) {
    return { first: Pacing.feltBegun(now, clocks), late: null, from: now, done: false };
}

function ticked(felt, now, pace, clocks = {}) {
    if (felt.done) {
        return felt;
    }
    const first = Pacing.feltTicked(felt.first, now, pace, clocks);
    if (first.usable < 0) {
        return { first, late: null, from: felt.from, done: false };
    }
    if (clocks.acted === true) {
        return { first, late: felt.late, from: felt.from, done: true };
    }
    // Calm since the first was, so a watch already past is done at once,
    // and never usable itself, so it counts stalls for as long as it's
    // ticked. It begins at the clocks the first last read where this tick
    // gave none, so a stall's share is what passed in it, not their whole.
    const late = felt.late === null
        ? Object.assign(Pacing.feltBegun(now, { collected: clocks.collected ?? first.collected,
            thread: clocks.thread ?? first.thread }), { calm: first.calm })
        : Pacing.feltTicked(felt.late, now,
            { every: pace.every, within: pace.within, calmFor: Infinity }, clocks);
    const watched = now - felt.from;
    const done = watched >= (pace.watchMost ?? Infinity)
        || (watched >= (pace.watchFor ?? 0) && now - late.calm >= pace.calmFor);
    return { first, late, from: felt.from, done };
}

// The record to say: the first's, with the longest stall of the whole
// watch, what the collector and the thread did in it, and when it began.
function told(felt) {
    const late = felt.late;
    if (late === null || late.stall <= felt.first.stall) {
        return felt.first;
    }
    return Object.assign({}, felt.first, { stall: late.stall, stallAt: late.stallAt,
        stallCollected: late.stallCollected, stallThread: late.stallThread });
}
