// The session work's journal lines whose outside words no rule upstream
// holds to a plain word's letters, each built whole here, where the places
// cases hold each line whole; that Sessions.qml says it through these is
// held only where a case hears it said. A word from a presence, a
// hand-over, a give-up or a file is said through Viewers.js, so no line
// end or hidden mark in it can forge a line of its own, and no id on
// these lines is bare past what's shown. The lines saying an id held
// upstream (Reopening.plainId, aViewersName and the walk's wordable)
// still say it bare, uncut.
.pragma library
.import "Viewers.js" as Viewers

// A realm file naming no realm, which starts every session unheld.
function realmUnnamed(realm, shown) {
    return `sessions: the realm file says ${Viewers.wordsSaid(realm, shown)}, `
        + "which names no realm, so sessions start unheld";
}

// A handed-over session whose folder is gone, the folder quoted whole up
// to `folderShown`.
function folderGone(id, cwd, shown, folderShown) {
    return `sessions: ${Viewers.idSaid(id, shown)} not reopened, `
        + `since its folder, ${Viewers.wordsSaid(cwd, folderShown)}, is gone`;
}

// A hosted session reopened since the host its presence names doesn't
// list it.
function presenceStale(id, host, shown) {
    return `sessions: ${Viewers.idSaid(id, shown)}'s hosted presence is stale, `
        + `since ${Viewers.idSaid(host, shown)} doesn't list it, so it's reopened`;
}

// A viewer's give-up with a cause the shell doesn't know.
function causeUnknown(named, cause, shown) {
    return `sessions: ${Viewers.idSaid(named, shown)}'s give-up gave a cause it doesn't `
        + `know, ${Viewers.wordsSaid(cause, shown)}, so it's taken as untaken`;
}

// A viewer's give-up heard a second time with no cause.
function causeHeardAgain(named, shown) {
    return `sessions: ${Viewers.idSaid(named, shown)}'s give-up heard again without its `
        + "cause, taken once";
}

// The sessions left off what waits on Joel as they go out of his reach,
// or back on as they come into it, by address, as lines of ADDRESSES_SAID
// each: a realm's presences set how many there are, and a line past what
// the journal takes whole is split where their words are, while every one
// is still said, since the lines are what tells a far want left off from
// one never asked. When there's more than one, each says which it is of
// how many.
const ADDRESSES_SAID = 20;
function addressLines(saying, addresses, shown) {
    const lines = [];
    for (let first = 0; first < addresses.length; first += ADDRESSES_SAID) {
        lines.push(addresses.slice(first, first + ADDRESSES_SAID)
            .map(address => Viewers.idSaid(address, shown)).join(" "));
    }
    return lines.map((line, at) => `${saying}${line}`
        + (lines.length > 1 ? ` (${at + 1} of ${lines.length})` : ""));
}
function leftOff(addresses, shown) {
    return addressLines("sessions: left off what waits on Joel, out of his reach: ",
        addresses, shown);
}
function noLongerLeftOff(addresses, shown) {
    return addressLines("sessions: no longer left off what waits on Joel: ", addresses, shown);
}
// The watch that tells which asks the agents daemon holds an answer of the person's to
// (Sessions.qml's answersHeld) refused, as a daemon from before that record refuses it:
// from then no ask is left out for being answered, and nothing else would say why one
// stood again as its machine came back. `answer` is what that watch was told, and the
// line is "" for any telling but a refusal; the daemon's own words are said quoted, its
// code where it gives none. The watch is sent once a connection, so it is said once.
// Its opening, to the first comma, is kept whole on one line here, so that what reads
// the journal for it can be given those words as they stand.
function answersHeldUnwatched(answer, shown) {
    const error = answer?.id === "all" ? answer.error : undefined;
    if (error === undefined || error === null)
        return "";
    return "sessions: the agents daemon refused the watch of the asks it holds an answer to"
        + ", so until a daemon that serves it starts, an ask the person answered may wait "
        + "on them again while its session has yet to take the answer: "
        + Viewers.wordsSaid(String(error.message || error.code || ""), shown);
}
// A want that keeps its place while its machine's link is made again (Sessions.qml's
// notReached), said as it begins to and as it no longer does, back in reach or left off.
function keptThrough(addresses, shown) {
    return addressLines("sessions: kept in what waits on Joel, its machine's link being made "
        + "again: ", addresses, shown);
}
function keptNoLonger(addresses, shown) {
    return addressLines("sessions: kept so no longer, in reach again or its minute over: ",
        addresses, shown);
}
// A session with a thing asked beside its first that rides so (Sessions.qml's
// riddenBeside), said as that begins and as it ends: its first may ride nothing, a look
// to read or one he put off, and then no line above says a row of it stood. It says the
// thing rides, not that a row is kept: For You gives a look raised beside no row, and
// the ride ends as he answers it or puts it off too, so the ending names no cause.
function ridesBeside(addresses, shown) {
    return addressLines("sessions: what it asks beside its first rides its machine's link "
        + "being made again: ", addresses, shown);
}
function ridesBesideNoLonger(addresses, shown) {
    return addressLines("sessions: what it asks beside its first rides no longer: ",
        addresses, shown);
}

