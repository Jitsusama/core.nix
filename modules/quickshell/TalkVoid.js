// A line of Super+S's done by a program at his Return, apart from how the
// line is drawn (TalkLine.qml): what the agents daemon's `void` is asked
// (modules/agents/src/void.rs, which runs the harness's void-line.ts), what
// its answer makes of the line said here, and the lines the program kept,
// read back from the void's own record so they outlive the shell. The
// program writes the line down, sends it to the live cell that claims it and
// says which, or says none does and the shell starts one; no session's turn
// stands between his Return and being told which cell has it (Joel,
// 2026-12-09: "why does the void always go to you for this sort of thing? it
// seems against our plans to have a single cell funnel like this").
// tests/talk-void.qml holds it to its cases in Qt's own engine.
.pragma library

.import "TalkLine.js" as Said

// The daemon's ask for it.
const ASK = "void";

// The one refusal after which the line isn't said to the void's session
// instead: the program was run and gave no answer in time, so the line may
// have gone, and said again by another road it could go twice.
const UNANSWERED = "unanswered";

// What a line the program is starting a cell for says of itself, as a start
// typed on the line does (TalkStarts.js's STARTING).
const STARTING = "starting";

// Who hears a line said to no session, as the foot names it in the line's own
// `words`: the void, and on which `realm`, the one a line typed here speaks to
// (Sessions.qml's realmSpokenTo), so nothing that isn't that realm's is said
// there by surprise; the void alone where no realm is named, or the words have
// no place for one.
function hearer(words, realm) {
    const on = String(realm ?? "");
    const placed = String(words?.hearerOn ?? "");
    // By a function, so a name holding $& or $' goes in as written.
    return on !== "" && placed.includes("{realm}") ? placed.replace("{realm}", () => on)
        : String(words?.hearer ?? "");
}

// What the daemon is asked: what the line `does` (say, started, unstarted,
// reply or take) with its `fields`.
function asked(does, fields) {
    return Object.assign({ ask: ASK, does }, fields);
}

// What became of an ask, `answer` the daemon's or null where there's no
// daemon to ask: `{ road: "program", went }`, what the program did, as it
// says it (`went.went` held, unheld, started, unstarted, replied or taken);
// `{ road: "none", why }` where it may have gone and nothing says so; else
// `{ road: "session", code, why }`, the program not there or failing before
// it did anything, so the line goes to the void's session as every line did.
function became(answer) {
    const went = answer?.void ?? null;
    if (went !== null && typeof went === "object" && typeof went.went === "string") {
        return { road: "program", went };
    }
    const code = String(answer?.error?.code ?? "unasked");
    const why = String(answer?.error?.message ?? "");
    return code === UNANSWERED ? { road: "none", why } : { road: "session", code, why };
}

// "HH:MM" of a line's key, "YYYY-MM-DD HH:MM", the time its day file keeps
// it at; "" where it's no key.
const KEY = /^\d{4}-\d{2}-\d{2} (?<time>\d{2}:\d{2})$/u;
function timeOf(key) {
    const read = String(key ?? "").match(KEY);
    // By its number, since Qt's engine fills no `groups`.
    return read === null ? "" : read[1];
}

// A cell as the line names it wherever it says who has a line: its address,
// then what it's for, so he reads which cell and can go to it; the address
// alone where the node said nothing of what it's for.
function named(address, who) {
    const parts = [String(address ?? "").trim(), String(who ?? "").trim()];
    return parts.filter(part => part !== "").join(", ");
}

// A line said here once the program says a cell has it (`went`, its held or
// started): keyed as the record keeps it, so what's written of it since is
// read under it, and until the node serves that, said as waiting on the cell
// by the words the void's first answer always used, which the list reads
// (TalkLine.js's before). The program can take it back, by its key's time.
function held(talk, went) {
    const key = String(went.line ?? "");
    return Object.assign({}, talk, { asking: false, said: "answered", key, kept: timeOf(key),
        reply: `${named(went.address, went.who)} has it`, undo: timeOf(key), byLine: true });
}

