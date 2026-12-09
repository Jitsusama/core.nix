.pragma library

// The words that start a session on this machine, as the login shell a
// start runs is given them (Sessions.qml's startWindow, tell and
// resumeWords).

// The machine's pi as a shell's one word: the whole path its account
// names (jitsusama.pi.program, which the shell's unit gives it), quoted
// so nothing in it is read as the shell's own, or `pi` by its name
// where the account names none and the login shell's PATH decides.
// A work machine's toolchain puts a pi of its own on the PATH, and a
// session started by name was that one wherever a folder's shell led
// with it (2026-12-07).
function program(named) {
    const path = String(named ?? "");
    return path === "" ? "pi" : `'${path.split("'").join("'\\''")}'`;
}

// What a start's login shell runs: `command` kept by `realm`'s
// mycelium holder, or, on a machine in no realm, run as it is, untold its
// window's app id. There env runs a plain shell that runs the command's
// words as they stand: given them itself, env read a path holding an
// `=` as a variable to set and ran what came after it, and the login
// shell's own `exec` would run a function of its startup files' by the
// program's name where env looks on the PATH alone.
function kept(realm, command) {
    return realm === "" ? `exec env -u MYCELIUM_APP_ID sh -c 'exec "$@"' sh ${command}`
        : `exec mycelium --realm ${realm} holds add -- ${command}`;
}

// What tries whether the pi at `path` can be run: a file there this
// account may run, and no folder, which the same test alone would pass.
function trying(path) {
    return ["sh", "-c", '[ -f "$1" ] && [ -x "$1" ]', "tried", String(path ?? "")];
}

// What the shell's journal says of the pi its sessions start: as it
// starts, which one, and, once the path named was tried (`runs` false),
// that it can't be run, so each start that runs it will fail. It never
// starts pi by name in a named one's place: that pi is whichever the
// folder's PATH leads with, the fault a name mends.
function said(named, runs) {
    const path = String(named ?? "");
    if (path === "") {
        return "sessions: each starts pi by its name, no path being told";
    }
    return runs === false
        ? `sessions: the pi this machine names, ${path}, is no file this account can run, `
            + "so each start that runs it will fail"
        : `sessions: each starts ${path}`;
}

// Whether a hand-over asks that its session open no window: only the
// word `"window": false` itself, so one that leaves it out, or says it
// as text or a number, opens a window as every hand-over did before the
// word was. The portal's u hands back a cell closed there so: Joel lives
// in the portal's one window, where a window of the session's own was
// one more to find and close (2026-12-09).
function opensNone(handed) {
    return handed?.window === false;
}

// `one` with no word to open none on it, for the two ways an entry reaches
// the walk that the word isn't for. One never saved goes to its decider,
// which hands it back to the walk when it keeps it out of a host: with the
// word still on it, it was begun held with no window after the journal had
// said the word was left. And one of the restore list's comes whole from a
// file the daemon serves, where a field of this name would have asked for
// no window with no hand-over behind it (a council, 2026-12-09).
function wordLeft(one) {
    return Object.assign({}, one, { windowless: false });
}

// How `one` comes back: held with no window where its hand-over asked
// for none (`windowless`, as Sessions.qml's handedOver keeps it), said
// as `asked` so the journal says whose word it was, whatever place was
// kept for it; else as `otherwise`, the walk's own reading
// (Reopening.broughtBack), says.
function backFor(one, otherwise) {
    return one?.windowless === true ? { window: false, home: true, asked: true } : otherwise;
}

// What becomes of a hand-over's word to open no window (`back.asked`) as
// the walk takes its session up, `found` being how it's found here
// (Places.foundHere's `as`) and `holds` whether a realm holds starts here:
// "kept" where it's begun held with none; "parked" where it's parked here
// and woken as it is, its window with it; "realm" where no realm holds
// it, so it opens as any other does; and "" with no word given. It's
// read for one the walk goes on to wake or to begin, never for one it
// leaves alone. The middle two were left unsaid, a window opening behind
// a hand-over that was answered "taken" with nothing in the journal to
// say why (a council, 2026-12-09).
function wordBecomes(back, found, holds) {
    if (back?.asked !== true) {
        return "";
    }
    if (found === "parked") {
        return "parked";
    }
    return holds ? "kept" : "realm";
}

// What a list joining a walk leaves behind: those of `more`, its entries,
// that `joined`, the walk's queue with the list joined (Reopening.js's
// queuedOnce), took none of, the walk having queued or begun each already,
// and that asked of their window what the walk won't do. Each is given as
// its id and why: "held", the queue's own entry opens no window and this
// one asked for one; "windowed", the queue's opens one and this was to
// open none; "begun", the walk began it already and this was handed over
// to open none. Unsaid, a hand-over answered "taken" opened a window it
// asked not to, or none where one was asked, with nothing in the journal
// (the same council). The table is keyed by ids from outside, so it has
// no prototype.
function leftByWalk(queue, more, joined) {
    const held = Object.create(null);
    for (const entry of queue) {
        held[entry.one.id] = entry.back?.window === false;
    }
    const left = [];
    for (const entry of more.filter(one => !joined.includes(one))) {
        const id = entry.one.id;
        if (!(id in held)) {
            if (entry.back?.asked === true) {
                left.push({ id, why: "begun" });
            }
        } else if (held[id] !== (entry.back?.window === false)) {
            left.push({ id, why: held[id] ? "held" : "windowed" });
        }
    }
    return left;
}

// What starts the session `id` again with `pi`, the word above: where
// it left off, or under its own id where it was never saved (`fresh`),
// on `model` where its record says one.
function resuming(pi, id, fresh, model) {
    const which = fresh ? "--session-id" : "--session";
    return `${pi} ${which} ${id}${model === "" ? "" : ` --model ${model}`}`;
}
