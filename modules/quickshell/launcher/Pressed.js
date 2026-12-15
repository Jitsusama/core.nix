.pragma library
.import "Sprouting.js" as Sprouting

// A press of a row's, as the agents daemon steers one: a session's act, a
// talk, an answer to what it asks and Withdraw on a review it approved. The
// shell alone adds one word to a press as it sends it, `keyed` true, where
// a key of Joel's made it in the launcher. The daemon tells the node the
// launcher pressed a steer only where the ask says so and the shell's main
// process sent it (modules/agents/src/peered.rs's pressed_on), since a walk
// from outside (`qs ipc call launcher run`, `launcher do`) has the shell
// send its acts on the same connection, a talk's words a program chose
// among them, and only the shell knows which it sends. Held here so
// modules/quickshell/tests/pressed.qml reaches it in Qt's own engine.

// The asks that are a press, as the daemon lists them
// (modules/agents/src/acts.rs's PRESSED), which the case holds this to.
const PRESSES = ["pause", "resume", "stop", "close", "wake", "park", "talk", "answer",
    "withdraw-review"];

// Whether an act starting now in `launcher` is a key of his there: his own
// Return, a key of an act's own or his click, never a walk from outside,
// failing closed as a sprout does (Sprouting.fromJoel). It is read as the
// act starts, in the turn that runs it: read in an answer's turn, a walk's
// act would find its walk over and read as his.
function his(launcher) {
    return Sprouting.fromJoel(launcher);
}

// `ask` as it's sent: a press that `own` says a key of his made (true and
// nothing else) says `keyed`, and any other ask says none, whatever it was
// served or given with, so no record and no walk's words say it for him.
function sent(ask, own) {
    if (ask === null || typeof ask !== "object" || Array.isArray(ask)) {
        return ask;
    }
    if (own === true && PRESSES.includes(ask.ask)) {
        return Object.assign({}, ask, { keyed: true });
    }
    if (!("keyed" in ask)) {
        return ask;
    }
    // Qt's engine has no Object.fromEntries.
    const bare = {};
    for (const key of Object.keys(ask)) {
        if (key !== "keyed") {
            bare[key] = ask[key];
        }
    }
    return bare;
}

// What the shell's report says of `ask` as it goes, for a check that
// watches a real key and a real walk: which press, and whether it says a
// key made it; "" for an ask that is no press. Its words are this file's
// own, never the ask's, which a session may have written.
function reported(ask) {
    const press = PRESSES.find(one => one === ask?.ask);
    if (press === undefined) {
        return "";
    }
    return `pressed ${press} ${ask.keyed === true ? "keyed" : "unkeyed"}`;
}
