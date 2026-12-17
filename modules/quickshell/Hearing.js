// When the daemon line being heard now was read, shared by every Daemon
// and the launcher, so a change a line makes can be timed from it to the
// frame niri presents with it (Y2YBTS, 2026-11-11: Joel's 50 ms bar holds
// for updates as for keys). Daemon.qml marks it from before it parses a
// line until every handler that line called has returned, a watch's whole
// answer aside, which tells no change but what was missed, so a provider
// telling its change from its handler is timed from the line, and one that
// tells it later finds no mark and isn't timed from a line it didn't come
// from, unless it carries its line there (within, carried). Each line is
// marked with the daemon it came from too, `by`, so a place made from
// many, as Now is, says whose lines its changes came from. A library, so
// one is shared by everything that imports it.
.pragma library

const hearing = { at: 0, by: "" };
// What a place's name may not say in the journal: anything but ASCII's
// printable characters, so none ends a line or hides one.
const NOT_PLAIN = /[^ -~]/gu;

// A line read at `at`, on KeyTimes' monotonic clock, the one a key and
// niri's presentation are timed on, so a change is timed from its line
// with no clock moved onto another, from the daemon named `by`; what was
// marked before it, put back once it's heard.
function begun(at, by) {
    const was = { at: hearing.at, by: hearing.by };
    hearing.at = at;
    hearing.by = at > 0 ? by ?? "" : "";
    return was;
}

function ended(was) {
    hearing.at = was.at;
    hearing.by = was.by;
}

// When the line being heard was read, or 0 while none is.
function heardAt() {
    return hearing.at;
}

// The daemon the line being heard came from, or "" while none is.
function heardBy() {
    return hearing.by;
}

// Runs `tell` as though the line read at `at` were being heard, so a change
// told later than its line, as an ask's answer or a tell put off to the
// turn's end, is timed from the line that set it going rather than left
// out (Y2YBTS, 2026-11-11). With no line, 0, what's heard now stands: an
// answer to an ask nothing heard set going is timed from its own line.
function within(at, tell, by) {
    const was = at > 0 ? begun(at, by) : begun(hearing.at, hearing.by);
    try {
        return tell();
    } finally {
        ended(was);
    }
}

// A tell put off and run once however many ask for it, as Qt.callLater runs
// one function once a turn and a Timer started once runs once: `tell` is
// what's run, given as `kept.tell`, the same function each time, so
// Qt.callLater still runs it once. It's timed from the earliest line it
// was put off from since it last ran, the change that waited longest.
function carried(tell) {
    const kept = { at: 0, by: "", tell: null };
    kept.tell = (...given) => {
        const from = kept.at;
        const by = kept.by;
        kept.at = 0;
        kept.by = "";
        return within(from, () => tell(...given), by);
    };
    return kept;
}

// Puts `kept`'s tell off from the line heard now, and gives what to run
// later: `Qt.callLater(Hearing.putOff(kept))`.
function putOff(kept) {
    if (kept.at === 0) {
        kept.at = hearing.at;
        kept.by = hearing.by;
    }
    return kept.tell;
}

// What hearing each line took of the shell's thread while an opening is
// felt, as spans `{ name, from, to }` on KeyTimes' clock, so the opening's
// longest stall says whose lines it was hearing (launcher/Pacing.js's
// stallSpent). In 16 of Joel's 54 openings from 3 to 4 Dec 2026 the
// thread ran 60 to 219 ms the journal couldn't name, 116 ms or more after
// the ask, and nothing timed a line: parsed and compared in Qt's engine, a
// megabyte of them costs about 35 and 75 ms. Noted only while the launcher
// listens, so a line heard otherwise reads no clock for it, and no more
// than `NOTED_MOST` an opening, so a daemon that floods can't grow it.
// `beside` is the lines a drawer waiting on its frame is noted (besideBegun),
// kept apart, so neither listener takes or drops the other's.
const noting = { on: false, spans: [], beside: null };
const NOTED_MOST = 512;

