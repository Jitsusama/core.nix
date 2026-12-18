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

// How many of the thread's long holds are said in a minute, each a line
// of its own, and that minute: a shell held again and again, as one
// whose walk's every drawing ran long, would else fill the journal. The
// rest are counted, and said with the next hold that is.
const HOLDS_SAID = 6;
const HOLDS_MINUTE = 60_000;

// What is kept from one long hold of the thread to the next
// (heldCounted): when the minute being counted began, how many holds
// were said in it, how many went unsaid since the last said and the
// longest of those, and where the collector and the heap stood as the
// last said ended.
function heldNone() {
    return { from: 0, said: 0, unsaid: 0, longest: 0, last: null };
}

// A turn of the shell's loop held its thread long (KeyTimes.heldLong):
// `turn` is `[began, ended]`, and `heap` where the collector and the
// heap stand as it's heard, `{ collected, made }` (Heap.collected, and
// Heap.standing's madeInAll). Gives what to keep, whether this hold is
// said, and for one that is, what came since the hold said before it,
// `{ ago, collected, made }` or null for the first, with how many held
// it unsaid meanwhile and the longest of them.
function heldCounted(kept, turn, heap) {
    const [began, ended] = turn;
    const within = kept.said > 0 && ended - kept.from < HOLDS_MINUTE;
    const told = within ? kept.said : 0;
    if (told >= HOLDS_SAID) {
        const longest = Math.max(kept.longest, ended - began);
        return { kept: { from: kept.from, said: told, unsaid: kept.unsaid + 1, longest,
            last: kept.last }, says: false, since: null, unsaid: 0, longest: 0 };
    }
    // From the end of the hold said before it to this one's own end, so
    // of two holds back to back it is what the second's time went to.
    const since = kept.last === null ? null : { ago: began - kept.last.ended,
        collected: heap.collected - kept.last.collected, made: heap.made - kept.last.made };
    const last = { ended, collected: heap.collected, made: heap.made };
    return { kept: { from: within ? kept.from : ended, said: told + 1, unsaid: 0, longest: 0,
        last }, says: true, since, unsaid: kept.unsaid, longest: kept.longest };
}

// The line of a long hold that is said: how long the thread was held
// and until when on the wall's clock (`clock`), whether the launcher was
// shown, what ran in it by name (`into`, Pacing.stallSpent of what ran
// of late), and what heldCounted gave of the time since the hold said
// before it. A shut shell said nothing of its own thread: Joel's stood
// held 9 s and then 32 s after he switched windows on 18 Dec 2026, four
// fifths of it the collector's, and its journal held no line of either.
function heldSaid(hold) {
    const [began, ended] = hold.turn;
    const since = hold.since === null ? ""
        : `; since the hold said before it, ${Math.round(hold.since.ago / 1000)} s earlier,`
            + ` the collector ran ${Math.round(hold.since.collected)} ms and`
            + ` ${Math.round(hold.since.made)} MB were made`;
    const more = hold.unsaid > 0
        ? `; ${hold.unsaid} more held it unsaid meanwhile, the longest`
            + ` ${Math.round(hold.longest)} ms` : "";
    return `launcher: the shell's thread was held ${Math.round(ended - began)} ms until`
        + ` ${hold.clock}, the launcher ${hold.shown ? "open" : "shut"}, running`
        + ` ${hold.into === "" ? "nothing named" : hold.into}${since}${more}`;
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

// A frame's drawing said apart by its own times (frame-presentation.patch's
// timesOf), for what was told when the frame began (`begun`) and when its
// swap was heard (`shown`): from the frame's start to the end of its sync;
// then its render and swap; then how long the GUI thread took to hear the
// swap, which the frame never waited on. None where the frame had no sync
// or wasn't the one it was numbered, as a part under nothing shows. A swap
// not kept yet was heard as it swapped: where the GUI thread renders, the
// shell's handler hears the swap before its time is kept. So was one kept
// later than it was heard, where what waited on the frame is told of it a
// turn later (`carried`), once the turn that heard it had no room
// (Thrown.carriedWithin): read then, the time kept since made the hearing
// come before the swap, and a check's opening on a loaded machine said no
// drawing apart (2026-12-15). Read in the hearing's own turn, a swap kept
// later is another frame's, since a render thread keeps its own before it
// is heard, and says none; a carried read can't tell the two apart, and
// says a split for it.
function frameSplit(times, begun, shown, carried) {
    const late = times.swapped > shown;
    if (!times.rendered || !times.synchronized || (late && carried !== true)) {
        return null;
    }
    const swapped = times.swapped > 0 && !late ? times.swapped : shown;
    const syncing = Math.round(times.synchronized - begun);
    const rendering = Math.round(swapped - times.synchronized);
    return syncing >= 0 && rendering >= 0
        ? { syncing, rendering, heard: Math.round(shown - swapped) } : null;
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
