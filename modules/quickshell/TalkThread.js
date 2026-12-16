// A line of Super+S's opened as its thread, apart from how it's drawn
// (TalkThread.qml): his words whole, then everything the void wrote of it in
// the order written, each with who and when, and the nerdy bits under a fold
// (Joel at 17:48 on 2026-11-13, 8GYNJ6 [851e94b2]: "i need a way to drill
// into them and continue those threads of conversation ... they lack the
// nerdiness of other things"), and his replies in it. Which line j and k
// pick in the list, and how a reply names its thread, are here too.
// tests/talk-thread.qml holds it to its cases in Qt's own engine.
.pragma library
.import "TalkLine.js" as Said
.import "TalkHeld.js" as Held

// The events whose words are someone's answer, set as answers are in the list.
const ANSWERS = ["answered", "landed", "taken"];

// A reply typed in an open thread goes to the void as a line whose first line
// names the thread by its key in the void's day file; the void sends it on to
// whoever has the thread and writes it there as `replied` (QCXZEB [5eaea432],
// 8GYNJ6 [0543317b]).
const REPLY = /^reply (\d{4}-\d{2}-\d{2} \d{2}:\d{2})\n/u;

function replying(key, words) {
    return `reply ${key}\n${words}`;
}

// The key of the thread a line's words reply to, or "" for a line of its own.
function threadKeyOf(sent) {
    const reply = String(sent ?? "").match(REPLY);
    return reply === null ? "" : reply[1];
}

// What he typed of a reply, without the line that names its thread.
function replyWords(line) {
    return String(line ?? "").replace(REPLY, "").trim();
}

// One event as the thread says it: `text` in the words' ink where it's an
// answer, else in the voice, saying who has it or how it ended; `by`, who
// wrote it, and `side`, when, at its right; and `nerd`, what the void calls
// it and the message it is, what it answers or replaces, and the cell begun
// by its address and who began it, for the fold.
function stepOf(event, words) {
    // Who opens each of these, so keeps its capital, as the list's `by` does.
    const who = String(event.who ?? "");
    const text = String(event.text ?? "").trim();
    const answer = ANSWERS.includes(event.event) && text !== "";
    const mine = event.event === "replied";
    const said = {
        routed: Said.worded(words, "has", who),
        taken: Said.worded(words, "tookUp", who),
        spawned: Said.worded(words, "began", who),
        "let-go": Said.worded(words, "letGo", who),
        undone: String(words?.taken ?? ""),
        // What the program writes of a line no cell claims (TalkVoid.js).
        unheld: String(words?.unheld ?? ""),
        unstarted: String(words?.unstarted ?? "").replace("{why}", () => String(event.why ?? ""))
    }[event.event] ?? String(event.event ?? "");
    const nerd = [String(event.event ?? ""), event.msg ? `msg ${event.msg}` : "",
        event.re ? `re ${event.re}` : "", event.supersedes ? `replaces ${event.supersedes}` : "",
        event.owner ? `to ${event.owner}` : "", event.cell ? `at ${addressOf(event.cell)}` : "",
        event.by ? `by ${event.by}` : ""].filter(part => part !== "").join(" \u00b7 ");
    return { text: answer || mine ? text : said, answer, mine, by: answer ? who : "",
        side: String(event.at ?? ""), nerd };
}

// The replies to the thread `key` said here or kept by the void that it hasn't
// written yet, as his own words, when he said them at their right; one said
// here and kept too, or written already, shows once. The void may write a reply with what
// was attached under its words, so a written one counts by its first lines too.
function pendingOf(key, replies, written) {
    const texts = written.map(event => String(event.text ?? "").trim());
    const wrote = text => texts.some(one => one === text || one.startsWith(`${text}\n`));
    const shown = [];
    for (const reply of replies ?? []) {
        const text = replyWords(reply.line);
        if (threadKeyOf(reply.sent) === key && !wrote(text)
            && !shown.some(one => Said.same(one.reply, reply))) {
            shown.push({ reply, text });
        }
    }
    return shown.map(one => ({ text: one.text, answer: false, mine: true, by: "",
        side: Said.clockOf(one.reply.since), nerd: "", pending: true }));
}

