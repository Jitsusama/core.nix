// What Niri.qml holds, made from the windows daemon's records
// (modules/windows) rather than from niri's own event stream, so the shell
// wakes only for what something here reads: never for a window's tile
// moving, which niri says at every resize and scroll, unless a reader
// sits over it (`layout` records, watched only then), nor for what a
// window reads alike with, which only the launcher's own watch takes. Its
// name without its program's (`named`) is told, as Super+S's line says a
// window by it, and moves only as its title or its program does. Each
// window and workspace is given in niri's own shape, as every reader of
// Niri.qml reads it, and only those told are made again, in place, as
// niri's events changed them. Plain JavaScript, held
// to it by tests/niri-records.qml in Qt's own engine.
.pragma library

// The fields of a window record Niri.qml's watch is told, and only as one
// of them changes (the daemon's `fields`): `file`, the document a window
// shows, for Super+S's line to send.
const WINDOW_FIELDS = ["id", "order", "title", "named", "untitled", "program", "app_id",
    "opened", "session", "pid", "file", "workspace", "floating", "urgent", "column", "down"];

// The fields a list of windows draws from, so a change to one is a change
// `revision` counts; when a window was used, and where it sits, aren't.
const LISTED = ["title", "named", "untitled", "program", "app_id", "opened", "session",
    "pid", "workspace", "urgent", "floating"];

// What says a workspace is another, rather than only activated or
// focused: niri said these as a whole WorkspacesChanged.
const PLACED = ["idx", "name", "output"];

// A moment as niri says one, from the daemon's milliseconds; none for a
// window never used.
function stampOf(ms) {
    return typeof ms === "number" && ms > 0
        ? { secs: Math.floor(ms / 1000), nanos: (ms % 1000) * 1000000 } : null;
}

// A record without its envelope, as niri says a cast or a tile.
const ENVELOPE = ["key", "order", "id"];
function bare(record) {
    const said = {};
    for (const name of Object.keys(record)) {
        if (!ENVELOPE.includes(name)) {
            said[name] = record[name];
        }
    }
    return said;
}

// A window's tile, as niri lays it out: its place in the scrolling layout
// from its record, and the rest from its `layout` record where watched.
function layoutOf(record, tile) {
    const layout = tile ? bare(tile) : {};
    layout.pos_in_scrolling_layout = record.column === null || record.column === undefined
        ? null : [record.column, record.down];
    return layout;
}

// A window as niri describes it, from its record, the window niri says
// has the keys, and its tile record where it's watched. One opened for a
// session is kitty's with `session`, as the daemon says it. Beyond niri's
// shape, its title without its program's name (`named`, the program's
// own where it has none of its own, `untitled`) and the program's name,
// as the daemon works them out, so nothing here shapes a title again.
function windowOf(record, focused, tile) {
    const window = {
        id: record.id,
        title: record.title ?? "",
        named: record.named ?? record.title ?? "",
        untitled: record.untitled === true,
        program: record.program ?? "",
        app_id: record.app_id ?? "",
        opened: record.opened ?? record.app_id ?? "",
        pid: record.pid ?? null,
        workspace_id: record.workspace ?? null,
        is_focused: record.id === focused,
        is_floating: record.floating === true,
        is_urgent: record.urgent === true,
        focus_timestamp: stampOf(record.order),
        layout: layoutOf(record, tile)
    };
    if (record.session === true) {
        window.session = true;
    }
    if (typeof record.file === "string" && record.file !== "") {
        window.file = record.file;
    }
    return window;
}

function workspaceOf(record) {
    return {
        id: record.id,
        idx: record.idx,
        name: record.name ?? null,
        output: record.output ?? null,
        is_active: record.active === true,
        is_focused: record.focused === true,
        is_urgent: record.urgent === true,
        active_window_id: record.active_window ?? null
    };
}

