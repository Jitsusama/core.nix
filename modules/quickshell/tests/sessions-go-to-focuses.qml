pragma ComponentBehavior: Bound
// Drives Go To on sessions with no window here (modules/quickshell/Sessions.qml),
// with the machine's node and niri stood in: one pi's host runs here, which
// a viewer opens for, one running on another machine, which a join opens
// for, and one held here, which an attach opens for. Each window opens on
// the workspace Go To picks, away from the one Joel is on, and comes to the
// front once niri lists it, focused by the shell, since the sessions kitty
// that draws it never had niri's token to take the focus itself (Joel,
// 2026-11-18 10:44: "it isn't coming to the forefront"). One that comes too
// late, after Joel moved the focus himself, or after a later Go To, stays
// where it opened. Moving is his keys going to another window or into a
// layer of the shell's taken since, as he types in it, on an empty
// workspace too; a layer that had them at the press and gave them back,
// as the talk line does, moved nothing, so its window comes forward. It
// exits 0 once that holds, and otherwise 1, saying what didn't.
import qs
import Quickshell
import Quickshell.Io
import QtQuick
import "Expect.js" as Expect
import "go-to-cases.js" as GoToCases

ShellRoot {
    id: root

    // Each Go To in turn: the session, the window niri lists for it, and
    // whether it should come to the front. `sets` runs ahead of the Go To,
    // and `before` between it and the listing, as what happens meanwhile.
    // One with `said` is judged as it's listed, by what the journal is told.
    readonly property var steps: [
        { address: "HOSTED", window: 60, forward: true, path: "a hosted session's view" },
        { address: "AWAY", window: 61, forward: true, path: "a far session's join" },
        { address: "HELD", window: 62, forward: true, path: "a held session's attach" },
        { address: "LATE", window: 63, forward: false, path: "a window past patience",
            before: () => { Sessions.goToPatience = 0; } },
        { address: "MOVED", window: 64, forward: false, path: "a window after Joel moved",
            before: () => {
                Sessions.goToPatience = 30000;
                root.keys(99, 99);
            } },
        { address: "FIRST", window: 65, forward: false, path: "a window a later Go To replaced",
            before: () => {
                root.keys(null, null);
                root.goingTo("SECOND");
            } },
        { address: "LAYER", window: 66, forward: true,
            path: "a window asked from a layer that then gave the keys back",
            sets: () => root.keys(null, 90),
            before: () => root.keys(90, 90) },
        { address: "TYPED", window: 67, forward: false,
            path: "a window after a layer of the shell's took the keys",
            said: "Go To's window 67 left where it opened: the focus moved",
            before: () => {
                Sessions.layersTaken += 1;
                root.keys(null, 90);
            } },
        { address: "EMPTY", window: 68, forward: false,
            path: "a window asked on an empty workspace, a layer of the shell's taken since",
            said: "Go To's window 68 left where it opened: the focus moved",
            sets: () => root.keys(null, null),
            before: () => {
                Sessions.layersTaken += 1;
            } }
    ]
    property int step: 0
    property bool listed: false
    // When the window being waited on was listed, for its focus to follow.
    property real listedAt: 0

    // Where niri's stand-in says his keys are: the window focused, none
    // while a layer has them, and the window they were in.
    function keys(focused, current) {
        Niri.focused = focused;
        Niri.current = current;
    }

    function find(address) {
        return Sessions.running.find(session => session.address === address);
    }

    // The sessions the node holds, none with a window here: those pi's host
    // runs, those on another machine and one the realm's holder keeps.
    readonly property var sessions: {
        const here = Sessions.machine;
        return [GoToCases.hosted(here, "s-hosted", "HOSTED"),
            GoToCases.away(here, "s-away", "AWAY"), GoToCases.held(here, "s-held", "HELD"),
            GoToCases.hosted(here, "s-late", "LATE"), GoToCases.away(here, "s-moved", "MOVED"),
            GoToCases.hosted(here, "s-first", "FIRST"),
            GoToCases.away(here, "s-second", "SECOND"),
            GoToCases.hosted(here, "s-layer", "LAYER"),
            GoToCases.away(here, "s-typed", "TYPED"),
            GoToCases.hosted(here, "s-empty", "EMPTY")];
    }

    // The window niri was last told to open for a spawn, by app id.
    function openedFor(spawned) {
        const opens = Niri.acts.filter(act => act.OpenNextWindowOn)
            .map(act => act.OpenNextWindowOn);
        return opens.find(one => spawned.includes(`/pi-sessions/kitty.sock ${one.app_id} `))
            ?? null;
    }
    function focused(id) {
        return Niri.acts.some(act => act.FocusWindow?.id === id);
    }

    // Goes to one, and says what niri was told to open for it.
    function goingTo(address) {
        const before = Niri.spawns.length;
        Sessions.goTo(find(address));
        const spawned = Niri.spawns.slice(before);
        Expect.expect(`Go To on ${address} opens one window in the sessions kitty`,
            spawned.length === 1, Niri.spawns.join("\n"));
        const open = openedFor(spawned[0]);
        Expect.expect(`niri is told where ${address}'s window opens, away from Joel's`,
            open !== null && open.reference.Id !== 40, JSON.stringify(Niri.acts));
        return open;
    }
    function list(id, opened, workspace) {
        const window = { id, pid: id * 10, workspace_id: workspace, session: true, opened,
            layout: { pos_in_scrolling_layout: [1, 1] } };
        Niri.windows = Object.assign({}, Niri.windows, { [id]: window });
        Niri.revision += 1;
        listed = true;
        listedAt = Date.now();
        Niri.windowOpenedOrChanged(window);
    }

    // A window that should come forward does within a second; one that
    // shouldn't is still unfocused a second on.
    function judged(one) {
        const waited = Date.now() - listedAt;
        if (one.forward && focused(one.window))
            return true;
        if (one.said !== undefined) {
            Expect.expect(`${one.path} stayed where it opened, said`,
                !focused(one.window) && Report.said.includes(one.said),
                JSON.stringify([Niri.acts, Report.said]));
            return true;
        }
        if (one.forward)
            Expect.expect(`${one.path} came to the front once niri listed it`, waited < 1000,
                JSON.stringify(Niri.acts));
        else
            Expect.expect(`${one.path} stayed where it opened`, !focused(one.window),
                JSON.stringify(Niri.acts));
        return !one.forward && waited >= 1000;
    }

    function check() {
        try {
            if (step === steps.length) {
                done();
                return;
            }
            const one = steps[step];
            if (!listed) {
                if (!find(one.address))
                    return;
                (one.sets ?? (() => {}))();
                const open = goingTo(one.address);
                (one.before ?? (() => {}))();
                list(one.window, open.app_id, open.reference.Id);
            } else if (judged(one)) {
                listed = false;
                step += 1;
            }
        } catch (error) {
            Expect.fail(error.message);
        }
    }

    // A window of the same app id listed again, as niri tells of a title
    // changing, takes the focus no more.
    function done() {
        const asked = Niri.acts.filter(act => act.FocusWindow).length;
        Niri.windowOpenedOrChanged(Niri.windows["60"]);
        Expect.expect("a window already brought forward is never focused again",
            Niri.acts.filter(act => act.FocusWindow).length === asked,
            JSON.stringify(Niri.acts));
        console.log("go to brings a windowless session forward");
        Qt.exit(0);
    }

    Timer {
        running: true
        repeat: true
        interval: 100
        onTriggered: root.check()
    }

    // The machine's node, stood in, holding the sessions with no window here.
    GoToNode {
        sessions: root.sessions
    }

    Timer {
        running: true
        interval: 50000
        onTriggered: Expect.fail(`still at step ${root.step}: ${JSON.stringify(Niri.acts)}`)
    }
}