// Who has a line now among its events in the order written, mid-sentence: its last
// routing's, taking up's or reply's, whose `who` is whoever the void sent it on to (8GYNJ6
// [0543317b]), as the list says (TalkLine.js's past); "" where none names one. The list's
// HOLDING has a cell's beginning too, which holds a line and names no owner, so never here.
const HOLDING = Held.HOLDING;
function heldBy(own) {
    const held = (own ?? []).filter(event => HOLDING.includes(event.event));
    return held.length > 0 ? Said.midSentence(held[held.length - 1].who) : "";
}

// How his last reply stands while nothing has come of it since, a step in the voice under
// it: sent, until the void writes it, then waiting on whoever has the thread, as the list
// says of a line; nothing once anything follows it (Joel, 2026-11-21 10:27: "i said heello
// i think, but it didn't indicate whether it was working on it").
function standingOf(steps, own, words) {
    const last = steps.length > 0 ? steps[steps.length - 1] : null;
    if (last === null || !last.mine) {
        return [];
    }
    // Who has it by name, never the address a reply's owner is written as.
    const who = heldBy(own) || String(words?.void ?? "");
    const text = last.pending ? String(words?.sent ?? "") : Said.worded(words, "waiting", who);
    return [{ text, answer: false, mine: false, by: "", side: "", nerd: "" }];
}

// The thread of `talk`, a line as the list holds it: his words and when he
// said them, a day said beside the time where it was an earlier one
// (`dayOf`); each event of its key, every one, superseded too, since the
// thread is where nothing is left out, then his replies to it not yet
// written (`replies`, talks); and its key in the void's day file, which the
// fold names first. A line the void hasn't written of yet holds only his
// words.
function threadOf(talk, events, words, { dayOf, replies } = {}) {
    const key = Said.keyOf(talk);
    const day = typeof dayOf === "function" ? dayOf(talk.since) : "";
    const clock = Said.clockOf(talk.since);
    const own = key === "" ? [] : (events ?? []).filter(event => event.line === key);
    const written = own.filter(event => event.event === "replied");
    const steps = own.map(event => stepOf(event, words))
        .concat(key === "" ? [] : pendingOf(key, replies, written));
    return { key, line: String(talk.line ?? ""), side: day === "" ? clock : `${day} ${clock}`,
        steps: steps.concat(standingOf(steps, own, words)),
        nerd: key === "" ? "" : `line ${key}` };
}

// The line Return opens, by when he said it, where one is picked and no thread is open,
// whatever the mode, since Tab or an arrow picks one as he types (Joel, 2026-11-21 10:27:
// "having to hit escape first is not intuitive when i can use my arrows to select entries
// without being escaped but enter does nothing"); 0 where Return sends what's typed. Words
// typed before the pick stay on the line under the thread it opens, neither sent nor lost.
function opening(picked, talks, opened) {
    const line = opened === null && picked >= 0 ? talks?.[picked] : undefined;
    return line === undefined ? 0 : line.since;
}

// The line still picked once what's typed changes: let go, so Return sends what's typed,
// but kept in an open thread, where typing is its reply, so - comes back to it picked.
function afterTyping(picked, threadOpen) {
    return threadOpen ? picked : -1;
}

// The line picked on coming back from a thread: the one left, found again by its key in
// the list as it stands with the thread closed, as the list may have moved under it while
// it was open; none once it's left the list, as one kept only for its open thread does.
// With no thread open, - leaves the pick as it is. A line said here and picked (`held`)
// is found again as the one the void keeps in its place, which is keyed by the void's own
// time (TalkLine.js's same; council 000004 over #8517).
function comingBack(picked, talks, openedSince, held) {
    if (openedSince === 0) {
        return picked;
    }
    const at = (talks ?? []).findIndex(one => one.since === openedSince);
    return at >= 0 ? at : (talks ?? []).indexOf(keptOf(talks, held));
}

