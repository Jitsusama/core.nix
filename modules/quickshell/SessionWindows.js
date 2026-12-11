.pragma library
// What Sessions.qml keeps of niri's windows, as the windows daemon
// (modules/windows) serves them ready, each a record saying its id, the
// process drawing it (`pid`), the app id it opened with (`opened`) and
// where it sits (`workspace`, `column`, `down`). Sessions finds each
// session's window among them, so only a change to one of those makes its
// lists again: a retitle, the keys leaving a window or coming to it,
// changes none, and is passed over. When a window was last used
// (`order`) is read from the daemon's record as it stands, only where the
// sessions are shown or a place is picked (Sessions.qml's inUse), so the
// focus moving, while the launcher is shut above all, makes nothing.

// The fields Sessions reads of a window.
const read = ["id", "pid", "opened", "workspace", "column", "down"];

// Whether a window's record differs from the one kept in what Sessions
// reads of it, or wasn't kept.
function moved(kept, record) {
    return !kept || read.some(field => kept[field] !== record[field]);
}

// The windows by the process drawing them, and by the app id each opened
// with, oldest first, as niri lists them. Kept with no prototype, since
// any program names its own app id: one opened as "constructor" found
// the function every object inherits, and threw on it, so no window that
// came or went after it was ever indexed.
function indexed(records) {
    const pids = Object.create(null);
    const opened = Object.create(null);
    for (const record of records.slice().sort((a, b) => a.id - b.id)) {
        if (record.pid) {
            pids[record.pid] = (pids[record.pid] ?? []).concat([record]);
        }
        const app = String(record.opened);
        opened[app] = (opened[app] ?? []).concat([record]);
    }
    return { pids, opened };
}

// The window an app id names among those opened with it: the one, or of
// several, the one drawn by the session's own kitty (`pid`). Old spawns
// share small numbers, so pi-spawned.1 named four windows of four kittys
// (2QZBX9, 2026-11-11), and the oldest was another session's; one that
// can't be told apart names none rather than the wrong one.
function named(windows, pid) {
    if (windows.length === 1) {
        return windows[0];
    }
    const drawn = pid ? windows.filter(window => String(window.pid) === String(pid)) : [];
    return drawn.length === 1 ? drawn[0] : null;
}

// What a portal's file says its window shows (the portal is asked for one
// line, whole: the cell it shows now, a space, its own pid and the line's
// end), as `{ cell, pid }`, or null for anything else, two lines, a line
// that doesn't end or a pid of no digits among them: a line cut short
// names a low pid that nearly always runs, and a pid that is a word would
// be read as a path. A pid is seven figures at most, the kernel counting
// to 4194304, so a longer one is no line and none is said back at length.
// Whether the cell has an address's shape is its reader's to say, where
// that shape is kept (Sessions.qml's focusCell).
const LINE = /^(?<cell>\S+) (?<pid>[1-9]\d{0,6})\n$/u;
function shown(text) {
    const said = LINE.exec(String(text ?? ""));
    return said === null ? null : { cell: said[1], pid: said[2] };
}

// Why a portal's file that says something isn't believed, for the journal,
// as its `kind` and the words said of it (`why`): `said` its line as shown
// reads it, `comm` what the kernel names the program under its pid, or ""
// for none, and `portals` whether that is a portal's name. The line's own
// words are any program's, so none is repeated but a pid, which is seven
// figures at most, and the kernel's name, which its program chooses, less
// the line end the kernel adds and with all but plain characters as
// question marks: a name that nearly is the portal's shows how it differs,
// and one holding a line end writes no second line under the shell's name.
const UNPLAIN = /[^A-Za-z0-9._-]/gu;
const ENDS = /\n$/u;
function disbelieved(said, comm, portals) {
    if (said === null) {
        return { kind: "line",
            why: "isn't believed, its line being no cell, a space, a pid and its end" };
    }
    if (comm === "") {
        return { kind: "gone", why: `isn't believed, pid ${said.pid} running no program` };
    }
    if (portals) {
        return { kind: "cell", why: "isn't believed, its cell being no address" };
    }
    const name = comm.replace(ENDS, "").replace(UNPLAIN, "?");
    const running = name === "" ? "a program of no name" : name;
    return { kind: "program",
        why: `isn't believed, pid ${said.pid} running ${running}, no portal` };
}

