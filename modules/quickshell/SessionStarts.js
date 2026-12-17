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

// The words that ask `to.realm`'s node to start a session on another machine
// (Sessions.qml's startOn): on `to.on`, or wherever the node places it where
// that's empty, loading `quest` where one is named, in `folder`. With
// `folder` empty no folder is named, and the node begins it at the home of
// the machine it lands on. `chose` is what his start leaves on its pi,
// that he chose its realm (Sessions.qml's chose), one word or none.
function elsewhere(to, quest, folder, chose) {
    const told = (quest === "" ? [] : [`QUEST_WORKFLOW_AUTOLOAD_ID=${quest}`]).concat(chose);
    return ["mycelium", "--realm", to.realm, "start"]
        .concat(to.on === "" ? [] : ["--need", `machine=${to.on}`])
        .concat(folder === "" ? [] : ["--folder", folder], ["--"])
        .concat(told.length > 0 ? ["env"].concat(told) : [], ["pi"]);
}

// What starts the session `id` again with `pi`, the word above: where
// it left off, or under its own id where it was never saved (`fresh`),
// on `model` where its record says one.
function resuming(pi, id, fresh, model) {
    const which = fresh ? "--session-id" : "--session";
    return `${pi} ${which} ${id}${model === "" ? "" : ` --model ${model}`}`;
}

// The same as the words the node is given, each its own: the node hands
// them, each as it stands, to the login shell of the machine's account
// (`$SHELL -lic '... exec "$@"'`), so pi has a login's environment and no
// word is read as a shell's. `pi` here is the path its account names,
// bare, or pi by its name.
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

// Whether `id` may name a hold in mycelium's words and a journal's line:
// a plain word led by a letter or a digit, as a dash would pass for a
// flag. Each comes from outside: a listing, the node's answer, a record.
const HOLD = /^[A-Za-z0-9][A-Za-z0-9._-]*$/u;
function holdNamed(id) {
    return typeof id === "string" && HOLD.test(id);
}

// The hold a session running here is kept in where nothing shows it:
// what Go To would attach, or "" where it has a window, sits in a
// kitty's, or is held by none.
function heldUnjoined(session) {
    const held = session?.held;
    const shown = session?.window || session?.kitty;
    return !shown && holdNamed(held) ? held : "";
}

