.pragma library

// A throw kept from ending more than its own work: said as one line of the
// journal, and what waits on a frame run each in turn though one throws.

// A throw as one line of the journal: its kind and where it threw first,
// never its message, which could carry what a source served, nor every
// frame, which would bury the journal. The kind always ends "Error:", as
// the VM tests' error nets look for, a thrown value that isn't an Error, or
// one named otherwise, said as "Error"; and a first line not shaped wholly
// as a frame, as another engine's "Error: message" is, is left out, so no
// message can come in through it. A frame holds no space, and its name,
// what stands before its first `@`, no colon, which a message's line has
// after its kind whether a space follows or not. The name holds no `@`
// either, so it ends in one place, its line's first, and a line that is
// no frame is found so in one pass, where a name free to run over each
// `@` was tried at every one; the address after it may hold more, since
// Quickshell's own hold one (`qs:@/qs/Launcher.qml`) and a frame refused
// for a second had every throw of the live shell said with no place
// (three councils, 2026-12-09). What the shape can't tell is a message
// alone, no kind before it, that is shaped as a frame (`typed@box:22`):
// it is said as a place. Qt's engine keeps that out, writing no message
// into a stack, and not this rule. A throw that can't be said even
// so, as an Error whose name is a Symbol can't, is said as a bare
// "Error: thrown", so saying a throw never throws in its turn.
const errorKind = /^[A-Za-z]*Error$/;
const frameLine = /^[^\s:@]*@\S+:\d+(:\d+)?$/;
function shown(error) {
    try {
        const real = error instanceof Error;
        // Read once, so the name tested is the name said.
        const name = real ? `${error.name}` : "";
        const kind = errorKind.test(name) ? name : "Error";
        const first = real ? `${error.stack ?? ""}`.split("\n")[0] : "";
        const where = frameLine.test(first) ? ` at ${first}` : "";
        return `${kind}: ${real ? "" : `${typeof error} `}thrown${where}`;
    } catch (_unsaid) {
        return "Error: thrown";
    }
}

// What `ask` makes, or null where it throws, the throw told to `said` as `shown` says it.
// A source's answer to what's typed is asked of every source at each key, so one that
// threw ended the answering of that text for all of them and the listing with it, as
// "5 constructor" did in the measures and "255 in constructor" in the sums (a council,
// 2026-12-09).
function tried(ask, said) {
    try {
        return ask();
    } catch (error) {
        said(shown(error));
        return null;
    }
}

// How many words a source's throws are remembered over. A refresh asks one source several
// words, what's typed, the question it starts and each part a place holds of it, so with
// the last words alone remembered two that threw said each other new at every refresh (a
// council, 2026-12-09). Bounded, since the words are what was typed.
const thrownKept = 32;

// Whether a throw by `name` over `words` is new, noting it in `told`: the same words are
// asked of a source again at every refresh while they stand, and said each time, one
// throw buried the journal. The oldest words go once `thrownKept` are held. `told` is a
// table with no prototype, since it is read by a name from outside.
function newlyThrown(told, name, words) {
    const over = told[name] ?? [];
    if (over.includes(words)) {
        return false;
    }
    told[name] = over;
    over.push(words);
    if (over.length > thrownKept) {
        over.shift();
    }
    return true;
}

// A source answered `words` without a throw, so one over them later is new: left noted,
// a source that broke again over the same words was silent the second time, for the
// shell's life (a council, 2026-12-09).
function answeredSince(told, name, words) {
    const over = told[name];
    const at = over === undefined ? -1 : over.indexOf(words);
    if (at !== -1) {
        over.splice(at, 1);
    }
}

// What `source` answers to `words`, or null where its answer throws, the throw told to
// `said` once for those words as a line naming the source, its kind and its place, never
// the words, which are what was typed. Here rather than in the launcher, so a case asks
// sources through the very lines the launcher does.
function answeredBy(source, words, told, said) {
    const { name } = source.settings;
    let threw = false;
    const answer = tried(() => source.answer(words), thrown => {
        threw = true;
        if (newlyThrown(told, name, words)) {
            said(`${name}'s answer threw: ${thrown}`);
        }
    });
    if (!threw) {
        answeredSince(told, name, words);
    }
    return answer;
}

// What waited on a frame, each run in turn, one that throws said in a line and the rest run
// still: the list is let go before it runs, so a throw ending the loop would drop every
// callback after it for good, among them Quests' made-ahead one, which alone clears its
// wait (launcher/ReadyRows.qml's aheadSoon), so its rows would never be made ahead again.
// Gives how many threw, for a caller that must say so (overEnded).
function runEach(due, said) {
    let threw = 0;
    for (const then of due) {
        try {
            then();
        } catch (error) {
            threw += 1;
            said(shown(error));
        }
    }
    return threw;
}

// As runEach, but only for as long as the turn has room: the first of `due` always, and
// each after it while what ran before took under `budget` ms by `clock`. Gives those not
// run, in order, for a later turn. Everything that waited on one frame ran in the turn
// that heard its swap, each a few milliseconds, and together they held the thread past a
// tick: his opening of 22:53:51 on 2026-12-10 was usable 61 ms from its chord, after one
// turn of 22 ms that woke sources, placed Now's time, showed home again and joined it.
function runWithin(due, budget, clock, said) {
    const began = clock();
    let ran = 0;
    while (ran < due.length && (ran === 0 || clock() - began < budget)) {
        try {
            due[ran]();
        } catch (error) {
            said(shown(error));
        }
        ran += 1;
    }
    return due.slice(ran);
}

// One turn at what waits on a frame: what an earlier turn left (`kept.carried`) first, then
// what this one brings (`due`), run only while the turn has room (runWithin, `room.budget` ms
// by `room.clock`). Gives whether any is left for a turn of its own. The kept list is let go
// before any runs, so one that shuts the launcher, which runs all that wait (carriedLeft),
// runs none of them twice; and where one did shut it (`room.shut`), those it left run at
// once, as no frame is coming. One left for a later turn is told so when it runs (`true`),
// since a clock it reads then holds the turns it waited as well as its frame.
function carriedWithin(kept, due, room, said) {
    const waited = kept.carried.concat(due);
    kept.carried = [];
    const left = runWithin(waited, room.budget, room.clock, said);
    if (room.shut()) {
        runEach(left, said);
        return false;
    }
    kept.carried = left.map((then) => () => then(true));
    return left.length > 0;
}

// What earlier turns left, taken for a caller that runs it now, as the launcher's shut does.
function carriedLeft(kept) {
    const left = kept.carried;
    kept.carried = [];
    return left;
}

// How Return over a selection ends once its rows that act at once have run (Launcher.qml's
// ranOver), given whether one of them asked to keep the launcher, `stayed`, how many of them
// `threw`, and how many rows Return takes somewhere, `opening`: the launcher is kept where
// one asked or one threw, and `opened` is how many it truly opened. A row that threw opened
// nothing, yet the launcher shut on it as the rows beside it went, with every row counted
// as opened and the throw said in the journal alone (a council, 2026-12-10).
function overEnded(stayed, threw, opening) {
    return { kept: stayed || threw > 0, opened: opening - threw };
}