// Whether an app id is a kitty window opened for a session, as the windows
// daemon's app_of judges it (modules/windows/src/desktop.rs), for niri's own
// stream to agree: pi-spawned or pi-session, bare or with a number, or a
// hosted conversation's viewer, pi-hosted with its session's id of letters,
// digits and dashes (Sessions.qml's viewerOf). A bare pi-hosted is a program
// of its own. Wider than the ids Sessions.qml's viewerNamed opens viewers
// for, which never begin with a dash, as the daemon's is: it only says
// which windows are kitty's, and one such window is kitty's all the same.
const NUMBERED_SESSION = /^pi-(?:spawned|session)(?:\.[0-9]+)?$/;
const HOSTED_VIEWER = /^pi-hosted\.[A-Za-z0-9-]+$/;
function isSessionApp(app) {
    return NUMBERED_SESSION.test(app) || HOSTED_VIEWER.test(app);
}

// The newest window of each program, by its app id in lower case, the
// highest id being the last opened, so a row going to a program finds its
// window by one lookup rather than a walk of every window (ready-rows.md's
// `go`, Y2YBTS, 2026-11-11).
function byApp(windows) {
    const newest = {};
    for (const window of Object.values(windows)) {
        const app = String(window.app_id ?? "").toLowerCase();
        if (app !== "" && !(newest[app]?.id > window.id)) {
            newest[app] = window;
        }
    }
    return newest;
}

function kindOf(key) {
    const at = String(key).indexOf(":");
    return at < 0 ? [String(key), ""] : [key.slice(0, at), key.slice(at + 1)];
}

// A view a gesture drags, from the daemon's record of it (`workspace`) or niri's own
// event (`workspace_id`): its workspace, how far its tiles are drawn right of where
// their layouts last said (`by`), how fast, in pixels a second (`velocity`), and
// whether his fingers still hold it; null for one that names no workspace.
function dragOf(said) {
    const workspace = said?.workspace ?? said?.workspace_id ?? null;
    if (workspace === null) {
        return null;
    }
    const number = value => Number.isFinite(value) ? value : 0;
    return { workspace, by: number(said.by), velocity: number(said.velocity),
        held: said.held === true };
}

// A new place to hold what the daemon tells, as Niri.qml holds it: its
// windows, workspaces and casts in niri's shape, the records as told by
// key, the window niri says has the keys, the overview, whether niri's
// settings failed, and how many screenshots were taken, none until told.
function held() {
    return {
        windows: {},
        workspaces: {},
        casts: {},
        records: {},
        focused: null,
        overview: false,
        settingsFailed: false,
        taken: null
    };
}

function differs(was, now, fields) {
    return was === undefined || fields.some(field => was[field] !== now[field]);
}

// Gives each window taken anew into `into` the layout it had in `was`,
// the very object, where it sits where it did and niri has said nothing
// new of its tile, as take() keeps one said again: all taken anew after
// niri's stream stood in (Niri.qml's retake), each layout would otherwise
// read as a word niri had just said.
function keepLayouts(was, into) {
    for (const id of Object.keys(into.windows)) {
        const before = was.windows[id];
        const tile = `layout:${id}`;
        if (before !== undefined
            && !differs(was.records[`window:${id}`], into.records[`window:${id}`],
                ["column", "down"])
            && JSON.stringify(was.records[tile]) === JSON.stringify(into.records[tile])) {
            into.windows[id].layout = before.layout;
        }
    }
}