// The daemons' lines' share of the shell's thread while an opening is
// felt, all daemons' together and the opening's own work with them (the
// fill and each slice of its waking, Launcher.qml's feltWorked): work
// comes in runs, a run that has taken LINES_MOST ms lets no line begin,
// and the next is heard only once the thread has rested from it as long
// as it ran, so the thread comes back to his keys and the frame between.
// A slice of the waking that spends its budget is such a run by itself,
// and its rest ends about as the next frame's slice begins, so while each
// slice does, a line not owed an answer may wait for the waking's end:
// his keys come before fresh rows.
// The launcher's felt record ticks every 16 ms and calls a tick late past
// 17 more (Launcher.qml's feltPace), and a tick that came due in one turn
// of the loop was seen heard only after the next, so no run may go past
// half a tick: two turns of 16 and 17 ms, the second mostly lines, were
// the 34 ms stall of Joel's opening of 22:52:33, 10 Dec 2026. Work that
// begins within RUN_APART ms of the last's end is the same run: the loop
// wasn't let round between them. The share was first counted by fixed
// stretches of 16 ms and of lines alone, which let 8 ms of lines at one
// stretch's end run into a line of 15 at the next's start, behind a
// slice of the waking it never counted: three turns of 8, 8 and 17 ms,
// back to back, were the 36 ms stall of his opening of 19:29:32, 14 Dec
// 2026, usable only 116 ms from its chord. A line is never cut short, so
// a run goes over by its last line, and is rested from for all it took.
// A wait is said WAIT_MOST ms at a time, a tick of the felt record, and
// asked again then, so a line held as an opening ends is heard within a
// tick of it. Outside an opening no line waits: nothing he typed is
// waiting then.
const LINES_MOST = 8;
const WAIT_MOST = 16;
const RUN_APART = 1;
const share = { ended: -1, spent: 0, free: -1 };

function listening() {
    return noting.on || noting.beside !== null;
}

// Listens from now, or no longer, giving the spans noted until now. The
// lines' share of the thread begins anew with it (linesWait).
function listen(on) {
    const spans = noting.spans;
    noting.on = on === true;
    noting.spans = [];
    share.ended = -1;
    share.spent = 0;
    share.free = -1;
    return spans;
}

// How long a line read at `now`, on KeyTimes' clock, waits to be heard,
// in whole ms: 0 where it's heard now, as every line is while no opening
// is felt and while the run under way has taken less than its most; else
// until the thread has rested from that run, WAIT_MOST at a time.
function linesWait(now) {
    if (!noting.on) {
        return 0;
    }
    return now >= share.free ? 0 : Math.min(WAIT_MOST, Math.ceil(share.free - now));
}

// Work that ended at `now` took `ms` of the thread: the run it joins, or
// begins, and the rest that run is owed once it has taken its most. A
// shorter run's rest never ends a longer's that is still owed.
function ran(ms, now) {
    const joins = share.ended >= 0 && now - ms - share.ended < RUN_APART;
    share.spent = (joins ? share.spent : 0) + ms;
    share.ended = now;
    if (share.spent >= LINES_MOST) {
        share.free = Math.max(share.free, now + share.spent);
    }
}

// A line whose hearing ended at `now` took `ms` of the share.
function linesTook(ms, now) {
    ran(ms, now);
}

// The opening's own work ran on the thread from `from` to `now`, and
// takes the share as a line does, so a line read behind it waits for the
// thread to rest rather than running back to back with it. Says whether
// it was charged, as it is only while an opening is felt.
function workTook(from, now) {
    if (!noting.on) {
        return false;
    }
    ran(now - from, now);
    return true;
}

// Listens beside the opening, for a drawer waiting on its frame, which
// may come while an opening is felt or long after: the lines heard from
// now are noted in the list given, its own, whether or not an opening
// listens too. The newest drawer's alone, as the launcher's own spans for
// it are (Launcher.qml's drawerSpans).
function besideBegun() {
    noting.beside = [];
    return noting.beside;
}

// The drawer whose lines are `mine` listens no longer, and has them. One
// made since listens on.
function besideEnded(mine) {
    if (noting.beside === mine) {
        noting.beside = null;
    }
    return mine;
}

// `what` of a line from the daemon `by` ran from `from` to `to`: its
// "hearing" whole, and inside it its "parsing" and its "comparing" with
// what's held (Daemon.qml's heardRead, hear and took).
function noted(what, by, from, to) {
    const felt = noting.on && noting.spans.length < NOTED_MOST;
    const beside = noting.beside !== null && noting.beside.length < NOTED_MOST;
    if (felt || beside) {
        const span = { name: `${what} a line from ${by}`, from, to };
        if (felt) {
            noting.spans.push(span);
        }
        if (beside) {
            noting.beside.push(span);
        }
    }
}

