.pragma library
// Which ostiole a Go To turns to a cell with no window of its own on this
// desk (Sessions.qml's goTo; the seam's Go To, modules/agents/contract):
// the one Joel used last, by the desk's own record of when each window
// was used, since he asked to "find agentic work i'm working on and bring
// it up in my ostiole interface" (2026-12-14) and the one he was in last
// is the one he'd reach for. One already on that cell is taken ahead of
// it, so two never show the one cell for a press.
//
// Each ostiole that runs says so in a file of its own under the login's
// runtime folder, `portal/open/PID`, PID its own process: one line, the
// process of the terminal that draws it, a space and the cell it shows,
// with a `-` for either it has none of (modules/portal's stands.rs). A
// window is tied to one only where that can be told, never guessed, as
// the agents daemon ties them (portals.rs): a terminal that draws several
// windows says one process for them all.

// Whether Go To has a window to open on `session` where no ostiole
// shows it, a new ostiole or with none installed its own, read from its
// record alone, so it's known as the press is made: a cell pi's host runs
// is joined by the words its node gives and under a name its id makes
// (`viewer`, "" where it makes none), one this desk holds by its hold,
// and one on another machine by its node's words. No ostiole is
// asked for a cell with none of them: its answer would come after the
// press had been told it went.
function opensOwn(session, viewer) {
    const words = session.attach;
    if (session.presence?.hosted) {
        return viewer !== "" && Array.isArray(words) && words.length > 0;
    }
    if (session.here) {
        return Boolean(session.held);
    }
    return Array.isArray(words) ? words.length > 0 : Boolean(words);
}

// One ostiole's line as Sessions lists the folder: its own process, then
// what its file says. Its parts are read by their place, since Qt's
// engine names none.
const line = /^(\d+) (\d+|-) ([0-9A-Z]+|-)$/;

// The ostioles that say they run in a terminal, each { pid, kitty, cell },
// `cell` "" for one on no cell yet. A line of any other shape is no
// ostiole's, and one that names no terminal has no window to raise.
function open(listing) {
    return String(listing ?? "").split("\n").map(each => line.exec(each))
        .filter(read => read !== null)
        .map(([, pid, kitty, cell]) => ({ pid, kitty, cell: cell === "-" ? "" : cell }))
        .filter(one => one.kitty !== "-");
}

// The ostioles the one address lists (modules/portal/contract, The One
// Address: the ostioles daemon's `window` records), each as `open` gives
// one its file says. A file outlives an ostiole killed outright and any
// program of the login can write one, where the daemon lists only a
// window whose own socket answers it, so what is raised for a press with
// no cell to ask a window for is chosen from these (a council,
// 2026-12-15). One whose terminal says no process has no window to raise.
function listed(records) {
    return (Array.isArray(records) ? records : [])
        .filter(one => one?.kind === "window" && Number.isInteger(one.process)
            && Number.isInteger(one.terminal))
        .map(one => ({ pid: String(one.process), kitty: String(one.terminal),
            cell: typeof one.shows?.address === "string" ? one.shows.address : "" }));
}

// Whether any ostiole the one address lists was typed in or begun since
// `at`, a press of his in milliseconds: each `window` record says when a
// key, press or paste of his last came there, floored to the second, and
// when it began until one does (modules/portal/contract). His keys can
// stay in the one window while he types on, so the focus alone says
// nothing of it (a council, 2026-12-15). Only a touch in a second past
// the press's own counts: one in that second may be the keys he typed
// on his way to the launcher, and read as since, a start pressed fast
// came up behind him. One who types on is caught at his next second.
function usedSince(records, at) {
    const second = Math.floor(at / 1000) * 1000;
    return (Array.isArray(records) ? records : []).some(one => one?.kind === "window"
        && Number.isFinite(one.touched) && one.touched > second);
}

// How long his keys and pointer go unused before the shell is told they
// are still (Still.qml's monitor of a second): a stretch of use is told
// ended that long after its last key.
const STILL_AFTER = 1000;
// How long after a press a key is taken for the press's own: the key he
// pressed with is let go inside it, and read as one since, every start
// he pressed came up behind him.
const PRESS_LETS_GO = 500;

// His keys and pointer as the shell is told of them at `now`, after
// `before`: in use, the stretch he is in begun then (`came`), or still,
// the stretch before ended a monitor's wait ago (`went`).
function touched(before, inUse, now) {
    return inUse
        ? { inUse, came: now, went: before.went }
        : { inUse, came: before.came, went: now - STILL_AFTER };
}

// Whether nothing was ever told of his keys: `touch` as it stands until
// the monitor's first word of them. Not his keys still: read as still,
// a shell whose word of them never came raised every session over
// what he typed in, with every check passing (a council, 2026-12-15).
function unheard(touch) {
    return touch.came === 0 && touch.went === 0;
}

