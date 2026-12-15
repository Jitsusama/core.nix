.pragma library

// What the shell's thread did over a span of the launcher's work, from its
// clocks, `{ ran, waited }` (KeyTimes.ran and waited), read at either end:
// what it ran, what it waited for a CPU behind the machine's other work,
// and the rest, what it slept: blocked on the render thread, the disk or a
// page, or idle in its event loop, as a key held for its answers is for
// up to its bound (Launcher.qml's answersWaitedFor), so a held key's
// sleep past that is the blocking alone. What it ran of a held key's
// searching includes the other work it did while the key waited.
// An opening's longest stall is said so (Pacing.feltTicked), and a slow
// key's searching: Joel's "\u2193" in Agents took 121 ms searching, mid key
// repeat with every move around it under 6, and his "ca" waited 62 ms
// behind the shell's other work, neither saying which of the three it was
// (2026-11-16).
// Beside them, `faulted`, its major page faults (KeyTimes.faulted), each
// a page read back in from swap or a file, though one may read several
// around it, so a sleep says how often it waited on its own memory: Joel's
// "s" slept 448 ms of 566 searching, in work that never waits on its
// event loop, with memory short (2026-11-21). A count isn't a time: one
// read from zswap's compressed pool (modules/memory) costs microseconds,
// one from the disk milliseconds. Nor does none clear memory: a thread
// reclaiming pages to allocate, or waiting on a page another thread is
// reading in, takes no major fault of its own.

// The thread's clocks across a span, from `from` to `to`; null where
// either end wasn't read, or its wait read 0, as KeyTimes.waited gives a
// failed read and one taken from it would be the thread's whole life's,
// or the clocks went back, which the thread's own never do. Its faults go
// with them, though getrusage may still have answered: a key's line then
// says neither, rather than a count beside clocks it couldn't read.
function spent(from, to) {
    if (!from || !to || !(from.waited > 0) || !(to.waited > 0) || to.ran < from.ran
        || to.waited < from.waited) {
        return null;
    }
    return { ran: to.ran - from.ran, waited: to.waited - from.waited, faulted: faults(from, to) };
}

// What the shell's thread and the collector spent of an opening's working,
// from the clocks read at its ask to those read as its working was done
// (Launcher.qml's feltClocks): `thread` as `spent` gives it, and
// `collecting`, the collector's milliseconds, never below none. An
// opening whose working wasn't done, or whose ask wasn't read, says
// neither, rather than a span that began with another opening's ask.
function workingSpent(asked, worked) {
    if (!asked || !worked) {
        return { thread: null, collecting: 0 };
    }
    return { thread: spent(asked.thread, worked.thread),
        collecting: Math.max(0, (worked.collected ?? 0) - (asked.collected ?? 0)) };
}

// The major page faults across a span, or undefined where either end
// wasn't read, as KeyTimes.faulted gives -1, or the count went back.
function faults(from, to) {
    if (!(from?.faulted >= 0) || !(to?.faulted >= from.faulted)) {
        return undefined;
    }
    return to.faulted - from.faulted;
}

// What the thread did in `all` ms of `of` (the stall, its searching), and
// its major page faults, said last on its line where they were read; or
// nothing when the span was under a millisecond or its clocks weren't
// read.
function said(all, inSpan, of) {
    const whole = Math.round(all);
    if (whole < 1 || !inSpan) {
        return "";
    }
    const ran = Math.round(inSpan.ran);
    const waited = Math.round(inSpan.waited);
    const paged = pageFaults(inSpan.faulted);
    return `; its thread ran ${ran} ms of ${of}, waited ${waited} for a CPU and slept`
        + ` ${Math.max(0, whole - ran - waited)}${paged}`;
}

// How many of a stall's turns are said, each by how long it held the
// thread: the line stays one a journal shows whole.
const TURNS_SAID = 8;

// A name's own mark that ends a part of the line, taken out of what ran
// in a turn: the words after it close the line, where its readers find
// what the watch knew by the last part that opens as one of its own
// (modules/call-under-load's known).
const PART_ENDS = /;/gu;

// What is said of turns the plugin no longer keeps: its ring holds the
// last 256, so a line written long after its stall, or on a thread that
// turned often since, may read a stall whose turns were written over,
// which would else read as none having held it, or as fewer.
function unkept(since, from, to) {
    if (since <= from) {
        return "";
    }
    return since >= to ? "; its loop's turns no longer kept"
        : `; its loop's turns kept only from ${Math.round(since - from)} ms into it`;
}