// The words a hold's command names a session by, as pi takes them.
const SESSION_WORDS = ["--session", "--session-id"];
// The shells whose `-c` takes a script, by their program's file name;
// the flags that hold a `-c`; and, in a script, a word, which what's in
// quotes or after a backslash stays within, and its pieces: what single
// quotes hold as it stands, a letter a backslash keeps, a double quote,
// and a positional parameter. As the node has them.
const SHELLS = ["sh", "bash", "zsh", "dash", "ksh", "mksh"];
const SCRIPT_FLAGS = /^-[A-Za-z]*c[A-Za-z]*$/u;
const SCRIPT_WORD = /(?:[^\s;&|()<>"'\\]|\\.|"(?:[^"\\]|\\.)*"|'[^']*')+/gu;
const SCRIPT_PIECE = /'(?<single>[^']*)'|\\(?<escaped>.)|"|\$\{?(?<at>\d+)\}?/gu;

// The hold among `listed` (what holdsAsked prints) whose command resumes
// the session `id`: its own `id`, "" where none does, and `windowed`,
// whether a terminal is joined to it now. A command's words are read
// whole, and only a shell's script by the words in it, as the node reads
// them (mycelium's src/hold/turn.rs), so a person's words that hold
// `--session` name none and a path with a space stays one: the word after
// `--session` or `--session-id`, or after either's `=`, names the
// session, by its id or by its log's path, whose file pi names for it
// (`STAMP_ID.jsonl`). Of the 28 holds on Joel's desktop that named a
// session on 10 December 2026, 22 named it by that path, and a read of
// the id alone would have passed each unseen. A line that's no record is
// passed over, and so is a hold where `here` says the session doesn't sit
// (sits). One whose own id is no plain word (holdNamed), or is none at
// all, is a hold all the same, said `unnamed` with no id to join, its
// own kept as `said` for the journal alone: nothing is begun beside it,
// and nothing may join it. It is given only where no hold of a plain id
// resumes the session too, wherever each is listed, so one nothing may
// join never hides one a window can.
function holdResuming(listed, id, here) {
    const its = String(listed ?? "").split("\n").map(recordOf)
        .filter(one => one !== null && resumes(one.command, id) && sits(one, id, here));
    const held = its.find(one => holdNamed(one.id));
    if (held !== undefined) {
        return { id: held.id, windowed: Number(held.joined) > 0 };
    }
    return its.length === 0 ? { id: "", windowed: false }
        : { id: "", windowed: false, unnamed: true, said: String(its[0].id ?? "") };
}

// Whether the hold `held`, whose command names the session `id`, is where
// it runs, as `here` says of this machine: `seated`, which session sits
// in each hold (seatedIn), and `hosts`, whether a host here runs a
// session (hostedIn), asked only of a viewer's hold nobody sits in,
// since its answer is read from a host's list on disk: read for every
// hosted session at every listing, the shell stood still for each read
// whether or not a viewer's hold was listed at all. A hold another
// session sits in is not: pi moves on to another session inside its one
// process, and its hold's command then names one that runs nowhere, as
// 13 of Joel's 29 did on 10 December 2026, which a Reopen must still
// begin. One seating nobody yet, as in
// the moment before its pi says a presence, is. A viewer's hold, which
// joins a host's conversation and runs no pi, is only while a host here
// runs that session or the session itself sits in it: its host gone, the
// session runs nowhere, and a Reopen begins it (KP0L6A, 2026-12-10
// [142a9bf5]).
function sits(held, id, here) {
    const seated = here?.seated?.[held.id];
    if (views(held.command)) {
        return seated === id || here?.hosts?.(id) === true;
    }
    return seated === undefined || seated === id;
}

// Whether `command`, a hold's words, is a viewer's: the node's own join
// of a session by its host. The harness's waiting join (host-join.ts
// with `--view`) is none: with no host holding the conversation it runs
// the plain pi its words end in, so its hold is read as a pi's.
function views(command) {
    return Array.isArray(command) && command.includes("attach") && command.includes("--host");
}

// The sessions a host on this machine runs, by id, as `sessions`, the
// node's own, say them, less each whose host's own list says it's gone
// (`listed(owner)`, as Places.hostSays reads it): a presence can outlive
// its session while its host runs on, which the walk calls stale and
// begins as any other (Places.foundHere), so a viewer's hold of it
// mustn't keep that shut. A list unread is believed, as there.
function hostedIn(sessions, listed) {
    return sessions.filter(one => one?.here === true && one.presence?.hosted
        && !hostGone(one.presence, listed))
        .map(one => String(one.presence.session ?? ""));
}
function hostGone(presence, listed) {
    const owner = presence.owner;
    return Boolean(owner?.host)
        && listed(Object.assign({ session: presence.session }, owner)) === "gone";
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
    const given = (Array.isArray(command) ? command : []).map(String);
    const words = given.reduce((all, word, at) => all.concat(isScript(given, at)
        ? scriptWords(word, given.slice(at + 1)) : [word]), []);
    return words.some((word, at) => SESSION_WORDS.some(flag => (word === flag
        && names(words[at + 1] ?? "", id))
        || (word.startsWith(`${flag}=`) && names(word.slice(flag.length + 1), id))));
}

// Whether the word `at` in `command` is a script a shell runs: the one
// after its `-c`, alone or among other flags as `-lic` is, where the
// program those flags follow is a shell. Another program's `-c` takes no
// script, so its next word stays whole.
function isScript(command, at) {
    if (at < 1 || !SCRIPT_FLAGS.test(command[at - 1])) {
        return false;
    }
    const runs = command.slice(0, at - 1).reverse().find(word => !word.startsWith("-")) ?? "";
    return SHELLS.includes(runs.slice(runs.lastIndexOf("/") + 1));
}

// The words of `script`, its quotes off, as the node reads them: what's
// within quotes or after a backslash stays within its word, and each
// positional parameter outside single quotes is what `given` holds
// there, `$0` first, whole. A reading coarser than the node's could
// miss a session it sees, as a log's path with a space would be, and a
// miss, with the node down, is a second pi on that log.
function scriptWords(script, given) {
    return (script.match(SCRIPT_WORD) ?? []).map(word => word.replace(SCRIPT_PIECE,
        (_whole, single, escaped, at) => single ?? escaped ?? positional(given, at)));
}
function positional(given, at) {
    return at === undefined ? "" : given[Number(at)] ?? "";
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
// one (`racing`, whose hold may not be listed yet). Its own words
// (mycelium's src/node/mod.rs), matched as it ends or joins them.
const STANDS = /, so it isn't reopened$| is being reopened on /u;
const RACING = / is being reopened on /u;

// An ask of the node as a journal's line says it: its words up to the
// program's own, which may hold what a session is told.
function askSaid(command) {
    const own = command.indexOf("--");
    return command.slice(0, own < 0 ? command.length : own).join(" ");
}

// How long a start whose ask was ended unanswered is waited on before
// a holder of its own begins it: the node's minute for room (WT3NC4,
// 2026-12-10 [a019d27a]) and its holder's start, from the end of that
// ask, since the shell can't know when within it its words reached the
// node.
const LATE = 75000;

// What such a start does at a look that found no hold of it, its
// listing asked when it had `waited` so long: it "waits" while that is
// short of its wait, since a listing asked before the wait was over may
// not show a hold begun since; it "looks" once more where its wait was
// over and the listing ended `unanswered`, which says nothing of the
// holds, unless it has `looked` so already; and else it "ends", begun by
// a holder of its own. Counted
// by a ticker of the shell's and never by the clock, which is stepped in
// the minutes after a boot: back, and a wait by it would run on; forward,
// and it would end with the node's minute still running.
function lateAt(waited, unanswered, looked) {
    if (waited < LATE) {
        return "waits";
    }
    return unanswered && !looked ? "looks" : "ends";
}

// What the node said of a start of the session `id` asked through it
// (throughNode's one line): `began`, the hold it runs in, "" where its
// yes names none, since a yes of any shape is a pi begun and a second
// would share its log; `stands`, the node's words where the session
// stands already, which is no failure, and only where they open with
// this session's id, so words about another, or a folder's name quoted
// in a refusal, stand for nothing; or `failed`, why, in the node's words
// or that it didn't answer.
function begunSaid(text, id) {
    if (text === null) {
        return { failed: "its node gave no answer in time", late: true };
    }
    const answer = recordOf(String(text ?? "").trim());
    if (answer?.Ok !== undefined && answer.Ok !== null) {
        const held = answer.Ok?.Started?.held;
        return { began: holdNamed(held) ? held : "" };
    }
    const why = typeof answer?.Err === "string" ? answer.Err : "";
    if (why.startsWith(`${id} `) && STANDS.test(why)) {
        return { stands: why, racing: RACING.test(why) };
    }
    if (why !== "") {
        return { failed: why };
    }
    return String(text ?? "").trim() === "" ? { failed: "its node didn't answer" }
        : { failed: "its node didn't answer", unread: true };
}

// The last boot's sessions the shell brings back by itself, once, as it
// first starts in a boot (Sessions.qml's bootBrings says why). `known`
// is what the shell knows: `before`, the boot it noted as it last
// started, "" where it noted none; `boot`, this one; `done`, once it
// has decided; `heard`, whether the node has answered, by which those
// running or parked here are known; `restoring`, the boot the daemon
// restores, which must be the boot noted, and `kept`, its places; `lost`,
// the last boot's sessions, and `counted`, how many the daemon says;
// `rows`, each one's row, whose `gone` says its folder is.
// Null while nothing is decided. Else `go`, each to reopen, opened
// unfocused and told nothing, but one another machine holds, whose join opens
// where he is; or `waits`, why they wait for his press: with no place
// kept, which had a window isn't known, and each would get one.
function bootsOwn(known) {
    const armed = !known.done && known.before !== "" && known.boot !== ""
        && known.before !== known.boot;
    if (!armed || !known.heard || known.restoring !== known.before
        || known.lost.length !== (known.counted ?? 0)) {
        return null;
    }
    if (known.lost.length === 0) {
        return { go: [], waits: "" };
    }
    if (Object.keys(known.kept ?? {}).length === 0) {
        return { go: [], waits: "the boot before this one kept no places" };
    }
    const comes = one => one.machine === undefined && known.rows[one.id]?.gone !== true;
    const unasked = { quiet: true, focused: false, untold: true };
    return { go: known.lost.filter(comes).map(one => Object.assign({}, one, unasked)), waits: "" };
}