// How many lines the journal is given of one portal's file while the shell
// runs: a file rewritten wrongly and rightly in turn is said that often
// and no more, the last saying until when.
const TOLD_MOST = 8;

// What is kept of one file's lines to the journal (`kept`, or undefined
// for none yet) once it is disbelieved for a reason of `kind`, and what
// its line ends with (`says`), null for no line: each kind is said once
// until the file is next read believed or empty, whatever pid or name its words
// carry, so two reasons taking turns are two lines and not one an ask; and
// the last line the file is given says it is the last.
function told(kept, kind) {
    const was = kept ?? { kinds: [], lines: 0 };
    if (was.kinds.includes(kind) || was.lines >= TOLD_MOST) {
        return { kept: was, says: null };
    }
    const lines = was.lines + 1;
    return { kept: { kinds: was.kinds.concat([kind]), lines },
        says: lines === TOLD_MOST
            ? "; no more is said of this file until the shell starts again" : "" };
}

// What is kept of a file's lines once it is read believed or empty: its
// count, so a reason that comes back after is said again.
function believed(kept) {
    return { kinds: [], lines: kept.lines };
}

// Why no portal's file is read for a window (Sessions.qml's portalFile),
// in words for the line under a bell: `portals` whether it is named as
// one the launcher opened, `classed` whether it was opened under a
// session's class, `pid` the one niri says draws it and `kitty` the
// sessions' terminal's as its asker took it, "" for unread. One named a
// portal's lands here only by that pid, unread or another's, which
// reads otherwise as any window of a session's and was the one road a
// bell for a cell on his screen could take unsaid.
function unread(portals, classed, pid, kitty) {
    if (portals) {
        return kitty === "" ? "named a portal's while the sessions' terminal's pid is unread"
            : "named a portal's but drawn by another than the sessions' terminal";
    }
    if (classed) {
        return "opened under a session's class";
    }
    if (!aPid(pid)) {
        return "of no pid niri says";
    }
    return "drawn by the sessions' terminal";
}

// Why a file's line wasn't believed, by disbelieved's kind, in words that
// repeat nothing of the line or of a program's name.
const DOUBTS = { line: "its line unwhole", gone: "its pid running nothing",
    cell: "its cell no address", program: "its pid running no portal" };

// What the journal says under a bell that rang, of the window that had
// the keys as the shell asked (`saw`, Sessions.qml's focusSaw): niri's
// number for it, whether the shell holds a record of it, the portal's
// file read for it by name or why none is, and what that file gave, a
// cell said only where its line was believed and why where it wasn't,
// since the line that says so is said once a kind. A window's own name
// is its program's to choose, so none is said.
function keysSaid(saw) {
    if (saw.window === null) {
        return saw.focused === "" ? "sessions: as it rang no window had the keys"
            : `sessions: as it rang window ${saw.focused} had the keys, one the shell `
                + "holds no record of";
    }
    const held = `sessions: as it rang window ${saw.window} had the keys`;
    if (saw.name === "") {
        return `${held}, no portal's file read for it, ${saw.unread}`;
    }
    const file = `${held}, its portal's file ${saw.name}`;
    if (!saw.said) {
        return `${file} saying nothing`;
    }
    return saw.cell === "" ? `${file} not believed, ${DOUBTS[saw.doubt] ?? "unsaid why"}`
        : `${file} showing ${saw.cell}`;
}

// Whether `word` is a pid as niri and the kernel write one: digits alone,
// so a file or a line of /proc named by it is the one meant.
const PID = /^[1-9]\d*$/u;
function aPid(word) {
    return PID.test(String(word ?? ""));
}
