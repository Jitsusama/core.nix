.pragma library

// What an opening's line says of Qt's collector, from the counts
// Pacing.feltTicked keeps and Heap gives (modules/quickshell/heap).

// What the collector took of an opening, in its longest stall and in all,
// said after the stall's parts, or nothing when it took under half a
// millisecond, which rounds to none.
function collectorSaid(inStall, inAll) {
    const all = Math.round(inAll);
    if (all < 1) {
        return "";
    }
    return `; the collector ${Math.round(inStall)} ms of the stall, ${all} of the opening`;
}

// What the collector took of an opening's working, from its ask to its
// first frame's work done, said on its line beside what its thread did, or
// nothing when it took under half a millisecond: Joel's slow openings into Now
// asked 15 to 22 ms, and none said whether a collection was among it
// (2026-11-21).
function workingSaid(inWorking) {
    const working = Math.round(inWorking);
    return working < 1 ? "" : `; the collector ${working} ms of its working`;
}

// How much of the room has been made, and how much more starts a
// collection early where slots are kept free, as Heap.standing says them,
// said in brackets after where the collector starts, or nothing from a
// standing that doesn't say the room. The room is counted in what's made
// since it was left, and a miss collects only once that much is made and
// the chunks are past their limit, so the chunks against the limit alone
// don't say how near a collection is. A room of none is said as none
// asked, so it doesn't read as a heap with no room left in it.
function limitSaid(stood) {
    if (!stood || typeof stood.room !== "number" || Number.isNaN(stood.room)) {
        return "";
    }
    if (stood.room < 0) {
        return " (no room asked)";
    }
    const made = typeof stood.made === "number" && stood.made >= 0 ? Math.round(stood.made) : 0;
    const early = typeof stood.collectsEarlyIn === "number" && stood.collectsEarlyIn >= 0
        ? `, collecting early in ${Math.round(stood.collectsEarlyIn)} MB` : "";
    return ` (${made} of the ${Math.round(stood.room)} MB room made${early})`;
}

// Where the heap stood against the collector as the opening was asked, as
// Heap.standing says it, said after the collector's part when it took a
// millisecond or more of the longest stall, or nothing. It's read once
// the opening's room is left (Heap.leaveRoom), so it's the room each
// limit had as the opening began: outside, always the room or more; the
// chunks, what the last sweep left in use with the room and the slots
// kept free, and none of the room made yet, which limitSaid says. It
// isn't which limit the opening's own work went on to meet, nor what the
// time while shut left, and a collection begun after the ask isn't said
// under way. Collections ran inside 19 of 670 of Joel's openings' stalls,
// 57 to 136 ms each, and were most of the slowest, but which limit
// started them, the chunks', the strings' outside the heap, or one begun
// while the launcher was shut, went unsaid (2026-11-20).
function standingSaid(inStall, stood) {
    if (Math.round(inStall) < 1 || !stood || stood.chunks === undefined) {
        return "";
    }
    return `; at the ask, ${stoodSaid(stood, limitSaid(stood))}`;
}

// The chunks and what's held outside them against where the collector
// starts for each, with `limits` after the chunks', and whether a
// collection was under way between its slices, as a reading says them.
function stoodSaid(stood, limits) {
    const under = stood.collecting ? ", a collection under way" : "";
    return `chunks ${Math.round(stood.chunks)} of ${Math.round(stood.collectsAt)} MB${limits}`
        + ` and outside ${Math.round(stood.outside)} of`
        + ` ${Math.round(stood.collectsOutsideAt)} MB${under}`;
}

// The heap's readings an opening's ticks keep (Heap.standing at each): the
// last one read, which begins as the ask's, and the one read at the tick
// before its longest stall, none until a tick comes late.
function stoodBegun(asked) {
    return { last: asked ?? null, stall: null };
}

// Those readings after a tick that read `now`, which made the longest
// stall longer or didn't (`longer`): a longer stall began at the tick
// before, so the reading kept from then is the stall's.
function stoodTicked(kept, longer, now) {
    return { last: now, stall: longer ? kept.last : kept.stall };
}

// Where the heap stood as the longest stall began (stoodTicked's
// `stall`), said after the ask's reading when the collector took a
// millisecond or more of that stall, or nothing where it reads as the
// ask's does, the stall having begun there, or none was read. The ask's
// alone left a collection inside a late stall unexplained: one of Joel's
// openings stalled 196 ms a quarter second in, the collector 106 ms of it
// in one turn, with 32 MB of room in the chunks and outside them at its
// ask (2026-12-16). Read a tick before, it says how near each limit that
// turn began, how much of the room was made by then, and whether a
// collection was already under way, which a turn's misses step on to its
// end.
function beganSaid(inStall, stood, asked) {
    if (Math.round(inStall) < 1 || !stood || stood.chunks === undefined) {
        return "";
    }
    const said = stoodSaid(stood, limitSaid(stood));
    return asked && said === stoodSaid(asked, limitSaid(asked)) ? ""
        : `; as the stall began, ${said}`;
}

