// The screens and workspaces the cases of a monitor coming and going give
// niri's stand-in (stand-ins/hosted-reopen-niri.qml), shared by
// sessions-screen-comes-home.qml and sessions-reopen-waits-for-niri.qml.
// Names quoted are niri's own, as its records spell them.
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