// What of a session's record's `env` it's started with again (Sessions's
// startedWith): each name in `passed` whose value is a plain word, as
// NAME=value, the fence as fenceAgain says, and the journal line saying
// what was left out and how the fence came back, or "" when nothing was
// left out and the fence came back as it ran. The names left out come
// from the record as the harness wrote it, so the line says them quoted
// (wordsSaid), cut at `shown`. Those `passed` names are always said,
// first, so one that didn't survive is never hidden; of the rest, the
// first NAMES_SAID and how many more, so a record of many can't make one
// line past what the journal takes whole. An env that's no object names
// only itself, said as its JSON. No env at all starts it as main always
// has, with nothing passed on.
const PLAIN_VALUE = /^[A-Za-z0-9._-]+$/u;
const NAMES_SAID = 5;
const FENCE = "PI_SANDBOX";
function startedAgain(id, given, passed, shown) {
    if (given === undefined || given === null) {
        return { kept: [], said: "" };
    }
    const object = typeof given === "object" && !Array.isArray(given);
    const names = object ? Object.keys(given) : [given];
    const fencing = passed.includes(FENCE);
    const own = name => fencing && name === FENCE;
    const plain = passed.filter(name => !own(name) && object && names.includes(name)
        && typeof given[name] === "string" && PLAIN_VALUE.test(given[name]));
    const fence = fencing ? fenceAgain(given, shown) : { kept: [], as: "" };
    // An env that's no object is named whole, even one that's the fence's
    // own name, since it's what couldn't say its fence.
    const left = names.filter(name => !((object && own(name)) || plain.includes(name)));
    const others = left.filter(name => !passed.includes(name));
    const named = left.filter(name => passed.includes(name)).concat(others.slice(0, NAMES_SAID))
        .map(name => Viewers.wordsSaid(name, shown));
    const more = others.length > NAMES_SAID ? ` and ${others.length - NAMES_SAID} more` : "";
    const since = passed.length === 0 ? "since none of it is passed on"
        : `since only ${passed.join(" and ")}, each a plain word, are passed on`;
    const parts = [
        left.length === 0 ? ""
            : `started without ${named.join(", ")}${more} from its record, ${since}`,
        fence.as === "" ? "" : `starts ${fence.as}`,
    ].filter(part => part !== "");
    const keptOf = name => (plain.includes(name) ? [`${name}=${given[name]}`] : []);
    const kept = passed.reduce((all, name) => all.concat(own(name) ? fence.kept : keptOf(name)),
        []);
    const said = parts.length === 0 ? ""
        : `sessions: ${Viewers.idSaid(id, shown)} ${parts.join("; it ")}`;
    return { kept, said };
}

