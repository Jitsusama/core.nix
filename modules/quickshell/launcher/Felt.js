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
// `pace.calmFor`. A pace with no `watchFor` is done as it's usable, as
// before.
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
    // Calm since the first was, so a watch already past is done at once,
    // and never usable itself, so it counts stalls for as long as it's
    // ticked.
    const late = felt.late === null
        ? Object.assign(Pacing.feltBegun(now, clocks), { calm: first.calm })
        : Pacing.feltTicked(felt.late, now,
            { every: pace.every, within: pace.within, calmFor: Infinity }, clocks);
    const done = now - felt.from >= (pace.watchFor ?? 0) && now - late.calm >= pace.calmFor;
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
