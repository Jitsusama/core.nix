.pragma library
.import "Presented.js" as Presented

// What Start New Work says of a start waiting for its session to come up
// (Agents.qml's openings), apart from Sprouting.js, which holds the start
// itself. A start on a loaded machine can take minutes to come up (Joel's
// at 14:30 on 25 November took five and a half), so its late words are said
// long after his Return, when the act may show another start, or the foot
// another start's end.

// The names a word of Start New Work's may fill.
const FILLED = /\{(cell|machine|minutes)\}/gu;

// What a start's words say its cell by: its address, then what it's for where its
// session names something other than the address again, as one just up, its quest
// not yet made, may not (SessionRow.footName falls back to the address).
function cellSaid(address, title) {
    return title === "" || title === address ? address : `${address} \u00b7 ${title}`;
}

// `word` of Start New Work's words, `said`, with each name FILLED takes
// filled from `fills` by a function, so a title's `$&` is only text, and a
// name `fills` doesn't give filled with nothing.
function filled(said, word, fills) {
    return String(said?.[word] ?? "").replace(FILLED, (_, name) => String(fills[name] ?? ""));
}

// `pressed` (by each act's key, the last time it was pressed or given
// fresh words) with act `key` stamped at `now`.
function pressedAt(pressed, key, now) {
    return Object.assign({}, pressed, { [key]: now });
}

// Whether a start whose Return was at `asked` (askedOf) may still say over
// its act `key`: not once that act was pressed again, or given fresh
// words, after it (`pressed`, as pressedAt keeps it).
function saysOnAct(pressed, key, asked) {
    return (pressed[key] ?? 0) <= asked;
}

// The openings still `waiting` (Sprouting.settled's), each of the `late`
// ones carrying as `told` the words `texts` said of it, in late's order, so
// an opening takes back from the foot only what was said of itself.
function toldOf(waiting, late, texts) {
    return waiting.map(one => {
        const at = late.findIndex(was => was.held === one.held && was.machine === one.machine);
        return at < 0 ? one : Object.assign({}, one, { told: texts[at] });
    });
}

// What the foot told (`footed`, Agents.qml's sproutFooted, `{ told, ... }`)
// without the first tell reading `text`, as a start's window opening
// answers what was said of it, while each other start's tell stays to be
// noticed as the launcher shuts; none when nothing is left.
function footedWithout(footed, text) {
    if (footed === null || footed === undefined) {
        return null;
    }
    const at = footed.told.indexOf(text);
    if (at < 0) {
        return footed;
    }
    const told = footed.told.filter((_, index) => index !== at);
    return told.length === 0 ? null : Object.assign({}, footed, { told });
}

// When `one`'s Return was, for what's pressed on its act after it: its
// `asked`, or for one with none (a start the node kept, heard later) its
// `since`.
function askedOf(one) {
    return one.asked ?? one.since;
}

// Whether `one`, up, opens and takes the keys: only where Joel `waits` on
// its act (Sprouting.waitsOn) and its act wasn't pressed or given fresh
// words since its Return (`pressed`, saysOnAct). A link offer comes only
// with the launcher shut, which spends every opening's keys (shutOn), so
// this holds against a press waitsOn can't see.
function takesKeys(waits, pressed, one) {
    return waits && saysOnAct(pressed, one.key, askedOf(one));
}

// The opening a start `how` on the act `key` waits on, answered `now`,
// from `given`, what its Return recorded (`at` its stamp, `keys` and
// `letters` the launcher's keysTaken and lettersAt): what's pressed or
// typed counts from the Return, and the minute's patience from `now`, so
// a slow answer isn't said to be still coming up seconds after it. Its
// `words` and `on`, where it was asked to start, say whether a Return
// later is the same start given again (StartSaid.underWayAgain).
function opening(how, key, given, now) {
    return calledAs({ key, held: how.held, machine: how.machine, since: now, asked: given.at,
        keys: given.keys, letters: given.letters, words: String(given.words ?? ""),
        on: String(given.on ?? "") }, how);
}

// What the machine a start, an opening or a cell left, `one`, is on is said
// as: what the agents daemon's answer to the start says it is called
// (`called`, modules/agents/src/called.rs) where it said so, else its whole
// name, `machine`, which every match and every journal line keeps.
function machineSaid(one) {
    const called = one?.called;
    return typeof called === "string" && called !== "" ? called : String(one?.machine ?? "");
}

// `made` saying what its machine is called where `from` does, and as it
// came where `from` says none: nothing is kept of a name not given.
function calledAs(made, from) {
    const called = from?.called;
    return typeof called === "string" && called !== ""
        ? Object.assign(made, { called }) : made;
}

// `given` (an opening, or Agents.qml's sproutGiven) once the launcher
// shuts: it takes the keys no more, as a reopening needn't move a key and
// Joel has left the act's wait.
function spent(given) {
    return Object.assign({}, given, { keys: -1 });
}

// The `openings` once the launcher shuts, each spent.
function shutOn(openings) {
    return openings.map(spent);
}

// How a start `how` is said at its answer, `given` its Return's record: one
// held to open but answered after the launcher shut (spent) opens no window,
// so it's said as one that shows in Agents once it's up (Sprouting.told's
// unheld), not promised a window that won't come.
function promised(how, given) {
    return how.started === true && how.held !== "" && given.keys === -1
        ? Object.assign({}, how, { held: "" }) : how;
}

