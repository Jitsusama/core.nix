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
// layer taken since that has them still, as he types in it, on an empty
// workspace too; a layer that had them at the press and gave them back,
// as the talk line does, one that has them still, or one of the shell's
// that came and went since, whatever other of the shell's stays up, moved
// nothing, so its window comes forward. A question that came up over him
// since the press and is up still is such a layer, by the same telling.
// The talk line, polkit's question, the askpass's and the region picker
// are read as text for where each tells the sessions of it, as the pacing
// case reads the launcher's card. It exits 0 once that holds, and
// otherwise 1, saying what didn't.
import qs
import Quickshell
import Quickshell.Io
import QtQuick
import "Beside.js" as Beside
import "Expect.js" as Expect
import "go-to-cases.js" as GoToCases

ShellRoot {
    id: root

    // Each Go To in turn: the session, the window niri lists for it, and
    // whether it should come to the front. `sets` runs ahead of the Go To,
    // and `before` between it and the listing, as what happens meanwhile;
    // `clears` puts back what it left once it's judged. One with `said` is
    // judged as it's listed, by what the journal is told.
    readonly property var steps: [
        { address: "HOSTED", window: 60, forward: true, path: "a hosted session's view" },
        { address: "AWAY", window: 61, forward: true, path: "a far session's join" },
        { address: "HELD", window: 62, forward: true, path: "a held session's attach" },
        { address: "LATE", window: 63, forward: false, path: "a window past patience",
            before: () => { Sessions.goToPatience = 0; } },
        { address: "MOVED", window: 64, forward: false, path: "a window after Joel moved",
            before: () => {
                Sessions.goToPatience = 30000;
                GoToCases.keys(Niri, 99, 99);
            } },
        { address: "FIRST", window: 65, forward: false, path: "a window a later Go To replaced",
            before: () => {
                GoToCases.keys(Niri, null, null);
                root.goingTo("SECOND");
            } },
        { address: "LAYER", window: 66, forward: true,
            path: "a window asked from a layer that then gave the keys back",
            sets: () => GoToCases.keys(Niri, null, 90),
            before: () => GoToCases.keys(Niri, 90, 90) },
        { address: "TYPED", window: 67, forward: false,
            path: "a window after a layer the shell doesn't count took the keys",
            said: "Go To's window 67 left where it opened: the focus moved",
            sets: () => GoToCases.keys(Niri, 90, 90),
            before: () => GoToCases.keys(Niri, null, 90) },
        { address: "SHUT", window: 69, forward: true,
            path: "a window after a layer of the shell's came and went",
            sets: () => GoToCases.keys(Niri, 90, 90),
            before: () => {
                Sessions.layerTook("the launcher");
                Sessions.layerLeft("the launcher");
            } },
        { address: "COUNTED", window: 70, forward: false,
            path: "a window asked from a layer, another of the shell's taken since",
            said: "Go To's window 70 left where it opened: the focus moved",
            sets: () => {
                GoToCases.keys(Niri, null, 90);
                Sessions.layerTook("the talk line");
            },
            before: () => {
                Sessions.layerLeft("the talk line");
                Sessions.layerTook("the launcher");
            },
            clears: () => Sessions.layerLeft("the launcher") },
        { address: "EMPTY", window: 68, forward: false,
            path: "a window asked on an empty workspace, a layer of the shell's taken since",
            said: "Go To's window 68 left where it opened: the focus moved",
            sets: () => root.emptied(41),
            before: () => Sessions.layerTook("the launcher"),
            clears: () => {
                Sessions.layerLeft("the launcher");
                root.emptied(40);
            } },
        { address: "KEPT", window: 71, forward: true,
            path: "a window asked from a layer of the shell's that has the keys still",
            sets: () => {
                GoToCases.keys(Niri, null, 90);
                Sessions.layerTook("the talk line");
            },
            clears: () => Sessions.layerLeft("the talk line") },
        { address: "LINE", window: 72, forward: true,
            path: "a window asked from the talk line, put away as its Go To went",
            sets: () => {
                GoToCases.keys(Niri, null, 90);
                Sessions.layerTook("the talk line");
            },
            before: () => {
                Sessions.layerLeft("the talk line");
                GoToCases.keys(Niri, 90, 90);
            } },
        { address: "STAYED", window: 73, forward: true,
            path: "a window asked with the talk line up, the launcher come and gone since",
            sets: () => {
                GoToCases.keys(Niri, null, 90);
                Sessions.layerTook("the talk line");
            },
            before: () => {
                Sessions.layerTook("the launcher");
                Sessions.layerLeft("the launcher");
            },
            clears: () => Sessions.layerLeft("the talk line") },
        { address: "BOTH", window: 74, forward: false,
            path: "a window after the launcher took the keys, the talk line come and gone "
                + "over it",
            said: "Go To's window 74 left where it opened: the focus moved",
            sets: () => GoToCases.keys(Niri, 90, 90),
            before: () => {
                Sessions.layerTook("the launcher");
                Sessions.layerTook("the talk line");
                Sessions.layerLeft("the talk line");
            },
            clears: () => Sessions.layerLeft("the launcher") },
        { address: "ASKED", window: 75, forward: false,
            path: "a window after a question of polkit's came up over him, up still",
            said: "Go To's window 75 left where it opened: the focus moved",
            sets: () => GoToCases.keys(Niri, 90, 90),
            before: () => Sessions.layerTook("polkit's question"),
            clears: () => Sessions.layerLeft("polkit's question") }
    ]
    property int step: 0
    property bool listed: false
    // When the window being waited on was listed, for its focus to follow.
    property real listedAt: 0

    // Niri's stand-in with him on workspace `on`: 40 holds his window, 41
    // is empty, as one whose last window he closed, and 42 is the empty
    // one niri keeps last. On 41 no window has his keys and none had.
    function emptied(on) {
        const space = (id, window) => ({ id, idx: id - 39, output: "DP-4",
            is_focused: id === on, active_window_id: window });
        Niri.workspaces = { "40": space(40, 90), "41": space(41, null), "42": space(42, null) };
        Niri.revision += 1;
        GoToCases.keys(Niri, on === 40 ? 90 : null, on === 40 ? 90 : null);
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
            GoToCases.hosted(here, "s-empty", "EMPTY"),
            GoToCases.away(here, "s-shut", "SHUT"),
            GoToCases.hosted(here, "s-counted", "COUNTED"),
            GoToCases.away(here, "s-kept", "KEPT"),
            GoToCases.hosted(here, "s-line", "LINE"),
            GoToCases.away(here, "s-stayed", "STAYED"),
            GoToCases.hosted(here, "s-both", "BOTH"),
            GoToCases.away(here, "s-asked", "ASKED")];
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
            open !== null && open.reference.Id !== Niri.workspace().id,
            JSON.stringify(Niri.acts));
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
                (one.clears ?? (() => {}))();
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
        const line = Beside.viewed(Qt.resolvedUrl("talk-line-view.txt"));
        const told = "onUpChanged: { if (up) Sessions.layerTook(\"the talk line\");"
            + " else Sessions.layerLeft(\"the talk line\"); }";
        Expect.expect("the talk line tells the sessions by its name as it takes the keys and "
            + "as it gives them back", line.includes(told), told);
        // Each other layer of the shell's that takes his keys tells them
        // the same way, by what says it is up: a question of polkit's, one
        // of the askpass's while it holds the keys, which a touch doesn't,
        // and the region picker.
        const tells = (up, whose) => `{ if (${up}) Sessions.layerTook("${whose}");`
            + ` else Sessions.layerLeft("${whose}"); }`;
        const others = [
            ["polkit-view.txt", "readonly property bool up: agent.isActive onUpChanged: "
                + tells("up", "polkit's question")],
            ["askpass-view.txt", "onHoldsChanged: " + tells("holds", "the askpass's question")],
            ["picker-view.txt", "readonly property bool up: asked !== null onUpChanged: "
                + tells("up", "the region picker")]];
        const untold = others.filter(([view, wired]) =>
            !Beside.viewed(Qt.resolvedUrl(view)).includes(wired)).map(([view]) => view);
        Expect.expect("polkit's question, the askpass's and the region picker each tell the "
            + "sessions by its name as it takes the keys and as it gives them back",
            untold.length === 0, untold.join(" "));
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