// What the shell's loop did across a stall, from `from` to `to`, by the
// turns that held its thread (`loop.turns`, KeyTimes.heldTurns: each
// `[began, ended]`, those of 2 ms or more; `loop.since`, when the oldest
// still kept began, KeyTimes.turnsKeptSince): how many, how long each held it inside
// the stall, in the order they ran, and what ran in the longest where
// there were several (`ranIn`, what Pacing.stallSpent says of a span). A
// stall is the gap between two ticks of a timer, which one long turn makes
// and so do several short ones the tick was starved behind, Qt's loop
// running what was posted, then every ready socket, then its timers, in
// one turn: Joel's openings of 10 Dec 2026 stalled 34 ms a tick after
// their sources were woken, the thread running through all of it, and the
// gap alone couldn't tell one hold from many. Nothing where no turn of
// half a millisecond was kept in it, but that its turns are no longer
// kept where they aren't.
function turned(loop, from, to, ranIn) {
    const lost = unkept(loop?.since ?? 0, from, to);
    const held = (loop?.turns ?? [])
        .map(([began, ended]) => [Math.max(began, from), Math.min(ended, to)])
        .filter(([began, ended]) => Math.round(ended - began) >= 1);
    if (held.length === 0) {
        return lost;
    }
    const lasted = held.map(([began, ended]) => Math.round(ended - began));
    const more = lasted.length - TURNS_SAID;
    const each = `${lasted.slice(0, TURNS_SAID).join(", ")} ms`
        + (more > 0 ? ` and ${more} more` : "");
    const longest = held.reduce((most, one) => one[1] - one[0] > most[1] - most[0] ? one : most);
    const ran = held.length > 1 ? ranIn(longest[0], longest[1]).replace(PART_ENDS, ",") : "";
    return `; its loop held it in ${held.length} turn${held.length === 1 ? "" : "s"} of ${each}`
        + (ran === "" ? "" : `, the longest running ${ran}`) + lost;
}

// A span's major page faults as its line ends: none said as none, so it
// reads apart from a count that couldn't be read, which says nothing.
function pageFaults(faulted) {
    if (faulted === undefined) {
        return "";
    }
    if (faulted === 0) {
        return ", with no major page faults";
    }
    return `, with ${faulted} major page fault${faulted === 1 ? "" : "s"}`;
}

// What drawing a frame was, by the render thread's times of it where
// they were read (Launcher.qml's frameSplit): its polish and sync, its
// render and swap, and the GUI thread hearing the swap late, which the
// three add up to. The last is said as the swap heard, never the key,
// since a key's presented line says "before the shell heard it" of the
// key, and Joel's "wi", 64 ms here, was read as a key heard late
// (2026-11-12). A key's line and an opening's say it alike: his opening
// at 10:28 spent 121 ms drawing its frame, which nothing then told
// apart (2026-11-26).
function drawingApart(split) {
    if (split?.syncing === undefined) {
        return "";
    }
    return ` (${split.syncing} syncing, ${split.rendering} rendering,`
        + ` ${split.heard} before the shell heard it swapped)`;
}

// Whether an opening's drawing is the frame it's told of as it's sized,
// so that frame's split adds up to it: none of its frames swapped before
// (`firstDrawn` under 0), and its drawing begun as that frame began. A
// kept opening a key fills while its first frame draws is sized a frame
// later, its drawing timed from the first, so the later frame's split
// would leave a frame out of the parts; it's said whole instead.
function drawingIsFrame(firstDrawn, begun, frameBegun) {
    return firstDrawn < 0 && begun === frameBegun;
}

// How many swaps a wait is held through for its own frame's before it runs
// with the frame it was told, so nothing that waits on a frame waits on
// one whose times are never said.
const SWAPS_HELD = 2;

// How many frames past the one a wait was told its own is looked for.
const FRAMES_ON = 3;

// Which frame a wait was drawn in, as a swap is heard, or -1 where that
// frame isn't rendered yet, so the swap heard is an earlier frame's. A
// wait is told its frame's number as the frame begins on the GUI thread,
// one past those the render thread has begun, and hears a swap queued. The
// render thread may still be drawing the frame before: its swap is then
// heard after this frame began, and where it hadn't begun to render it
// takes this frame's number too. An opening was so told of the swap of a
// frame it wasn't in, its line timed to that frame and saying no drawing
// apart: "18 ms to its frame ... 1 waiting for a frame and 2 drawing it,"
// on a gate's machine with over half its tasks waiting for a processor
// (2026-12-15). A frame's own times tell them apart, since the GUI thread
// is held through each sync: the wait's frame is the first, from the one
// it was told, whose sync began once the wait's frame had (`begun`). One
// rendered with no sync, as a frame only exposed again is, is none's. A
// frame rendered counts whether or not its swap is kept yet, since where
// the GUI thread renders this may be asked before the swap is.
function frameDrawn(wait, timesOf) {
    if (wait.passed >= SWAPS_HELD) {
        return wait.frame;
    }
    for (let frame = wait.frame; frame <= wait.frame + FRAMES_ON; frame++) {
        const times = timesOf(frame);
        if (!(times.rendered > 0)) {
            return -1;
        }
        if (times.synchronizing >= wait.begun) {
            return frame;
        }
    }
    return -1;
}

// What waits on a frame as a swap is heard, in the order it waited: `due`,
// each with the frame it was drawn in, and `held`, each for a later swap,
// counted one more it was held through (frameDrawn).
function swapHeard(waits, timesOf) {
    const due = [];
    const held = [];
    for (const wait of waits) {
        const frame = frameDrawn(wait, timesOf);
        if (frame < 0) {
            held.push(Object.assign({}, wait, { passed: wait.passed + 1 }));
        } else {
            due.push({ wait, frame });
        }
    }
    return { due, held };
}
