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

// Whether the walk begins one held with no window: where it comes back
// with none (`back`, as backFor gives it) and a realm holds starts here
// (`holds`), since with no realm nothing holds it and it opens as any
// other. The walk's act, the word said of it and what a joining list is
// told was left all read this, where each read `back.window` its own way
// and the three could part (a council, 2026-12-09).
function comesHeld(back, holds) {
    return holds === true && back?.window === false;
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
    return comesHeld(back, holds) ? "kept" : "realm";
}

// How `walk` has each session it has queued or begun, by id: true where
// it's held with no window, false where it opens one. One queued is read
// as the walk will begin it (comesHeld), one whose folder is looked for
// now (`walk.looking`) the same, and one begun as the walk began it
// (`walk.begunHeld`, which Sessions.qml keeps for those begun with
// none). The table is keyed by ids from outside, so it has no prototype.
// A look that names no session has none had by it: a case over the
// walk's focus stands a look in as an empty list, and a list joining
// that walk threw reading its session's id.
function hadByWalk(walk, holds) {
    const had = Object.create(null);
    for (const id of walk.begun) {
        had[id] = { held: walk.begunHeld[id] === true, queued: false };
    }
    const looked = walk.looking?.one;
    if (looked) {
        had[looked.id] = { held: comesHeld(walk.looking.back, holds), queued: false };
    }
    for (const entry of walk.queue) {
        had[entry.one.id] = { held: comesHeld(entry.back, holds), queued: true };
    }
    return had;
}

// What a list joining a walk leaves behind: those of `more`, its entries,
// that `joined`, the walk's queue with the list joined (Reopening.js's
// queuedOnce), took none of, the walk having queued or begun each already
// (hadByWalk) another way than the list would have. Each is given once,
// as its id and why. "held" and "begunHeld": the walk has it queued, or
// began it, with no window, and this would have opened one. "windowed":
// the queue's opens one, and this was to open none. "begun": the walk
// began it in a window, and this was handed over to open none. Unsaid, a
// hand-over answered "taken" opened a window it asked not to, or none
// where it would have, with nothing in the journal (a council,
// 2026-12-09).
// One the walk began held by that very word leaves nothing, where it was
// said left for any the walk had begun; and with no realm nothing is
// held, where one queued to open none was said to keep a window shut that
// then opened (the council on that change).
function leftByWalk(walk, more, joined, holds) {
    const had = hadByWalk(walk, holds);
    const told = Object.create(null);
    for (const entry of joined.slice(walk.queue.length)) {
        told[entry.one.id] = true;
    }
    const left = [];
    for (const entry of more) {
        const id = entry.one.id;
        const has = had[id];
        if (id in told || has === undefined) {
            continue;
        }
        told[id] = true;
        const none = comesHeld(entry.back, holds);
        if (has.held && !none) {
            left.push({ id, why: has.queued ? "held" : "begunHeld" });
        } else if (!has.held && has.queued && (none || entry.back?.asked === true)) {
            left.push({ id, why: "windowed" });
        } else if (!has.held && entry.back?.asked === true) {
            left.push({ id, why: "begun" });
        }
    }
    return left;
}

// The words that ask `realm`'s node to start a session on another machine
// (Sessions.qml's startOn): on `on`, or wherever the node places it where
// that's empty, loading `quest` where one is named, in `folder`. With
// `folder` empty no folder is named, and the node begins it at the home of
// the machine it lands on.
function elsewhere(realm, on, quest, folder) {
    return ["mycelium", "--realm", realm, "start"]
        .concat(on === "" ? [] : ["--need", `machine=${on}`])
        .concat(folder === "" ? [] : ["--folder", folder], ["--"])
        .concat(quest === "" ? [] : ["env", `QUEST_WORKFLOW_AUTOLOAD_ID=${quest}`], ["pi"]);
}

// What starts the session `id` again with `pi`, the word above: where
// it left off, or under its own id where it was never saved (`fresh`),
// on `model` where its record says one.
function resuming(pi, id, fresh, model) {
    const which = fresh ? "--session-id" : "--session";
    return `${pi} ${which} ${id}${model === "" ? "" : ` --model ${model}`}`;
}

// The same as the words the node is given, each its own, since the node
// runs them as they stand: `pi` here is the path its account names, bare,
// or pi by its name.
function resumingWords(named, id, fresh, model) {
    const path = String(named ?? "");
    return [path === "" ? "pi" : path, fresh ? "--session-id" : "--session", id]
        .concat(model === "" ? [] : ["--model", model]);
}

// What asks `realm`'s node to start `words` held on `machine`, in
// `folder`. Every session the shell begins again is begun so: the node
// sees each start and refuses one for a session a hold already resumes,
// whoever began it, so no log gets two pis whichever of the node and the
// shell begins first after a boot (KP0L6A, 2026-12-10 [b041138e]).
function throughNode(realm, machine, folder, words) {
    return ["mycelium", "--realm", realm, "start", "--need", `machine=${machine}`,
        "--folder", folder, "--"].concat(words);
}