// Whether a key or the pointer of his came since `at`, a press of his,
// as far as `touch` tells at `now`, in whatever window: an ostiole's
// list says nothing of a browser or an editor he types on in, and the
// focus nothing of keys that stay where they were (a council,
// 2026-12-15). Still, the last came as the stretch before ended. In
// use, one came inside the monitor's wait before now, and where that
// reaches back to the press it may be the press's own, so it counts
// only once the stretch began after the press or has outlasted it: a
// session shown within a second and a half of a press made mid-stretch
// is raised (the monitor's second and the letting go), and one who
// types on is caught from then. Nothing heard of them is read as in
// use from before the press, the most that may be so: a session shown
// at once is raised all the same, as his Go To must be, and one that
// comes later is not.
function touchedSince(touch, at, now) {
    const last = touch.inUse || unheard(touch)
        ? Math.max(touch.came, now - STILL_AFTER) : touch.went;
    return last > at + PRESS_LETS_GO;
}

// What `touch` told of his keys at `now`, beside a press at `at`, as
// the journal says it of a session raised: the word a raise went by,
// so one that lands over him tells a rule that read them wrong from
// word of them that never came (a council, 2026-12-15).
function touchSaid(touch, at, now) {
    if (unheard(touch)) {
        return `nothing heard of his keys, ${now - at} ms after the press`;
    }
    const since = touch.inUse ? touch.came : touch.went;
    return `his keys ${touch.inUse ? "in use" : "still"} since ${Math.abs(since - at)} ms `
        + `${since > at ? "after" : "before"} the press`;
}

// What an answer of the one address holds in a list's place: "" for one
// that lists, and for no answer at all, else its error's code, as a daemon
// answers an ask it doesn't take (docs/daemons.md), or "no list". An error
// is not none open: read as an empty list it opened an ostiole beside
// those that ran (a council, 2026-12-15). The code is held to a code's
// shape, since it is said to the journal and the words are a daemon's.
const coded = /^[a-z][a-z-]{0,39}$/;
function unlisted(answer) {
    if (answer === null || answer === undefined || Array.isArray(answer.records)) {
        return "";
    }
    const code = answer.error?.code;
    return typeof code === "string" && coded.test(code) ? code : "no list";
}

// What the one address answered a show (modules/portal/contract, Show), as
// { state, refused }: `state` "shown" or "opening" where a window took it
// and `refused` "", else `state` "" and `refused` its error's code, held
// to a code's shape as a list's is (unlisted), "no answer" for none at
// all and "no word" for any other.
function shown(answer) {
    const state = answer?.shown?.state;
    if (state === "shown" || state === "opening") {
        return { state, refused: "" };
    }
    if (answer === null || answer === undefined) {
        return { state: "", refused: "no answer" };
    }
    const code = answer.error?.code;
    return { state: "", refused: typeof code === "string" && coded.test(code) ? code : "no word" };
}

// `then`, run by the first call alone: an answer and the wait for it each
// end an ask, and whichever comes second finds it ended.
function once(then) {
    let ended = false;
    return answer => {
        if (ended) {
            return;
        }
        ended = true;
        then(answer);
    };
}

// The ostiole `window` draws, among those `running`, or null where none
// can be told. A window the launcher opened one in names the cell it
// opened on (`on`): it is the terminal's one such window, or the one file
// that still says that cell, his having turned no other since. Any other
// is an ostiole's only as his own terminal's one window.
function within(window, windows, running) {
    const says = running.filter(one => one.kitty === window.pid);
    const twins = windows.filter(one => one.pid === window.pid);
    if (window.on !== "") {
        const alone = twins.filter(one => one.on !== "").length === 1;
        const named = alone ? says : says.filter(one => one.cell === window.on);
        return named.length === 1 ? named[0] : null;
    }
    return window.opened === "kitty" && twins.length === 1 && says.length === 1 ? says[0] : null;
}

// The ostiole a Go To on `address` ends in, { pid, window, shows }, or
// null where none is open: `window` the id of the window to raise, and
// `shows` whether it is on that cell already, which asks it nothing.
// `windows` are the desk's, each { id, pid, opened, on, order }, `order`
// greater the later it was used.
function chosen(running, windows, address) {
    const stands = windows.map(window => ({ window, ostiole: within(window, windows, running) }))
        .filter(one => one.ostiole !== null)
        .sort((one, other) => other.window.order - one.window.order);
    const shows = stands.find(one => one.ostiole.cell === address);
    const taken = shows ?? stands[0];
    return taken === undefined ? null
        : { pid: taken.ostiole.pid, window: taken.window.id, shows: shows !== undefined };
}