// What a record's fence comes back as, by what the harness made of the
// value it ran with, so it never comes back looser than it ran. The
// harness's fence-stage.ts askedSandbox reads it exactly, by three words:
//     const asked = given.trim();
//     if (asked === OFF) return {};
//     if (names.known.includes(asked)) return { name: asked };
// with fence and strict known, and any other string read as the fence.
// So fence and strict come back as they are; off, which no pi it starts
// is ever given (its withoutOff, ISXEG8 [8599528b]), is left out, so it
// starts as a fresh session would; and any other string comes back as
// the fence. It's trimmed by ECMAScript's own white space, as the harness
// trims it, since Qt's engine's trim takes U+0085 too and would make an
// off of a value the harness ran fenced; walked in from each end a unit
// at a time, so a long run of white space inside a value costs no more
// than its length. An env that's no object, or a fence that's no string,
// which no process's environment holds, can't say what it ran with, so
// it comes back strict, the one never looser, its line naming the value;
// one naming no fence ran with none asked, and is started so again.
const FENCES = ["fence", "strict"];
const OFF = "off";
const SPACE = new RegExp("^[\\t\\n\\v\\f\\r \\u00a0\\u1680\\u2000-\\u200a"
    + "\\u2028\\u2029\\u202f\\u205f\\u3000\\ufeff]$", "u");
const STRICTLY = { kept: [`${FENCE}=strict`],
    as: "under the strict fence, as its record's env can't say its fence" };
// A value with the white space at each end taken off, every unit of it
// in the plane SPACE's are, so a unit at a time judges each whole.
function trimmed(value) {
    let from = 0;
    let to = value.length;
    while (from < to && SPACE.test(value.charAt(from))) {
        from += 1;
    }
    while (to > from && SPACE.test(value.charAt(to - 1))) {
        to -= 1;
    }
    return value.slice(from, to);
}
function fenceAgain(given, shown) {
    if (typeof given !== "object" || Array.isArray(given)) {
        return STRICTLY;
    }
    if (!Object.keys(given).includes(FENCE)) {
        return { kept: [], as: "" };
    }
    const value = given[FENCE];
    if (typeof value !== "string") {
        return { kept: STRICTLY.kept, as: "under the strict fence, as its record's "
            + `${FENCE}, ${Viewers.wordsSaid(value, shown)}, is no text` };
    }
    const asked = trimmed(value);
    if (FENCES.includes(asked)) {
        return { kept: [`${FENCE}=${asked}`], as: "" };
    }
    if (asked === OFF) {
        return { kept: [], as: `as a fresh session would, since ${FENCE}=off is never `
            + "what one is started with" };
    }
    const read = Viewers.wordsSaid(value, shown);
    return { kept: [`${FENCE}=fence`],
        as: `under the fence, as the harness read its ${FENCE}, ${read}` };
}

// The asks a reopened session's landing was still behind as its wait
// ended, in the order niri carries them out: a window by its id, or a
// screen's empty workspace, come home with no window (a null ask).
function behindSaid(asks) {
    return asks.map(ask => (ask === null ? "an empty workspace" : `window ${Number(ask)}`))
        .join(" and ");
}

// A reopened session's landing never told focused as its wait ended, with
// the asks it was still behind, as niri telling it later is taken for
// Joel's move.
function placeUntold(id, asks, shown) {
    const behind = asks.length > 0 ? `, behind ${behindSaid(asks)}` : "";
    return `sessions: ${Viewers.idSaid(id, shown)}'s place not told focused as its wait `
        + `ended${behind}`;
}

// The kind of want a session's presence names, or "a want" where it
// names none, as a line of its bell says it.
function wantSaid(kind, shown) {
    return (kind ?? null) === null ? "a want" : Viewers.idSaid(kind, shown);
}