// A line said here that no cell claims, as the program wrote it down: keyed,
// and starting a cell, until it's known how the start went. The program mints
// the id of that cell's hypha (its `as`, kept here as `under`), which the
// start names (a sprout's `quest_as`) and whose last part is the address the
// cell answers to. A node
// or a harness from before that key mints its own and nothing says so until
// the cell is up, so the line says the address ahead (`starts`, in `words`'
// own) only where the void's record shows the last cell begun so came up at
// its id (`proven`); else it names the cell once it's up, as before.
function unheld(talk, went, words) {
    const under = typeof went.as === "string" ? went.as : "";
    const ahead = went.proven === true && under !== "";
    return Object.assign({}, talk, { asking: false, said: STARTING,
        key: String(went.line ?? ""), byLine: true, under,
        starts: ahead ? String(words?.startingAs ?? "")
            .replace("{who}", () => under.slice(under.lastIndexOf("-") + 1)) : "" });
}

// A line said here whose asking ended with nothing done and nowhere else to
// say it: it says `why` under his words, never silent.
function failed(talk, why) {
    return Object.assign({}, talk, { asking: false, taking: "", said: "told",
        told: String(why ?? "") });
}

// A line said here the program was asked of and didn't take, said to the
// void's session instead: as any line sent there.
function passed(talk) {
    return Object.assign({}, talk, { asking: false });
}

// A line being taken back, once the program says it was.
function taken(talk) {
    return Object.assign({}, talk, { asking: false, taking: "", said: "taken" });
}

// Whether a start is of a line the program found no cell for (`start`, as
// TalkLine.qml holds one): it carries that line's key, and begins with no
// place, since he said nothing of starting and the work says what it needs.
function unplaced(start) {
    return typeof start?.line === "string" && start.line !== "";
}

// Where a start asked here begins, as Agents' sprout is told: in the cloud,
// as every start typed on the line does; but one of a line no cell claimed
// begins here ("") where the cloud offers no machine (`offering`), since he
// asked for no cloud and a realm without one would leave each such line
// with no cell.
function beginsOn(start, offering) {
    return unplaced(start) && offering !== true ? "" : "cloud";
}

// What the program is told of how a start went (`stands`, as TalkStarts.js's
// stood gives it), `began` the start as the line held it: its line by its key
// where the program wrote it down, else his words as sent, for it to write
// down now; when he pressed Return, so the record says how long he waited;
// and the cell by its address and machine, or why none began.
function stood(stands, began) {
    const line = unplaced(began) ? { line: began.line } : { text: String(began.sent ?? "") };
    const how = stands.started
        ? { cell: { address: String(stands.address ?? ""), machine: String(began.machine ?? "") } }
        : { why: String(stands.why ?? "") };
    return Object.assign({ at: began.since }, line, how);
}

// The line a start was said as, once the program has written how it went
// (`went`, its started or unstarted): held by the cell begun, or saying why
// none was, in `words`' own.
function startedAs(talk, went, words) {
    if (went.went === "started") {
        return held(talk, went);
    }
    return Object.assign({}, talk, { asking: false, said: "told",
        key: String(went.line ?? ""), byLine: true,
        told: String(words?.unstarted ?? "").replace("{why}", () => String(went.why ?? "")) });
}

// The lines the program kept, read from the void's record (`events`, in the
// order written), as the line's own (TalkLine.js's begun): each line once, by
// the first thing the program wrote of it, which holds his words and when he
// pressed Return, so a line said before the shell restarted, or on another
// day, is the same line after. One it can take back says so, while a cell
// has it (TalkHeld.js's hasIt, as the list reads it).
function lines(to, events) {
    const seen = new Set();
    const firsts = (events ?? []).filter(event => {
        const key = String(event?.line ?? "");
        const first = event?.by === "line" && typeof event.words === "string"
            && Number.isFinite(event.since) && timeOf(key) !== "" && !seen.has(key);
        if (first) {
            seen.add(key);
        }
        return first;
    });
    return firsts.map(event => {
        const key = String(event.line);
        const has = Said.HOLDING.includes(Said.past(events, key).last);
        return Object.assign(Said.begun(to, event.words, event.words, event.since),
            { said: "answered", key, kept: timeOf(key), byLine: true,
                undo: has ? timeOf(key) : "" });
    });
}
