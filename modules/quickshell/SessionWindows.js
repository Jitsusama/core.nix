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
// be read as a path. Whether the cell has an address's shape is its
// reader's to say, where that shape is kept (Sessions.qml's focusCell).
const LINE = /^(?<cell>\S+) (?<pid>[1-9]\d*)\n$/u;
function shown(text) {
    const said = LINE.exec(String(text ?? ""));
    return said === null ? null : { cell: said[1], pid: said[2] };
}

// Why a portal's file that says something isn't believed, for the journal:
// `said` its line as shown reads it, `comm` what the kernel names the
// program under its pid, or "" for none, and `portals` whether that is a
// portal's name. The line's own words are any program's, so none is
// repeated but a pid, which is digits, and the kernel's name with all but
// plain characters as question marks.
const UNPLAIN = /[^A-Za-z0-9._-]/gu;
function disbelieved(said, comm, portals) {
    if (said === null) {
        return "its line being no cell, a space, a pid and its end";
    }
    if (comm === "") {
        return `pid ${said.pid} running no program`;
    }
    return portals ? "its cell being no address"
        : `pid ${said.pid} running ${comm.trim().replace(UNPLAIN, "?")}, no portal`;
}

// Whether `word` is a pid as niri and the kernel write one: digits alone,
// so a file or a line of /proc named by it is the one meant.
const PID = /^[1-9]\d*$/u;
function aPid(word) {
    return PID.test(String(word ?? ""));
}