// The want bell rung for a session, with the kind of want its presence
// names.
function wantBellRung(address, kind, shown) {
    return `sessions: rang the want bell for ${Viewers.idSaid(address, shown)} `
        + `(${wantSaid(kind, shown)})`;
}

// Whether Joel's desktop marks him away from it, by the realm's machines
// as the node holds them: only the word "away" on this machine's own
// record (`here_mark`, which the node reads from the file the harness
// writes as he leaves and is back) says so. A record with no mark, as a
// node told of no file or one too old to say keeps it, a word it doesn't
// know, or no record of this machine is him here for all the shell knows.
function markedAway(records, machine) {
    return awayMark(records, machine) !== null;
}

// The mark that says so, as its record bears it, or null where none
// does.
function awayMark(records, machine) {
    const away = records.find(record => (record?.here === true
        || (machine !== "" && record?.name === machine))
        && record?.here_mark?.mark === "away");
    return away === undefined ? null : away.here_mark;
}

// The first moment a mark's time may be: 1 January 2020, UTC, in
// milliseconds, before any mark was written. A time carried in seconds,
// or a file's time set back to nought and a little, reads below it.
const MARKED_FROM = 1577836800000;

// When he was marked away, in milliseconds: when the mark's word was
// said, which its file's time is set to and the node carries as
// `written`. 0 where nothing marks him away, or the mark bears no time
// that is one, so what says since when says nothing rather than a day
// in 1970 (a council, 2026-12-12).
function markedSince(records, machine) {
    const written = awayMark(records, machine)?.written;
    return Number.isFinite(written) && written >= MARKED_FROM ? written : 0;
}

// What becomes of a want's bell: "rung"; "held" while he's marked away,
// since it rang twice in his sleep on 2026-12-10 with nobody to hear it;
// "locked" while his screen is, and "stilled" once his keys have been
// still an hour (`shell`, shellSays' word: the lock as the shell holds
// it, then Still.qml's `gone`, nothing typed or moved for an hour
// whatever keeps the screen awake, carried over a restart of the shell,
// until his next key); "hushed" while notices are held (`quiet`,
// Quiet.qml's `on`), as they are for as long as a call shares the
// screen; or "" where no sound is set, which says nothing. Hushed, it
// said nothing either, so two wants that came in a call with him at his
// desk read in the journal as two rings lost (2026-12-11, 18:02Z and
// 18:06Z). The mark alone was asked, and it says only
// that he told a session of this machine he was leaving: on 2026-12-11 it
// read "here", unwritten for fifteen hours, and the bell rang at 06:25Z
// with his keys long still, against his "when i am away it should be
// silenced" (2026-12-10). Ten still minutes held it from then, which
// silenced a bell he'd have heard from across the room, until he named
// the hour (2026-12-11: "i am fine if our logic for away gets extended,
// any time i do not interface with the computer for an hour"). One held
// is never rung later: For You lists
// what gathered, and a bell for each as he sits down is the ringing he
// asked to be rid of.
//
// The lock is a silence he named himself (2026-12-11: "my machine being
// locked would be another example. under any of those we should be
// silent"). Until then a screen he locked under ten minutes ago left the
// shell saying him here, and the bell rang at a lock.
//
// What that leaves open, both ways: he may sit in the room an hour with
// his keys still, and the bell that would have called him over stays
// silent; and where something keeps the screen unlocked, it rings to an
// empty room for the hour after his last key.
function wantBell(sound, quiet, away, shell) {
    if (sound === "") {
        return "";
    }
    if (quiet) {
        return "hushed";
    }
    if (away) {
        return "held";
    }
    if (shell === "locked") {
        return "locked";
    }
    return shell === "still" ? "stilled" : "rung";
}

// What the shell itself says of him, for the bell: "locked" while the
// lock is asked for or up, which is certain, ahead of "still" once his
// keys have been an hour, which is a reading; or "" where it says him
// here.
function shellSays(locked, still) {
    if (locked) {
        return "locked";
    }
    return still ? "still" : "";
}