// Takes what the daemon told, the records `changed` and the keys `gone`,
// into `into` (held()), each window told of made again in place, as
// niri's events changed them; workspaces and casts are new objects where
// one came, went or moved (`spaces`, `casts`), as niri said them whole.
// It answers what to say: whether a list of windows or workspaces changed
// (`listed`, which `revision` counts); each window opened, changed in a
// way listed, or given the keys; each closed; whether a window moved in
// its layout or a tile did (`layouts`); and a screenshot taken since the
// first told, whose record is what was taken before (`shot`, its path).
function take(into, changed, gone) {
    const told = {
        listed: false,
        spaces: false,
        casts: false,
        opened: [],
        closed: [],
        layouts: false,
        shot: false,
        path: null
    };
    const focus = changed.find(record => record.key === "focus");
    const focusing = focus !== undefined && (focus.window ?? null) !== into.focused;
    if (focusing) {
        into.focused = focus.window ?? null;
        for (const id of Object.keys(into.windows)) {
            into.windows[id].is_focused = into.windows[id].id === into.focused;
        }
    }
    for (const record of changed) {
        const [kind, id] = kindOf(record.key);
        const was = into.records[record.key];
        into.records[record.key] = record;
        if (kind === "window") {
            const before = into.windows[id];
            into.windows[id] = windowOf(record, into.focused, into.records[`layout:${id}`]);
            // Said again where it was, as a window used or ringing is, it
            // keeps the very layout niri last said of it, since its tile is
            // that record still: a reader telling one of niri's words from
            // the next by its layout (MarginCatTiles.js's hears) would read
            // a window used long after a scroll as one just scrolled.
            if (before !== undefined && !differs(was, record, ["column", "down"])) {
                into.windows[id].layout = before.layout;
            }
            if (differs(was, record, LISTED)) {
                told.listed = true;
                told.opened.push(into.windows[id]);
            } else if (focusing && record.id === into.focused) {
                told.opened.push(into.windows[id]);
            }
            if (was !== undefined && differs(was, record, ["column", "down"])) {
                told.layouts = true;
            }
        } else if (kind === "layout") {
            const window = into.windows[id];
            if (window) {
                window.layout = layoutOf(into.records[`window:${id}`], record);
            }
            told.layouts = true;
        } else if (kind === "workspace") {
            if (differs(was, record, PLACED)) {
                told.spaces = true;
            }
            into.workspaces[id] = workspaceOf(record);
            told.listed = true;
        } else if (kind === "cast") {
            told.casts = true;
        } else if (kind === "desktop") {
            into.overview = record.overview === true;
            into.settingsFailed = record.settings_failed === true;
        } else if (kind === "screenshot") {
            if (into.taken !== null && record.taken !== into.taken) {
                told.shot = true;
                told.path = record.path ?? null;
            }
            into.taken = record.taken ?? 0;
        }
    }
    if (focusing && !told.opened.some(window => window.id === into.focused)) {
        const window = into.windows[into.focused];
        if (window) {
            told.opened.push(window);
        }
    }
    for (const key of gone) {
        const [kind, id] = kindOf(key);
        delete into.records[key];
        if (kind === "window") {
            delete into.windows[id];
            told.closed.push(Number(id));
            told.listed = true;
        } else if (kind === "layout") {
            const window = into.windows[id];
            if (window) {
                window.layout = layoutOf(into.records[`window:${id}`], null);
            }
            told.layouts = true;
        } else if (kind === "workspace") {
            delete into.workspaces[id];
            told.spaces = true;
            told.listed = true;
        } else if (kind === "cast") {
            told.casts = true;
        }
    }
    if (told.spaces) {
        into.workspaces = Object.assign({}, into.workspaces);
    }
    if (told.casts) {
        into.casts = castsFrom(into.records);
    }
    return told;
}

// Whether the casts held are what the screen's sharing is now, so the
// shell can tell nothing sees it (launcher/Shared.js): only once whatever
// tells them now has said them whole. That is the windows daemon's whole
// answer to its watch of places, `placesAnswered`, while its own casts
// source, `daemonSays`, says its stream of niri's has said them
// ("answering"); or while niri's own stream stands in, `standIn`, the
// casts that stream said since it connected, `streamed`. Heard once and
// kept, the casts a daemon held before it dropped stood as heard through
// the gap and a stream's start, so a share begun there showed what copies
// hold (ISXEG8's review of #5360, 2026-11-17); and a daemon that stayed
// up while niri began again held the last niri's casts until the new one
// said its own (ISXEG8 on #5399).
function castsHeard(standIn, streamed, placesAnswered, daemonSays) {
    return standIn ? streamed === true
        : placesAnswered === true && daemonSays === "answering";
}

// Every cast by its stream's id, as niri says each.
function castsFrom(records) {
    const all = {};
    for (const key of Object.keys(records)) {
        if (kindOf(key)[0] === "cast") {
            const cast = bare(records[key]);
            all[cast.stream_id] = cast;
        }
    }
    return all;
}