// What ran on the shell's thread of late, kept whether or not anything
// listens: each daemon's line whose hearing took a millisecond or more
// (heardWhole) and each refresh of a place that did (Launcher.qml), as
// spans `{ name, from, to }` on KeyTimes' clock, the last LATELY_MOST of
// them, written round and round. A key that waits to be heard waits
// behind work begun before anything listened for it, so nothing noted
// for an opening or a drawer names it: 18 of Joel's 38 drawers past the
// bar on 16 Dec 2026 spent most of their time before they were followed,
// and no line said what the thread ran then. `name` gives the span's
// name and is asked only where the span is kept, and the one clock read
// its end costs a line is far less than its parsing.
const LATELY_MOST = 32;
const lately = { spans: [], next: 0 };

function ranLately(name, from, to) {
    if (to - from >= 1) {
        lately.spans[lately.next] = { name: name(), from, to };
        lately.next = (lately.next + 1) % LATELY_MOST;
    }
}

// The spans kept of late, in no order.
function latelyRan() {
    return lately.spans.slice();
}

// A line from the daemon `by` was heard whole from `began` to `now`:
// noted and charged to the lines' share while something listens, and
// kept of late either way.
function heardWhole(by, began, now) {
    if (listening()) {
        linesTook(now - began, now);
        noted("hearing", by, began, now);
    }
    ranLately(() => `hearing a line from ${by}`, began, now);
}

// Whose line is being told to who reads what it kept, and the clock its
// readers are timed on: none but inside `telling`, while an opening
// listens. And whether one is being told at all, with how many readers
// asked inside it, which is counted whether or not an opening listens, so
// a case can hold that a handler tells without waiting on an opening.
const told = { by: "", clock: null, open: false, asked: 0 };

// Runs `tell`, which sets what the daemon `by`'s line kept, as its handler
// would outright. Setting it runs every reader of it there and then, all
// inside the handler's one part: Joel's Super+N stalled 34 to 139 ms
// "keeping a line from notices" (2026-12-05), which is seven readers and
// what reads them, and the line named none. So while an opening listens a
// reader run inside says what it did (`reading`, `read`) as a span of its
// own under the line, begun later than the handler's part and so taken
// off it (launcher/Pacing.js's stallSpent), and a reader that says
// nothing stays in what the part has left. `clock` reads the time the
// handler's parts are noted on; it's asked nothing while none listens.
// Gives how many readers asked inside it. A telling begun by a reader of
// another's puts back what that one stood at as it ends, as `within`
// does, so the outer's later readers are still counted and named.
function telling(by, clock, tell) {
    const was = { by: told.by, clock: told.clock, open: told.open, asked: told.asked };
    told.open = true;
    told.asked = 0;
    told.by = listening() ? by : "";
    told.clock = listening() ? clock : null;
    let asked = 0;
    try {
        tell();
    } finally {
        asked = told.asked;
        told.open = was.open;
        told.asked = was.asked;
        told.by = was.by;
        told.clock = was.clock;
    }
    return asked;
}

// When a reader run inside `telling` began, or -1 where none tells or no
// opening listens, so no clock is read then.
function reading() {
    if (told.open) {
        told.asked += 1;
    }
    return told.clock === null ? -1 : told.clock();
}

// A reader's work since `from`, which `reading` gave, is noted as
// `what()` of the line told: the name is made only where it's noted, so
// one with counts in it costs nothing else, and only once its work's end
// is read, so making a name that counts is no part of what it names.
function read(what, from) {
    if (from >= 0 && told.clock !== null) {
        const to = told.clock();
        noted(what(), told.by, from, to);
    }
}

// What `work` gives, its running noted as `what` of the line told
// (`reading`, `read`): a binding on what a line kept wraps what it works
// out in this, so a stall that held it names it. Work that throws is
// noted as far as it ran, as `telling` leaves none telling.
function reader(what, work) {
    const from = reading();
    try {
        return work();
    } finally {
        read(() => what, from);
    }
}