// The `openings` whose acts promised a window (not spent, nor said yet to be
// still coming up), each `{ one, how }`, how its act is said once the
// launcher shuts, spending their keys (shutOn): as one that shows in Agents
// once it's up (promised).
function unpromised(openings) {
    return openings.filter(one => one.keys !== -1 && one.late !== true).map(one => ({ one,
        how: promised(calledAs({ started: true, held: one.held, machine: one.machine }, one),
            { keys: -1 }) }));
}

// The opening watching a start `how` no act waits on (one kept, or answered
// late), from `act`, `{ key, asked }` (the act it was asked from and its
// Return, or for one kept a key of its own and none), answered `now`: keys
// -1, so it never takes the keys, and Joel is told when it's up or lost.
// Null for one refused or with no hold to find, which Sprouting.reach tells,
// and for one `openings` already watch.
function watching(openings, how, act, now) {
    if (how.started !== true || how.held === ""
        || openings.some(one => one.held === how.held && one.machine === how.machine)) {
        return null;
    }
    return calledAs({ key: act.key, held: how.held, machine: how.machine, since: now,
        asked: act.asked, keys: -1 }, how);
}

// What a pass tells of starts (`told`, each `{ one, text }`, in order), by
// where Joel sees it: in the foot, `foot`, those he still `waits` on
// (Sprouting.waitsOn), whose foot he's watching; the rest as a notice,
// `notice`, since a late word in the foot would go at his next key, or put
// aside a link offer's foot telling where its words came from.
function toldWhere(told, waits) {
    const where = { foot: [], notice: [] };
    for (const each of told) {
        where[waits(each.one) ? "foot" : "notice"].push(each.text);
    }
    return where;
}

// How a start come up ends, as the journal's line says it after its machine: its cell
// opened where Joel is, taking the keys, or only its address said, on its act and as a
// notice that offers Go To, since he had moved on and nothing may move under him.
const OPENED = "its cell is opened where he is";
const SAID = "its address is said, nothing moved under him";

// The milliseconds in a second, which the line counts in.
const SECOND_MS = 1000;

// The end a start's answer `how` is, for the journal's line, or null where it is none
// yet: one that `goesOn`, asking where with his words kept for the folder he picks, or
// ended by this shell's own patience, which its answer may yet end late; and one started
// held, which ends as its cell stands or is lost.
function endOf(how, goesOn) {
    if (goesOn) {
        return null;
    }
    if (how.started === true) {
        return how.held === "" ? { machine: how.machine, unheld: true } : null;
    }
    return how.unanswered === true ? { unanswered: true } : { why: how.why };
}

// The journal's one line at a start's end, which a count of starts reads by its words
// whatever door asked (the portal's says the same after its own name): how many seconds
// before `now` its Return was (`asked`), then `end`: `{ address, machine, how }` for one
// whose cell stands, `how` OPENED or SAID; `{ machine, minutes }` for one started whose
// cell didn't stand in the minutes watched; `{ machine, unheld }` for one started that
// gave no hold to find its cell by; `{ unanswered }`; else `{ why }`, one not started,
// in the node's words and never Joel's. Its machine's name and the node's why are
// quoted, each a text the shell was handed, and its cell's address stands bare. Null
// where there is no end to say (endOf), or no Return this shell heard to count from,
// as for a start kept that another asked.
function endLine(asked, now, end) {
    if (end === null || typeof asked !== "number") {
        return null;
    }
    const before = `new work asked ${Math.max(0, Math.round((now - asked) / SECOND_MS))} s before`;
    const machine = Presented.quoted(String(end.machine));
    if (typeof end.address === "string") {
        return `${before} is ${end.address} on ${machine}: ${end.how}`;
    }
    if (typeof end.minutes === "number") {
        return `${before} started on ${machine}, but no cell stood in ${end.minutes} min`;
    }
    if (end.unheld === true) {
        return `${before} started on ${machine}, with no hold to find its cell by`;
    }
    if (end.unanswered === true) {
        return `${before} went unanswered, and may yet start`;
    }
    return `${before} wasn't started: ${Presented.quoted(String(end.why))}`;
}

// The word said of `one` come up and left for Go To: "upLater", naming
// it, where it was said late to be still coming up, so Joel knows which
// start it was; else "up".
function upWord(one) {
    return one.late === true ? "upLater" : "up";
}

// Whether `line`, one notify-send printed for the notice saying a start is
// up, says he took its Go To: it prints the name of the act taken, and the
// notice offers only its default, so a click on its card, or Return on it
// among the notices, prints "default"; one that goes untaken prints nothing.
function noticeTaken(line) {
    return String(line ?? "").trim() === "default";
}

// What the foot told once opening `one` takes back the words said of it
// late (its `told`, toldOf's), as its window opens or its up word is
// told: `footed` what's left, and `cleared` the foot it was shown in where
// nothing is left, since sproutShut finds no foot then to clear; else null.
// One never said late has no `told`, which no tell reads, so it takes back
// nothing.
function takenBack(footed, one) {
    const left = footedWithout(footed, one.told);
    const was = footed ?? null;
    return { footed: left, cleared: was !== null && left === null ? was.shown : null };
}