// Why a sound was held, by what became of it (wantBell, or "called" by
// WantRaisings.js's wantBellInCall), as its line ends: the mark's words
// first, as before the shell's own away held one too, so a count of
// either reads the journal apart; held notices' own; the lock's; a call's.
function heldSince(bell) {
    if (bell === "called") {
        return "since a call is on";
    }
    if (bell === "hushed") {
        return "since notices are held";
    }
    if (bell === "locked") {
        return "since his screen is locked";
    }
    return bell === "stilled" ? "since his desktop's keys have been still"
        : "since his desktop marks him away";
}

// The want bell held for a session, said as one rung is, so the journal
// counts what asked for him while he was gone, and by which away
// (`bell`, wantBell's word, the mark's where none is given).
function wantBellHeld(address, kind, shown, bell) {
    return `sessions: held the want bell for ${Viewers.idSaid(address, shown)} `
        + `(${wantSaid(kind, shown)}), ${heldSince(bell)}`;
}

// Why a want the daemon says rings rang for nothing here, by the shell's word.
const UNRUNG = {
    "put off": "since he put its ask off",
    "put off, last": "since he put its ask off, the last line said for that ask",
    shown: "since the window with his keys shows it",
    beneath: "since an ask raised after it was heard first",
    again: "since its session, started again, said again an ask heard before",
};

// The want bell not rung for a session whose want the daemon says rings,
// said as one rung is, with why: he put its ask off (`why` "put off",
// and "put off, last" for the last of the few lines said for one ask,
// WantRaisings.js's wantHushed), the window with his keys shows it
// ("shown"), it came up from beneath an ask heard before it ("beneath")
// or a later start of its session said it again ("again", both
// WantRaisings.js's). Without it a want that asked for him and made no
// sound left no line, and a bell that failed read as one kept quiet on
// purpose. A want of no kind is "a want".
function wantBellUnrung(address, kind, shown, why) {
    return `sessions: rang no want bell for ${Viewers.idSaid(address, shown)} `
        + `(${wantSaid((kind ?? "") === "" ? null : kind, shown)}), `
        + (UNRUNG[why] ?? UNRUNG["put off"]);
}

// Whether a want is an answer Joel didn't wait for: a reply to a line he
// wrote that landed where no window showed it, which the harness files
// as a want of its own and marks (`answer`). Read only where it is
// exactly true, so a harness that says none, or anything else there,
// asks as it always did, and only on a question, the one kind the
// harness marks: a presence is its session's own to write, and the mark
// on an ask for his yes would sound that softer, the one mix-up the two
// sounds are there to end.
function answers(wants) {
    return wants?.answer === true && wants?.kind === "question";
}

// The want a bell is for, as its session's presence says it, its mark
// believed only where the presence speaks of the very want that rang,
// by its stamp (`since`, the daemon's record's): what rings is the
// daemon's record and the mark is the presence's, two feeds read apart,
// and an answer's mark still standing as the ask raised over it rings
// would sound that ask softer. Where the two differ it rings as an ask
// does, the side to err on.
function wantRung(wants, since) {
    if ((wants ?? null) === null || wants.since === since) {
        return wants;
    }
    return Object.assign({}, wants, { answer: false });
}

// What a session's presence says of one thing it asks him, as the bell
// takes them (WantsLeft.js's everyAsked): of what it leads with, its
// `wants` where that bears the thing's stamp; of one standing beside
// that, the one it lists as his with that thing's stamp and kind
// (`wanting`); and where it says no such, as when the daemon's record is
// a pace ahead of the presence read here, the thing's own kind and stamp
// alone, which sounds as an ask does. The record rang and the presence
// read here still said no want, or the one before, so the bell's line
// named no kind, "(a want)", or another's (his desktop, 18 of 443 ring
// lines from 4 to 12 December). A thing that says no kind is left to the
// presence, as ever.
function wantStood(presence, thing) {
    const asked = { kind: thing?.wants, since: thing?.since };
    if (thing?.beside !== true) {
        const leads = presence?.wants ?? null;
        const behind = leads === null || leads.since !== asked.since;
        return behind && typeof asked.kind === "string" ? asked : presence?.wants;
    }
    const standing = Array.isArray(presence?.wanting) ? presence.wanting : [];
    return standing.find(one => one?.forPerson === true && one.since === asked.since
        && one.kind === asked.kind) ?? asked;
}