// The line the void keeps in the place of `held`, one said here: of those with its words
// kept a moment after it (TalkLine.js's same), the one kept soonest after, since the same
// words said twice in that moment are two lines (council 000005 over #8517); null for none.
function keptOf(talks, held) {
    if ((held ?? null) === null) {
        return null;
    }
    const near = one => Math.abs(one.since - held.since);
    return (talks ?? []).filter(one => Said.same(held, one))
        .reduce((best, one) => (best === null || near(one) < near(best) ? one : best), null);
}

// The line whose thread is open: the one opened (`held`), by when he said it, or the one
// the void keeps in its place since, so a thread opened on a line just said stays open as
// the void's own copy takes that line's place (council 000005 over #8517); null for none.
function openedOf(talks, held) {
    if ((held ?? null) === null) {
        return null;
    }
    return (talks ?? []).find(one => one.since === held.since) ?? keptOf(talks, held);
}

// A line held, picked or with its thread open, by when he said it and its words, as text,
// which is the same while they are, so holding the same line again tells nothing that
// reads it: held as two values, the second written told the list while it was still being
// made from the first, a binding loop at each pick (council 000006 over #8517). "" for
// none; and that text read back as `{ since, sent }`, or null.
function heldSaid(line) {
    return (line ?? null) === null ? "" : JSON.stringify([line.since, String(line.sent ?? "")]);
}
function heldOf(said) {
    if (said === "") {
        return null;
    }
    const [since, sent] = JSON.parse(said);
    return { since, sent };
}

// The keys the foot offers, each a key and what it does as KeyHints takes them: in an open
// thread, how to come back to the lines and where Ctrl+] goes; where Return opens a line
// (`opens`, as opening answers, so the two never disagree), that it does; with lines
// listed, how to pick one, Tab while typing and j in normal; and :take while the void can
// undo the last line (Joel, 2026-11-21 10:23: "I have no clue how to step into a thread").
// Over the lines too, where Ctrl+] goes to the cell that has the one picked, or the newest
// with none picked, so the cell a line reached is a press away without opening its thread.
function footKeys({ listed, opens, threadOpen, typing, takes, follows }, words) {
    const keys = [];
    if (threadOpen) {
        keys.push([typing ? "Esc -" : "-", String(words?.back ?? "")]);
    } else if (opens) {
        keys.push(["\u21b5", String(words?.opens ?? "")]);
    } else if (listed) {
        keys.push([typing ? "Tab" : "j", String(words?.picks ?? "")]);
    }
    keys.push(...followKeys(follows, typing, words));
    if (String(takes ?? "") !== "") {
        keys.push([":take", String(takes).toLowerCase()]);
    }
    return keys;
}

// Ctrl+] as the foot offers it where it goes somewhere, by a word of its own as every
// key's is: the thread's last step names the session it goes to (onItOf), and a name
// beside the foot's other keys is more than its 632 px hold (at 8.65 px a letter, "Esc -",
// "Esc Ctrl+]" and ":take" with their words come to 565 px, round -000399's F66).
function followKeys(follows, typing, words) {
    return follows === true
        ? [[typing ? "Esc Ctrl+]" : "Ctrl+]", String(words?.follows ?? "")]] : [];
}

// Whether the line may offer Ctrl+] at all: a thread open, or a line in the list to go
// from (`thread`, either, or null), and the launcher neither open nor opening, since Go
// To's telling waits while it's up (Launcher.qml's inUse).
function followable(thread, launcher) {
    return (thread ?? null) !== null && !(launcher.open || launcher.opening);
}

// The name Go To goes to `address` by, as Agents' goToFor asks it (TalkTo.goesTo): never
// the void, which has no window to go to, and only a session still here, running or
// parked, by its own title, else its address, a blank title too; null where there's
// none, or no Agents. Whether that session has a window is Go To's to say as it goes, as
// from its own rows. A title is the session's to write, so one past LONGEST_TITLE letters
// gives way at its end, and the step naming it stays a few lines however it wraps
// (council 000001 over #8470).
const LONGEST_TITLE = 80;
const HALF_PAIR = /[\ud800-\udbff]$/;
const LINE_ENDS = /[\n\r\u2028\u2029]/u;
function reachedBy(agents, address) {
    if ((agents ?? null) === null || agents.isVoid(address)) {
        return null;
    }
    const session = agents.heldAt(address) ?? null;
    // Its first line with words, as the step it names says it on one (round -000418's F103).
    const title = String(session?.title ?? "").split(LINE_ENDS).map(line => line.trim())
        .find(line => line !== "") ?? "";
    // Cut by the units Qt's engine counts a string in, so never through a pair of them.
    const said = title.length <= LONGEST_TITLE ? title
        : `${title.slice(0, LONGEST_TITLE - 1).replace(HALF_PAIR, "").trim()}\u2026`;
    return session === null ? null : said || address;
}

