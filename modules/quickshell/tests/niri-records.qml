// How the shell's niri (modules/quickshell/Niri.qml) holds what the
// windows daemon tells, run in Qt's own JavaScript engine, the one the
// shell runs it in. The `niri-is-held-as-the-windows-daemon-tells-it`
// check copies NiriRecords.js and tests/lib/Expect.js beside this file and
// runs `qml -platform offscreen niri-records.qml` over records made up
// here, as modules/windows says them to a watch of NiriRecords'
// WINDOW_FIELDS.
import QtQuick
import "NiriRecords.js" as NiriRecords
import "Expect.js" as Expect

QtObject {
    // A test that throws ends as a failure, rather than leaving qml running.
    Component.onCompleted: {
        try {
            run();
            Qt.exit(0);
        } catch (error) {
            Expect.fail(`${error}`);
        }
    }

    function window(id, fields) {
        return Object.assign({
            key: `window:${id}`, id: id, order: 1000500 + id, title: `window ${id} - Foot`,
            named: `window ${id}`, untitled: false, program: "Foot", app_id: "foot",
            opened: "foot", session: false, pid: 100 + id, workspace: 1,
            floating: false, urgent: false, column: id, down: 1
        }, fields ?? {});
    }

    function workspace(id, fields) {
        return Object.assign({
            key: `workspace:${id}`, id: id, idx: id, name: null, output: "eDP-1",
            active: id === 1, focused: id === 1, urgent: false, active_window: id === 1 ? 1 : null
        }, fields ?? {});
    }

    function run() {
        const held = NiriRecords.held();
        let told = NiriRecords.take(held, [
            window(1),
            window(2, { app_id: "kitty", opened: "pi-session.3", session: true }),
            window(3, { floating: true, column: null, down: null, order: 0 }),
            workspace(1), workspace(2),
            { key: "focus", window: 1 },
            { key: "desktop", overview: false, settings_failed: true },
            { key: "screenshot", path: "/tmp/old.png", taken: 4 }
        ], []);
        Expect.expect("a whole answer is a change a list shows", told.listed, "it isn't");
        Expect.expect("and makes the workspaces anew", told.spaces, "it doesn't");
        Expect.same("and says every window opened", told.opened.map(w => w.id), [1, 2, 3]);
        Expect.same("a window in niri's shape", held.windows[1], {
            id: 1, title: "window 1 - Foot", named: "window 1", untitled: false,
            program: "Foot", app_id: "foot", opened: "foot", pid: 101,
            workspace_id: 1, is_focused: true, is_floating: false, is_urgent: false,
            focus_timestamp: { secs: 1000, nanos: 501000000 },
            layout: { pos_in_scrolling_layout: [1, 1] }
        });
        // Super+S's line says a window by its name without its program's,
        // as the daemon tidies it, rather than shaping the title again.
        Expect.expect("the watch is told each window's name, whether it has one, and whose",
            ["named", "untitled", "program"].every(field =>
                NiriRecords.WINDOW_FIELDS.includes(field)), "it isn't");
        Expect.expect("the watch is told the file a document window shows",
            NiriRecords.WINDOW_FIELDS.includes("file"), "it isn't");
        Expect.same("a window keeps the file it shows, and one showing none has none",
            NiriRecords.take(NiriRecords.held(), [window(5, { file: "/home/joel/a.md" }),
                window(6)], []).opened.map(w => w.file ?? null), ["/home/joel/a.md", null]);
        Expect.same("a window with no title of its own says so",
            NiriRecords.take(NiriRecords.held(), [window(4, { title: "Foot", named: "Foot",
                untitled: true })], []).opened.map(w => [w.named, w.untitled]),
            [["Foot", true]]);
        Expect.same("a session's window is kitty's, saying so",
            [held.windows[2].app_id, held.windows[2].opened, held.windows[2].session],
            ["kitty", "pi-session.3", true]);
        Expect.same("a floating window has no place in the scrolling layout, nor a use",
            [held.windows[3].layout.pos_in_scrolling_layout, held.windows[3].focus_timestamp,
                held.windows[3].is_floating], [null, null, true]);
        Expect.same("a workspace in niri's shape", held.workspaces[1], {
            id: 1, idx: 1, name: null, output: "eDP-1", is_active: true, is_focused: true,
            is_urgent: false, active_window_id: 1
        });
        Expect.same("the window niri says has the keys", held.focused, 1);
        Expect.expect("niri's settings failing is said", held.settingsFailed, "it isn't");
        Expect.expect("the screenshot taken before is said to nobody", !told.shot, "it's said");

        const windows = held.windows;
        told = NiriRecords.take(held, [window(2, { app_id: "kitty", opened: "pi-session.3",
            session: true, title: "pi: letters", named: "pi: letters" })], []);
        Expect.expect("a retitle is a change a list shows", told.listed, "it isn't");
        Expect.same("and says its title without its program's name, as the daemon names it",
            held.windows[2].named, "pi: letters");
        Expect.same("and says its window changed", told.opened.map(w => w.title), ["pi: letters"]);
        Expect.expect("in place, as niri's events changed it", held.windows === windows,
            "the windows were made anew");
        Expect.expect("and not the workspaces", !told.spaces, "they were made anew");

        told = NiriRecords.take(held, [window(1, { order: 2000000 })], []);
        Expect.expect("a window used is no change a list shows", !told.listed, "it is");
        Expect.same("and is said to nothing", told.opened, []);
        Expect.same("its use kept", held.windows[1].focus_timestamp, { secs: 2000, nanos: 0 });

        told = NiriRecords.take(held, [{ key: "focus", window: null }], []);
        Expect.same("the launcher taking the keys leaves no window with them",
            [held.focused, held.windows[1].is_focused], [null, false]);
        Expect.expect("which is no change a list shows", !told.listed, "it is");
        Expect.same("and says no window changed", told.opened, []);

        told = NiriRecords.take(held, [{ key: "focus", window: 2 }], []);
        Expect.same("a window given the keys is said, as it comes forward",
            told.opened.map(w => w.id), [2]);
        Expect.same("and says it has them alone",
            [1, 2, 3].map(id => held.windows[id].is_focused), [false, true, false]);

        told = NiriRecords.take(held, [window(1, { order: 2000000, column: 4 })], []);
        Expect.expect("a window moved to another column moves the layout", told.layouts,
            "it doesn't");
        Expect.expect("and is no change a list shows", !told.listed, "it is");
        Expect.same("its place", held.windows[1].layout.pos_in_scrolling_layout, [4, 1]);

        told = NiriRecords.take(held, [{ key: "layout:1", order: 1, id: 1,
            pos_in_scrolling_layout: [4, 1], tile_size: [900, 800],
            tile_pos_in_workspace_view: [10, 0] }], []);
        Expect.expect("a tile told moves the layout", told.layouts, "it doesn't");
        Expect.same("and is held as niri lays it out", held.windows[1].layout, {
            pos_in_scrolling_layout: [4, 1], tile_size: [900, 800],
            tile_pos_in_workspace_view: [10, 0]
        });
        told = NiriRecords.take(held, [window(1, { order: 2000000, column: 4,
            title: "Letters" })], []);
        Expect.same("a window retitled keeps its tile", held.windows[1].layout.tile_size,
            [900, 800]);
        // A window said again where it sits keeps the very layout niri last
        // said, so the cat's tiles (MarginCatTiles.js's hears) never read a
        // window used long after a scroll as one just scrolled.
        const saidOf = held.windows[1].layout;
        NiriRecords.take(held, [window(1, { order: 3000000, column: 4, title: "Letters",
            urgent: true })], []);
        Expect.expect("a window used or ringing where it sits keeps its very layout",
            held.windows[1].layout === saidOf, "it was made anew");
        const takenAgain = NiriRecords.held();
        NiriRecords.take(takenAgain, Object.values(held.records), []);
        NiriRecords.keepLayouts(held, takenAgain);
        Expect.expect("and so does one taken anew with its tile unchanged",
            takenAgain.windows[1].layout === saidOf, "it was made anew");
        NiriRecords.take(held, [window(1, { order: 3000000, column: 5, title: "Letters",
            urgent: true })], []);
        Expect.expect("one moved to another column is laid out anew",
            held.windows[1].layout !== saidOf
                && held.windows[1].layout.pos_in_scrolling_layout[0] === 5,
            "it kept its old layout");
        const usedLater = NiriRecords.held();
        NiriRecords.take(usedLater, Object.values(held.records).map(record =>
            record.key === "layout:1" ? Object.assign({}, record, { tile_size: [800, 800] })
                : record), []);
        NiriRecords.keepLayouts(held, usedLater);
        Expect.same("and one taken anew with a new tile takes it",
            usedLater.windows[1].layout.tile_size, [800, 800]);
        NiriRecords.take(held, [window(1, { order: 2000000, column: 4, title: "Letters" })],
            []);
        NiriRecords.take(held, [], ["layout:1"]);
        Expect.same("a tile let go leaves only its place",
            held.windows[1].layout, { pos_in_scrolling_layout: [4, 1] });

        const spaces = held.workspaces;
        told = NiriRecords.take(held, [workspace(1, { active: false, focused: false }),
            workspace(2, { active: true, focused: true })], []);
        Expect.expect("a workspace activated is a change a list shows", told.listed,
            "it isn't");
        Expect.expect("in place, as niri said it", !told.spaces && held.workspaces === spaces,
            "the workspaces were made anew");
        told = NiriRecords.take(held, [workspace(3)], []);
        Expect.expect("a workspace added makes them anew, as niri said them whole",
            told.spaces && held.workspaces !== spaces && held.workspaces[3].idx === 3,
            "they weren't");

        told = NiriRecords.take(held, [{ key: "cast:7", order: 7, stream_id: 7,
            kind: "PipeWire", is_active: true, pid: 300 }], []);
        Expect.same("a cast is held by its stream, as niri says it", held.casts,
            { 7: { stream_id: 7, kind: "PipeWire", is_active: true, pid: 300 } });
        Expect.expect("and says the casts changed", told.casts, "it doesn't");
        NiriRecords.take(held, [], ["cast:7"]);
        Expect.same("a cast stopped is let go", held.casts, {});

        told = NiriRecords.take(held, [{ key: "screenshot", path: "/tmp/new.png", taken: 5 }],
            []);
        Expect.same("a screenshot taken is said with its path", [told.shot, told.path],
            [true, "/tmp/new.png"]);
        told = NiriRecords.take(held, [{ key: "screenshot", path: null, taken: 6 }], []);
        Expect.same("one only copied is said with none", [told.shot, told.path], [true, null]);

        told = NiriRecords.take(held, [{ key: "desktop", overview: true,
            settings_failed: false }], []);
        Expect.same("the overview and the settings as the desktop says them",
            [held.overview, held.settingsFailed, told.listed], [true, false, false]);

        told = NiriRecords.take(held, [], ["window:3"]);
        Expect.same("a window closed is said", told.closed, [3]);
        Expect.expect("and is a change a list shows", told.listed, "it isn't");
        Expect.expect("and is let go", !(3 in held.windows), "it's still held");

        // A view a gesture drags is read alike from the daemon's record and
        // from niri's own event, and one a daemon kept from a gesture long
        // let go still says it was let go.
        Expect.same("a dragged view is read from the daemon's record and from niri's event",
            [NiriRecords.dragOf({ key: "drag:2", workspace: 2, by: -120.5, velocity: -900,
                held: true }),
                NiriRecords.dragOf({ workspace_id: 2, by: -130, velocity: -1400, held: false }),
                NiriRecords.dragOf({ workspace: 2 }), NiriRecords.dragOf({ by: 3 }),
                NiriRecords.dragOf(undefined)],
            [{ workspace: 2, by: -120.5, velocity: -900, held: true },
                { workspace: 2, by: -130, velocity: -1400, held: false },
                { workspace: 2, by: 0, velocity: 0, held: false }, null, null]);
        told = NiriRecords.take(held, [{ key: "drag:2", workspace: 2, by: 4, velocity: 0,
            held: true }], []);
        Expect.same("and is no change of a window, a list or a layout",
            [told.listed, told.layouts, told.spaces, told.opened.length], [false, false, false, 0]);

        // niri's own stream judges a session's window as the daemon does.
        const apps = ["pi-session", "pi-session.3", "pi-spawned.12",
            "pi-hosted.01a1be5c-fff0-70a1-9301-f505d5634bf6", "pi-hosted", "pi-hosted.",
            "pi-hosted.a b", "pi-hosted.a_b", "pi-session.x", "kitty"];
        const sessions = [];
        for (const app of apps)
            sessions.push(NiriRecords.isSessionApp(app));
        Expect.same("a hosted viewer is a session's window, a bare pi-hosted isn't", sessions,
            [true, true, true, true, false, false, false, false, false, false]);
        // A portal's window is classed as a session's, its number written from
        // the cell it was opened on behind a 0 (Sessions.qml's portalNamed).
        Expect.expect("a portal's window is a session's window too",
            NiriRecords.isSessionApp("pi-session.0001020009700114000970011900121"), "it isn't");

        const programs = NiriRecords.byApp({
            4: window(4, { app_id: "Slack" }),
            9: window(9, { app_id: "slack" }),
            7: window(7, { app_id: "foot" }),
            8: window(8, { app_id: "" })
        });
        Expect.same("each program's newest window, by its app id in lower case",
            Object.keys(programs).sort().map(app => [app, programs[app].id]),
            [["foot", 7], ["slack", 9]]);

        // Whether the casts are heard, as the daemon and niri's stream come
        // and go: [stood in, the stream said them, the daemon answered,
        // what the daemon's casts source says]. The last two: a niri begun
        // again under a daemon still up, and a daemon that says no casts.
        const heard = [
            [false, false, true, "answering"], [false, false, false, "answering"],
            [true, false, true, "answering"], [true, true, false, undefined],
            [false, true, false, "answering"], [false, false, true, "starting"],
            [false, false, true, undefined]
        ].map(state => NiriRecords.castsHeard(state[0], state[1], state[2], state[3]));
        Expect.same("casts are heard only from what tells them now, said whole", heard,
            [true, false, false, true, false, false, false]);
    }
}