// How long an open launcher goes without a key, a click or the wheel, and
// how far its chunks grow past where the room was last left, before it
// collects while nobody's at it. Left to Qt, a long opening grows until
// the collector starts at the room's edge, wherever the next key is, and
// collections inside openings took 47 to 377 ms (Launcher.qml's
// openingRoom). The nested shell's walks through drawers never left 700 ms
// between keys, so a collection never comes between keys typed together;
// 45 drawers made 25 to 30 MB there, so 8 MB comes a few times in a long
// opening, not at every rest. Resting after every fifth drawer, in 20
// openings of 45 and one of 120, it came 72 times, 31 ms at the median and
// 91 at most, 703 to 796 ms after a key. In the 20 openings no key had the
// collector in it, against 6 keys and 107 ms without it, and the chunks
// before each closing's collection stayed at 50 MB, against 69 to 79
// (2026-11-28). A heap that keeps slots free starts a collection early,
// in whatever makes the megabyte that leaves too few (heap.h's keepFree),
// and an opening fills those slots before its chunks grow at all, so it
// collects too once that collection is as near as the chunks' growth
// would have been, between keys rather than in one. The room is left
// anew after it, so that comes no sooner than 24 MB made after the last.
const IDLE_QUIET_MS = 700;
const IDLE_GROWN_MB = 8;
const IDLE_EARLY_MB = 8;

// Since when an open launcher has been quiet, from when it last heard a
// key, a click or the wheel and when it was last shown with nothing
// opening or parting: the later of the two. The chord that opens it
// reaches niri, not the shell (modules/niri/binds.nix), as : in a viewer
// reaches the viewer, so by the last input alone an opening is as quiet as
// the shell has been since its last key, and one whose chunks grew 8 MB
// would collect within 100 ms of being shown, as the first key typed after
// the chord comes.
function idleQuietFrom(inputHeard, shown) {
    return Math.max(inputHeard, shown);
}

// Whether an open launcher should collect now, from the monotonic clock
// now, since when it's been quiet (idleQuietFrom), where its heap stands
// now, and its chunks where the room was last left, at the ask or the
// last such collection, all as Heap.standing and KeyTimes say them. Of
// the standing it reads the chunks and how much more may be made before
// the heap starts a collection early, under nothing or unsaid where none
// will.
function idleCollectionDue(now, quietFrom, stood, chunksFrom) {
    const earlyIn = stood.collectsEarlyIn;
    const early = typeof earlyIn === "number" && earlyIn >= 0 && earlyIn < IDLE_EARLY_MB;
    return now - quietFrom >= IDLE_QUIET_MS
        && (stood.chunks - chunksFrom >= IDLE_GROWN_MB || early);
}

// The journal's line for a collection while nobody's at it, from the
// cycle Launcher.qml's collectIdle keeps: the collector's milliseconds in
// it, over how many slices and the longest of them, which is what a key
// heard between them may wait for (Heap.slices), how long it ran from its
// start to its end, the chunks before and after, how long after the last
// input, or the launcher's showing if that came later, it came, and what
// finished it, when not its own slices.
function idleCollectedSaid(cycle) {
    return `launcher: collected idle in an opening in ${Math.round(cycle.total)} ms`
        + ` over ${cycle.slices} slices, the longest ${cycle.longest.toFixed(1)} ms,`
        + ` ${Math.round(cycle.end - cycle.began)} ms from its start to its end, chunks`
        + ` ${Math.round(cycle.before)} MB before it and ${Math.round(cycle.after)} after,`
        + ` ${Math.round(cycle.quiet)} ms after the last input or its showing`
        + (cycle.finishedBy ? `, finished by ${cycle.finishedBy}` : "");
}

// What the time a launcher sat shut cost, said as the next opening is
// asked: how long it was shut, the collector's milliseconds in that time,
// the chunks at the closing's collection against at the ask, and how much
// the heap made between them. A small room while shut lets Qt collect
// once that much is made, so whether that runs often, and whether the
// chunks still climb, is read here (#7587's council, 2026-11-29), and
// what's made says how much the shell's own work while shut asks of the
// collector: Joel's shell held 124 MB at one closing and 229 at one 71
// minutes on with nothing saying how much it had made (2026-12-18).
// Nothing before the first closing. `from` is the closing's reading and
// `now` the ask's: when, the collector's milliseconds since the shell
// began, the chunks, and all the heap has made.
function shutSaid(from, now) {
    if (from === null) {
        return "";
    }
    return `launcher: shut ${Math.round((now.at - from.at) / 60000)} min, the collector`
        + ` ${Math.round(now.collected - from.collected)} ms of it, chunks`
        + ` ${Math.round(from.chunks)} MB at the closing and ${Math.round(now.chunks)} at the`
        + ` ask, ${Math.round(now.made - from.made)} MB made`;
}

// How many milliseconds into the last idle collection a key was pressed,
// from its press as the compositor stamped it, or as the shell heard it
// where none was stamped, or -1 when it wasn't pressed while one ran: from
// its start to its end, or to now while it still runs (end -1). A key
// pressed while one ran collected in one go waited for all of it before
// it was heard, which the collector's share of the key, counted from its
// hearing, reads as none (#7457's council, 2026-11-28).
function idleInto(cycle, pressed) {
    const within = cycle !== null && pressed >= cycle.began
        && (cycle.end < 0 || pressed <= cycle.end);
    return within ? pressed - cycle.began : -1;
}

// What a key's line says of its press into an idle collection (idleInto),
// nothing when it wasn't.
function idleIntoSaid(into) {
    return into < 0 ? "" : `, pressed ${Math.round(into)} ms into an idle collection`;
}

// What the closing's line says of the opening's keys pressed into an idle
// collection, said even when none, so a closing with none says so.
function keysIntoIdleSaid(count) {
    return `; ${count} ${count === 1 ? "key" : "keys"} pressed into an idle collection`;
}