// What the journal says of a Ctrl+] once Go To answers (`going`, goToFor's answer, or
// null where the session had gone by the press): by the address alone, a session's that
// was here, since the void's words are outside's; "went" for a press Go To took, a wake
// or a join asked included, which it may still refuse and say so as from its rows; and
// whether the launcher says the session is gone, as Go To's own refusal does. Gone is a
// guard: the key is offered over the same sessions Go To asks, remade as one leaves, so
// a press meets one gone only where the two ever come to differ (round -000410's F76).
// `refused` is what the thread's foot says of a press that didn't go, never bare: Go To's
// why without the name, else with it, else `gone`'s words, a notice's Go To's.
function wentFor(going, address, gone) {
    const went = going?.went === true;
    const why = going?.said || going?.why || gone?.gone || gone?.why || "";
    return { said: `talk line: ${went ? "went" : "couldn't go"} from a thread to ${address}`,
        gone: (going ?? null) === null, went, refused: went ? "" : why };
}

// Where Ctrl+] goes from the thread `key`, as Vim follows a tag (QueryKeys.js's follow):
// to whichever came last of the newest cell the void began for the line that's still here
// and whoever has the line now, where they're here, so it's the thread's last word of who
// is on it that's still here; else nowhere. A cell begun is the line's work past a let-go
// or a taking back, which end only who has it. A cell named may have ended since, and
// the void writes no line saying so (8GYNJ6 [d7c2c7b0]), so the thread's last step says
// which session the key goes to, by its own title (onItOf). Where whoever has the line
// isn't here the key still goes to the cell, `passed` then true: the file's last word gave
// the line to someone else, so the step says the cell only hasn't ended, never that it's
// on it (council 000006 over #8517).
// `reach` gives the name Go To would go to an address by, the session's own title, or null
// where it can't (the void, or nobody still here; reachedBy), so the key is offered only
// where it goes somewhere. With no thread, `key` "", nothing is read; with one,
// `reach` is asked once an address, since each asking walks every session, however often
// the line was routed (0AC8C136 [804bd9fc]). Gives `{ address, who }`, with `passed` where
// it's true, or null.
function followed(key, events, reach) {
    if (key === "") {
        return null;
    }
    const own = (events ?? []).filter(event => event.line === key);
    const asked = {};
    const at = address => {
        if (address === "") {
            return null;
        }
        if (!Object.keys(asked).includes(address)) {
            asked[address] = String(reach(address) ?? "");
        }
        return asked[address] === "" ? null : { address, who: asked[address] };
    };
    const cell = own.reduce((newest, event, index) => {
        const to = event.event === "spawned" ? at(addressOf(event.cell)) : null;
        return to === null ? newest : { index, to };
    }, null);
    // Whichever has it, as the list reads it (TalkHeld.js); whoever was named, only if here.
    const has = Held.hasIt(own, cell?.index ?? -1);
    const named = has >= 0 && has !== cell?.index;
    const holder = named ? at(addressOf(own[has].owner)) : null;
    if (holder !== null || (cell ?? null) === null) {
        return holder;
    }
    return named ? Object.assign({}, cell.to, { passed: true }) : cell.to;
}

// Whether a line's events, `own`, finish it: it was answered or landed, or the only cells
// begun for it ended (`ended`, as listedOf writes it), and nobody named has it now
// (TalkHeld.js's heldSince). A letting go or a taking back leaves it finished, as a landing
// let go is (council 000002 over #8517), and so does one after his thanks or a later
// routing, which once read the line as unfinished and gave it back to a cell begun before
// its answer (council 000006). A line let go with no answer isn't finished: it waits on a
// cell begun for it. A cell's beginning is a pointer, never the line's state, and the void
// may write one after the line's last word (8GYNJ6 [ccf26d10]), so it's read without them.
const SETTLING = ["answered", "landed", "ended"];
function finishedBy(own) {
    return own.some(event => SETTLING.includes(event.event)) && Held.heldSince(own) < 0;
}