// What lists what `realm` holds on this machine, a JSON record a line.
function holdsAsked(realm) {
    return ["mycelium", "--realm", realm, "holds"];
}

// What a window runs to join what's held here as `held`.
function joining(realm, held) {
    return ["zsh", "-lic", 'exec mycelium --realm "$0" attach "$1"', realm, held];
}

// The hold a session running here is kept in where nothing shows it:
// what Go To would attach, or "" where it has a window, sits in a
// kitty's, or is held by none.
function heldUnjoined(session) {
    const held = session?.held;
    const shown = session?.window || session?.kitty;
    return !shown && typeof held === "string" && held !== "" ? held : "";
}

// The words a hold's command names a session by, as pi takes them.
const SESSION_WORDS = ["--session", "--session-id"];
const SPACES = /\s+/u;
// A quote a shell's script puts about a word, at either end.
const QUOTES = /^["']+|["']+$/gu;

// The hold among `listed` (what holdsAsked prints) whose command resumes
// the session `id`: its own `id`, "" where none does, and `windowed`,
// whether a terminal is joined to it now. A command's words are read one
// by one and, where one is a shell's script, by the words in it, as the
// node reads them (mycelium's src/hold/turn.rs): the word after
// `--session` or `--session-id`, or after either's `=`, names the
// session, by its id or by its log's path, whose file pi names for it
// (`STAMP_ID.jsonl`). Of the 28 holds on Joel's desktop that named a
// session on 10 December 2026, 22 named it by that path, and a read of
// the id alone would have passed each unseen. A line that's no record is
// passed over, and so is a hold `seated` says another session sits in
// (seatedIn): pi moves on to another session inside its one process, and
// its hold's command then names one that runs nowhere, as 13 of his 29
// did that day, which a Reopen must still begin. A hold seating nobody
// yet, as in the moment before its pi says a presence, still counts.
function holdResuming(listed, id, seated) {
    for (const line of String(listed ?? "").split("\n")) {
        const held = recordOf(line);
        const named = typeof held?.id === "string" && held.id !== "" && resumes(held.command, id);
        if (named && [undefined, id].includes(seated?.[held.id])) {
            return { id: held.id, windowed: Number(held.joined) > 0 };
        }
    }
    return { id: "", windowed: false };
}

// Which session sits in each hold here, by the hold's id, as `sessions`,
// the node's own, say it: each one's hold and the id its presence says.
function seatedIn(sessions) {
    const seated = Object.create(null);
    for (const one of sessions) {
        const id = one?.presence?.session;
        if (one?.here === true && typeof one.held === "string" && typeof id === "string") {
            seated[one.held] = id;
        }
    }
    return seated;
}

// Whether `command`, a hold's words, resumes the session `id`.
function resumes(command, id) {
    const words = (Array.isArray(command) ? command : [])
        .reduce((all, word) => all.concat(String(word).split(SPACES)), [])
        .map(word => word.replace(QUOTES, ""));
    return words.some((word, at) => SESSION_WORDS.some(flag => (word === flag
        && names(words[at + 1] ?? "", id))
        || (word.startsWith(`${flag}=`) && names(word.slice(flag.length + 1), id))));
}

// Whether `word`, what a command resumes, is the session `id`: the id
// itself, or a path whose file's name, less what follows its last dot, is
// the id or ends in `_` and the id.
function names(word, id) {
    const file = word.slice(word.lastIndexOf("/") + 1);
    const stem = file.lastIndexOf(".") > 0 ? file.slice(0, file.lastIndexOf(".")) : file;
    return id !== "" && (word === id || stem === id || stem.endsWith(`_${id}`));
}

// `line` as the JSON record it is, or null.
function recordOf(line) {
    try {
        return JSON.parse(line);
    } catch (_noRecord) {
        return null;
    }
}

// How the node refuses a start of a session that stands already: held
// here, live here, coming back, or being started by an ask before this
// one. Its own words (mycelium's src/node/mod.rs), matched as it ends
// or joins them.
const STANDS = /, so it isn't reopened$| is being reopened on /u;

// What the node said of a start asked through it (throughNode's one
// line): `began`, the hold it runs in; `stands`, the node's words where
// the session stands already, which is no failure; or `failed`, why,
// in the node's words or that it didn't answer.
function begunSaid(text) {
    const answer = recordOf(String(text ?? "").trim());
    const begun = answer?.Ok?.Started;
    if (typeof begun?.held === "string" && begun.held !== "") {
        return { began: begun.held };
    }
    const why = typeof answer?.Err === "string" ? answer.Err : "";
    if (STANDS.test(why)) {
        return { stands: why };
    }
    return { failed: why === "" ? "its node didn't answer" : why };
}
