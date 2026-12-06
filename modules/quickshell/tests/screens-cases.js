// The screens and workspaces the cases of a monitor coming and going give
// niri's stand-in (stand-ins/hosted-reopen-niri.qml), shared by
// sessions-screen-comes-home.qml, sessions-reopen-waits-for-niri.qml and
// sessions-reopen-gives-back.qml, and the walk the last two settle. Names
// quoted are niri's own, as its records spell them.
.pragma library

// Joel's window, the one he's in before anything is reopened.
const JOELS = 90;

// niri lists these workspaces, each unfocused and empty unless it says.
function workspacesAre(niri, listed) {
    const now = {};
    for (const one of listed) {
        now[one.id] = Object.assign({ "is_focused": false, "active_window_id": null }, one);
    }
    niri.workspaces = now;
    niri.revision += 1;
}

// Answers the oldest look at the screens waiting, with these outputs,
// and says whether one was waiting.
function answerOutputs(niri, outputs) {
    const waiting = niri.asked.find(one => one.asking === "Outputs");
    if (waiting === undefined) {
        return false;
    }
    niri.asked = niri.asked.filter(one => one !== waiting);
    waiting.answer({ "Outputs": outputs });
    return true;
}

// Both screens there, as the shell first learns them: Joel's window on
// the laptop's one workspace, and the monitor's two. Sessions is made as
// it's first named, so it's asked first, to see the workspaces as they
// are before any moves.
function docked(sessions, niri) {
    sessions.lookAtScreens(() => {
        // The cases look at what niri was asked, not at this answer.
    });
    niri.windows = {
        [JOELS]: { id: JOELS, pid: 900, "workspace_id": 6, opened: "kitty",
            layout: { "pos_in_scrolling_layout": [1, 1] } }
    };
    niri.current = JOELS;
    workspacesAre(niri, [
        { id: 6, idx: 1, output: "Virtual-1", "is_focused": true, "active_window_id": JOELS },
        { id: 10, idx: 1, output: "Virtual-2" },
        { id: 14, idx: 2, output: "Virtual-2" }
    ]);
}

// What the cases of a walk settled once the monitor is back share, bound to
// the niri and Sessions they run beside.
function walkCases(niri, sessions) {
    return {
        // What was asked of niri for window `id`: to go to a workspace, or
        // that and the focus; and the focus given it.
        movesOf(id) {
            return niri.acts.filter(act => act.MoveWindowToWorkspace?.["window_id"] === id).length;
        },
        askedOf(id) {
            return niri.acts.filter(act => act.MoveWindowToWorkspace?.["window_id"] === id
                || act.FocusWindow?.id === id).length;
        },
        backs(id) {
            return niri.acts.filter(act => act.FocusWindow?.id === id).length;
        },
        // Joel's window and these sessions' on the laptop's screen, in this
        // order after his, while the monitor is back with its two workspaces.
        laptopHolds(ids) {
            const windows = { [JOELS]: { id: JOELS, pid: 900, "workspace_id": 6, opened: "kitty",
                layout: { "pos_in_scrolling_layout": [1, 1] } } };
            ids.forEach((id, at) => {
                windows[id] = { id, pid: id * 10, "workspace_id": 6, opened: `pi-session.${id}`,
                    layout: { "pos_in_scrolling_layout": [at + 2, 1] } };
            });
            niri.windows = windows;
            workspacesAre(niri, [
                { id: 6, idx: 1, output: "Virtual-1", "is_focused": true,
                    "active_window_id": JOELS },
                { id: 10, idx: 1, output: "Virtual-2", "active_window_id": 91 },
                { id: 14, idx: 2, output: "Virtual-2" }
            ]);
        },
        keptAt(id, column) {
            return { id, away: null, quiet: false, at: { output: "Virtual-2",
                screen: "Gull Wide 2", workspace: 1, column, tile: 1 } };
        },
        // A walk settling `placed`, begun in Joel's window, with him in it,
        // whatever the last case left.
        reopened(placed) {
            sessions.behindTheLock = false;
            sessions.lockLetGo = true;
            sessions.reopening = { waiting: null, late: [], queue: [], placed, behind: [],
                begun: [], looking: null, settling: true, rounds: 0, back: null,
                began: JOELS, focused: false };
            // No walk let go before it, whatever the last case left.
            sessions.leftOwn = [];
            niri.current = JOELS;
            sessions.focusingAlone = [];
            sessions.leftWhenFocused = null;
        },
        // niri lists window `id` on workspace `workspace` at `place`.
        listsAt(id, workspace, place) {
            niri.windows = Object.assign({}, niri.windows, { [id]: Object.assign({},
                niri.windows[id], { "workspace_id": workspace,
                    layout: { "pos_in_scrolling_layout": place } }) });
            niri.revision += 1;
        },
        // The monitor's first workspace holding window 7, as once niri has
        // carried out its move there.
        monitorHolds7() {
            this.listsAt(7, 14, [1, 1]);
            workspacesAre(niri, [
                { id: 6, idx: 1, output: "Virtual-1", "is_focused": true,
                    "active_window_id": JOELS },
                { id: 14, idx: 1, output: "Virtual-2", "active_window_id": 7 },
                { id: 10, idx: 2, output: "Virtual-2", "active_window_id": 91 }
            ]);
        },
        // Rounds as niri's events bring them, 150 ms apart, with no time
        // passing between them as the case sees it, so they spend none of a
        // wait; time passes as the case moves Sessions' clock.
        rounds(count) {
            for (let round = 0; round < count; round += 1) {
                sessions.settleNextReopened();
            }
        }
    };
}