// Whether the thread `key` is finished, among the events as the list reads them (`listed`,
// listedOf's), so the two never disagree: nobody has it (TalkHeld.js), or the cell that had it
// has gone. A session followed still, where it's here, since the void writes nothing of a
// cell's end, is then said only as one that hasn't ended (onItOf; council 000001 over
// #8470).
function finished(key, listed) {
    return key !== "" && finishedBy((listed ?? []).filter(event => event.line === key));
}

// The cells the void began for any line whose session isn't here any more, running or
// parked (`held`, an address to its session or null, as Agents' heldAt), each once and in
// order, as text, which is the same while they are, so the list holding it by value is made
// again only when one goes or comes back, never at each change of the sessions. None is
// gone until the node's sessions were `heard` once, since "ended" is then said on no
// evidence (council 000005 over #8517), and "" says so. A beginning that names no cell
// can be shown neither here nor gone, so it's never among them (council 000006).
function goneSaid(events, held, heard) {
    if (heard !== true) {
        return "";
    }
    const cells = (events ?? []).filter(event => event.event === "spawned")
        .map(event => addressOf(event.cell)).filter(address => address !== "");
    return JSON.stringify(Array.from(new Set(cells)).sort()
        .filter(address => (held(address) ?? null) === null));
}

// The events as the list reads them (TalkLine.js's gathered and exchange), `gone` as
// goneSaid gives it, each beginning left only where it holds its line. The void writes of
// a cell's end only when its owner answers on the line (8GYNJ6 [ccf26d10]), so a line
// waits on a cell begun only while its session is here: a gone cell's beginning is left
// out where another begun for the line is here, which then has it, and is else listed as
// `ended`, which holds nothing, whoever had the line before, until something written after
// it has the line again: the file's order is the only one there is, and a cell's leaving
// is the one sign its work ended that the void doesn't write (Joel, 2026-11-13 23:39:
// "tons of things still waiting even though they were done hours ago"). The list says the
// end by the cell's name (TalkLine.js's ended). A finished line's beginnings are left out,
// being pointers (finishedBy), so past reads it as it was, and so is one naming no cell,
// which points nowhere and so holds nothing (council 000006). The thread's steps are the
// events as written. With nothing to change they're the same events, not a copy.
function listedOf(events, gone) {
    const all = events ?? [];
    if (!all.some(event => event.event === "spawned")) {
        return all;
    }
    const cells = gone === "" ? [] : JSON.parse(gone);
    const nowhere = event => addressOf(event.cell) === "";
    const left = event => nowhere(event) || cells.includes(addressOf(event.cell));
    // Each line a cell was begun for, asked once: whether it's finished, and whether a
    // cell begun for it is here. The events are gone through once for all such lines.
    const lines = new Map();
    for (const event of all) {
        lines.set(event.line, (lines.get(event.line) ?? []).concat([event]));
    }
    const facts = new Map();
    const of = key => {
        if (!facts.has(key)) {
            const own = lines.get(key);
            facts.set(key, { finished: finishedBy(own),
                here: own.some(event => event.event === "spawned" && !left(event)) });
        }
        return facts.get(key);
    };
    const listed = [];
    for (const event of all) {
        const line = event.event === "spawned" ? of(event.line) : null;
        if (line === null || !(line.finished || left(event))) {
            listed.push(event);
        } else if (!(line.finished || line.here || nowhere(event))) {
            listed.push(Object.assign({}, event, { event: "ended" }));
        }
    }
    return listed.every((event, at) => event === all[at]) && listed.length === all.length
        ? all : listed;
}