// The sound a new want makes, of those the machine sets (`sounds`): the
// bell, or for an answer he didn't wait for its own softer one, since it
// asks only to be read and rang as a call does (Joel, 2026-12-11: "softer
// sound makes sense, and a slightly different one"). "" where the
// machine sets none for it.
function wantSound(wants, sounds) {
    return String((answers(wants) ? sounds?.answered : sounds?.wants) ?? "");
}

// What the journal says of a new want's sound, `bell` being what became
// of it (wantBell): an answer's by its own words, so the two sounds are
// counted apart, and "" where nothing became of it. It says whose place
// the sound took and not how it sounds, which is the machine's to set.
function wantSounded(bell, address, wants, shown) {
    if (bell === "") {
        return "";
    }
    const held = bell !== "rung";
    if (!answers(wants)) {
        return held ? wantBellHeld(address, wants?.kind, shown, bell)
            : wantBellRung(address, wants?.kind, shown);
    }
    const whose = Viewers.idSaid(address, shown);
    return held ? `sessions: held the answer's sound for ${whose}, ${heldSince(bell)}`
        : `sessions: sounded an answer for ${whose}, in the want bell's place`;
}

// One begun held with no window, and whose word that was: its
// hand-over's (`asked`), or the boot's, which kept no window for it.
function heldWithout(id, asked, shown) {
    return `sessions: reopening ${Viewers.idSaid(id, shown)} without a window, `
        + (asked ? "since it was handed over to open none" : "since the boot kept none for it");
}

// One never saved, handed over to open no window: its decider still
// says where it starts, in a host or a window, so the word is said left.
function freshDecides(id, shown) {
    return `sessions: ${Viewers.idSaid(id, shown)} was handed over to open no window, but it `
        + "was never saved, so its decider says where it starts";
}

// A hand-over's word to open no window, left for `why`, the shell's own:
// "parked", its session parked here and woken as it is, or "realm", no
// realm here to hold it in (SessionStarts.js's wordBecomes).
function wordUnkept(id, why, shown) {
    return `sessions: ${Viewers.idSaid(id, shown)} was handed over to open no window, but `
        + (why === "parked" ? "it's parked here, so it's woken as it is, its window with it"
            : "no realm here holds it, so it opens one");
}

// One of a list joining the walk that the walk queued or began already
// another way, so what the list asked of its window is left, for `why`,
// the shell's own (SessionStarts.js's leftByWalk). One the walk holds with
// no window is said as one that would have opened one, never as asked for
// in one: a hand-over with no word of a window asks nothing of it, and it
// was said to have (a council, 2026-12-09).
function walkLeaves(id, why, shown) {
    const said = Viewers.idSaid(id, shown);
    if (why === "held" || why === "begunHeld") {
        return `sessions: ${said} would have opened a window, but `
            + (why === "held" ? "it's queued to reopen with" : "this walk began it with")
            + " none already, so it opens none";
    }
    if (why === "windowed") {
        return `sessions: ${said} was to open no window, but it's queued to reopen in one `
            + "already, so that's left";
    }
    return `sessions: ${said} was handed over to open no window, but this walk began it `
        + "already, so that's left";
}

// A viewer no kitty took, waited on no more, for the shell's own `why`,
// one of its fixed sayings, never an outside word, which is said bare.
function viewerGivenUp(id, why, shown) {
    return `sessions: ${Viewers.idSaid(id, shown)}'s viewer waited on no more, as ${why}`;
}