// How many lines the shell read from each daemon, over every connection
// it holds to it, and how long they were, by the daemon's name, since the
// launcher's census last said so. Every line is parsed whole into strings,
// lists and records, and those are most of what Joel's shell makes between
// two collections (154 MB at 23:47 on 17 Nov, 58 MB of it strings), which
// the census can't place by the code that made them, as it places
// closures; so it says whose lines held the most. Only Daemon.qml's lines
// are counted. A Map, so no daemon's name can reach an object's prototype,
// with one record per daemon, made the first time it's heard from.
const heard = new Map();
const counting = { since: Date.now() };
const MINUTE = 60_000;
const SHARED_FOLDER = /^daemons\//u;
const SOCKET_FILE = /\.sock$/u;
const SOCKET_NAMED = /\/socket$/u;

function counted(by, length) {
    const was = heard.get(by);
    if (was === undefined) {
        heard.set(by, { lines: 1, characters: length });
        return;
    }
    was.lines += 1;
    was.characters += length;
}

// The name a connection's lines are noted under while an opening is felt:
// its daemon's (`by`), and the place it watches where `watching` names
// one, since each place a daemon serves the launcher holds a connection
// of its own, as four do to the notices daemon, and a stall named only
// by the daemon couldn't say which spoke ("notices for notices-desktop").
// A place can be a daemon's own word, as the day the agents' rows are
// watched by is, and the name goes to the journal, so it's said plain.
// One that watches no place says who reads it, where its owner names one
// (`readBy`): eleven of the shell's connections go to a realm's node,
// for its sessions, runs, talks, machines twice, a carry, the waits,
// their verdicts and quests, the queue and the void's answers, and
// "hearing a line from mycelium/work" led the longest stall of 5 of
// Joel's 7 openings on 2026-12-08, 14 to 65 ms, with nothing to say
// whose it was. Each says who reads it, which
// every-connection-to-a-node-says-who-reads-it holds: the first count
// here was six, and five went on unnamed (#8948's round).
function notedAs(by, watching, readBy) {
    const plain = said => (typeof said === "string" ? said.replace(NOT_PLAIN, "") : "");
    const place = plain(watching?.place) || plain(readBy);
    return place === "" ? by : `${by} for ${place}`;
}

// The name a daemon's lines are heard and counted under, one for each
// daemon: its socket's path below the runtime folder, or its last two
// parts elsewhere, without the shared daemons/ folder, .sock, or a last
// part named only "socket". So "machine" for daemons/machine.sock, "eero"
// for eero/socket, "mycelium/personal" for a node and "wifid/rows" for
// /run/wifid/rows; and for one the shell runs itself, as the passwords
// child, its program's.
function nameOf(socket, command, runtime) {
    const path = String(socket ?? "");
    if (path === "") {
        return String((command ?? [])[0] ?? "").split("/").pop() || "a child";
    }
    const folder = String(runtime ?? "");
    const below = folder !== "" && path.startsWith(`${folder}/`)
        ? path.slice(folder.length + 1)
        : path.split("/").slice(-2).join("/");
    return below.replace(SHARED_FOLDER, "").replace(SOCKET_FILE, "").replace(SOCKET_NAMED, "");
}

// What a daemon's going says of the asks it left unanswered, each given
// none (Daemon.qml's gone): how many, and the first eight's ids; nothing
// where none was. `chosen` where the shell let the connection go itself
// (Daemon.qml's connects), said apart, since then nothing went wrong.
function goneSaid(by, unanswered, chosen) {
    const count = unanswered.length;
    if (count === 0) {
        return "";
    }
    const going = chosen ? "let its connection go" : "the connection went";
    return `${by}: ${going} with ${count} ask${count === 1 ? "" : "s"} unanswered: `
        + unanswered.slice(0, 8).join(", ");
}

// The `most` daemons whose lines held the most characters since this was
// last asked, the most first, as "agents 1204 lines, 3400123 characters",
// how many minutes that was over, and the lines and characters of every
// daemon together, so the six's share can be read; the count then begun
// again.
function heardMost(most, now) {
    let lines = 0;
    let characters = 0;
    for (const was of heard.values()) {
        lines += was.lines;
        characters += was.characters;
    }
    const names = Array.from(heard.keys()).sort((one, other) =>
        heard.get(other).characters - heard.get(one).characters);
    const said = names.slice(0, most).map(name => {
        const was = heard.get(name);
        return `${name} ${was.lines} ${was.lines === 1 ? "line" : "lines"}, `
            + `${was.characters} characters`;
    }).join(", ");
    const at = now ?? Date.now();
    const minutes = Math.round((at - counting.since) / MINUTE);
    heard.clear();
    counting.since = at;
    return { said, minutes, lines, characters };
}