// Where Ctrl+] goes (`going`, as followed gives it), whether that session is parked and
// whether the line is finished (`done`, as finished says) or passed to someone who isn't
// here (followed's `passed`), which the step says alike, as text, which is the same
// while they are, so the view holding it by value is made again only when it changes, never
// at each change of the sessions (round -000418's F92); and that text read back as
// `{ address, who, parked, finished }`, or null for "", nowhere.
function goingSaid(going, parked, done) {
    return (going ?? null) === null ? ""
        : JSON.stringify([going.address, going.who, parked === true,
            done === true || going.passed === true]);
}
function goingOf(said) {
    if (said === "") {
        return null;
    }
    const [address, who, parked, done] = JSON.parse(said);
    return { address, who, parked, finished: done };
}

// The thread's step naming where Ctrl+] goes (`follows`, as goingOf gives it), drawn pinned
// under the others (TalkThread.qml): the session by its own title, and that it's parked,
// where it is, so a press that wakes one says so first; the address under the fold. On a
// finished line it's said as a session that hasn't ended, never as on it now. None where
// it goes nowhere.
function onItOf(follows, words) {
    if ((follows ?? null) === null) {
        return [];
    }
    const name = `${follows.finished ? "notEnded" : "onIt"}${follows.parked ? "Parked" : ""}`;
    const text = Said.worded(words, name, follows.who);
    return [{ text, answer: false, mine: false, by: "", side: "", nerd: `at ${follows.address}`,
        follows: true }];
}

// The thread as it's drawn: its steps, then onItOf's.
function drawnOf(thread, follows, words) {
    return thread === null ? null
        : Object.assign({}, thread, { steps: thread.steps.concat(onItOf(follows, words)) });
}

// An open thread's entries as TalkThread.qml draws them (`shown`, as drawnOf gives it, or
// null): his words first, said as a step of his own is, then every step but the pinned,
// scrolled; and the pinned, onItOf's, apart; nothing with none open.
function splitOf(shown) {
    if ((shown ?? null) === null) {
        return { scrolled: [], pinned: [] };
    }
    const his = { text: shown.line, answer: false, mine: true, by: "", side: shown.side,
        nerd: shown.nerd };
    return { scrolled: [his].concat(shown.steps.filter(step => step.follows !== true)),
        pinned: shown.steps.filter(step => step.follows === true) };
}

// How an open thread's room is shared (TalkThread.qml): the pinned step's `lines`, and its
// fold's while `nerdy`, an empty line under the scrolled steps, each whole; the scrolled
// steps the rest of `room` in whole lines, at least one and no more than they need
// (`whole`); and how far they scroll, to their end under the clip. With under one line left
// it stands taller than `room` by the pin, as the foot stands lower once what's typed
// outgrows the frame. A thread with no pin is shared as before it had one.
function roomsOf({ whole, room, pitch, gap, lines, nerdy }) {
    const pinned = lines > 0 ? gap + (lines + (nerdy ? 1 : 0)) * pitch : 0;
    const scrolled = Math.min(whole, Math.max(pitch, Math.floor((room - pinned) / pitch) * pitch));
    return { pinned, scrolled, furthest: Math.max(0, whole - scrolled) };
}

// The foot's keys that fit `room` whole, by `advance`, KeyHints' own measure of a key and
// its word, `gap` apart: a foot short of room gives way by whole hints from its end, never
// a hint cut (docs/design.md), as on a screen under about 709 px with three offered.
function fittedKeys(keys, room, advance, gap) {
    const wide = hints => hints.reduce((sum, one) => sum + advance(one[0], one[1]), 0)
        + Math.max(0, hints.length - 1) * gap;
    let kept = keys;
    while (kept.length > 0 && wide(kept) > room) {
        kept = kept.slice(0, kept.length - 1);
    }
    return kept;
}

// An address as an event names one, in capitals, as Sessions keeps them; "" for none.
function addressOf(named) {
    return String(named ?? "").toUpperCase();
}

// The line j and k pick, `count` down from `picked` or up where it's less than
// nothing, among `length` lines: the first one down picks the newest where
// none was, and neither goes past either end.
function picking(picked, count, length) {
    if (length <= 0) {
        return -1;
    }
    const from = picked < 0 ? (count > 0 ? -1 : 0) : picked;
    return Math.max(0, Math.min(length - 1, from + count));
}
