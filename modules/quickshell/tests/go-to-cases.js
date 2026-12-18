// The sessions the cases of Go To give the machine's node, as its records
// tell of them, shared by sessions-go-to-focuses.qml and
// sessions-go-to-ostiole.qml: one pi's host runs here, one running on
// another machine, and one here the realm's holder keeps, none with a window
// on this desk. Each is laid on `machine`, the name the shell knows its own
// machine by, and the node's stand-in beside them
// (stand-ins/go-to-node.qml) answers with them. The desk and the ostioles
// the one address lists are laid here too, for the cases of a Reopen that
// ends in an ostiole (sessions-reopen-asks-ostioles.qml,
// sessions-row-reopen-shows.qml).
.pragma library

// Where niri's stand-in `niri` says his keys are: the window focused, none
// while a layer has them, and the window they were in.
function keys(niri, focused, current) {
    niri.focused = focused;
    niri.current = current;
}

function record(machine, id, fields) {
    return Object.assign({ key: `session:${id}`, kind: "session", heard: Date.now(), id,
        state: "idle", standing: "running", here: true, machine,
        at: new Date().toISOString(), window: null, held: null }, fields);
}

// A session pi's host runs here, as the node tells of it.
function hosted(machine, id, address) {
    return record(machine, id, {
        attach: ["mycelium", "--realm", "harbour", "attach", "--host",
            "harbour-background", "--session", id],
        presence: { session: id, addresses: [address],
            owner: { pid: 4100, startedAt: 17, bootId: "b1", startTicks: 7,
                session: id, host: "harbour-background" },
            hosted: { host: "harbour-background", conversation: id } } });
}

// A session running on another machine, joined by the node's words.
function away(machine, id, address) {
    return record(machine, id, { state: "busy", here: false, machine: "elsewhere",
        reachable: true, attach: ["ssh", "-t", "--", "elsewhere", "mycelium", "attach", id],
        presence: { session: id, addresses: [address] } });
}

// A session here that the realm's holder keeps, with no window.
function held(machine, id, address) {
    return record(machine, id, { held: id, presence: { session: id, addresses: [address] } });
}

// What the node answers a start it took: the hold it began, named here
// by the session the start's words name, as a session held here says its
// own (held), so one begun is found sitting in the hold its start
// answered.
function startTook(command) {
    const at = command.findIndex(word => word === "--session-id" || word === "--session");
    return JSON.stringify({ Ok: { Started: { held: at < 0 ? "h-start" : command[at + 1] } } });
}

// One its holder keeps parked here, as it went to sleep.
function napping(machine, id, address) {
    return record(machine, id, { held: id, state: "ended", standing: "parked",
        presence: { session: id, addresses: [address], state: "parked" } });
}

// The desk as niri and the windows daemon tell of it, laid on the shell's
// `sessions` and on niri's stand-in `niri`: each window a terminal's one,
// given as [id, pid, order], `order` greater the later he used it. His
// keys are laid as heard of and long still, since nothing heard of them
// is raised over nothing. The shell's clock for one begun that ended
// unseen is put out of the case's reach: a look it made mid-step would
// be a listing the step never asked.
function desk(sessions, niri, given) {
    sessions.keysTouch = { inUse: false, came: 1, went: 2 };
    sessions.endsTimer.interval = 3600000;
    const kept = Object.create(null);
    const listed = Object.create(null);
    for (const [id, pid, order] of given) {
        kept[`window:${id}`] = { key: `window:${id}`, id, pid, opened: "kitty",
            workspace: 40, column: id, down: 1, order };
        listed[id] = { id, pid, workspace_id: 40, opened: "kitty",
            layout: { pos_in_scrolling_layout: [id, 1] } };
    }
    sessions.windowsKept = kept;
    niri.windows = listed;
    niri.revision += 1;
}

// The shell's `sessions` with no decider to ask of a start: each start on
// a quest is left as one nobody holds and no host takes, begun as it is
// pressed, for a case of what a start does from there. What a start does
// with the decider's answer is sessions-start-goes-to-holder.qml's.
function undecided(sessions) {
    sessions.asksStart = asked => sessions.begunHere(asked.quest, asked.folder, asked.chose,
        asked.press);
}

// What stands at the one address's name, read afresh through `view`, a
// file view on it that blocks to load: the words of a plain file laid
// there, and none while it is a socket or nothing is there.
function nameRead(view) {
    view.reload();
    return view.text().trim();
}


// Whether a step's end is in for its case to judge: what came of it,
// `said`, is what it `meant`, or it began ten seconds before now, long
// past any end a stand-in that answers at once brings.
function stepEnded(said, meant, began) {
    return JSON.stringify(said) === JSON.stringify(meant) || Date.now() - began >= 10000;
}

// An ostiole's window as the one address lists it (modules/portal/contract),
// on the cell at `address`, or on none for "".
function ostiole(process, terminal, address) {
    return { key: `window:${process}`, kind: "window", process, terminal,
        shows: address === "" ? null : { address, session: "s", name: address,
            machine: null },
        opening: null, typing: "window", focused: false, touched: 1796680000000 + process,
        buffers: [], since: 1796680000000 };
}

// What the node answers an ask over the daemon interface: the sessions to a
// watch of them, nothing to a watch of anything else, that it steered what
// it was asked to, and that it runs to the rest.
function answered(ask, sessions) {
    if (ask.ask === "watch") {
        return { id: ask.id, records: ask.kind === "session" ? sessions : [] };
    }
    if (ask.ask === "steer") {
        return String(ask.address).endsWith("DENIED")
            ? { id: ask.id, error: { message: "its holder can't be reached" } }
            : { id: ask.id, steered: { machine: sessions[0]?.machine ?? "" } };
    }
    return { id: ask.id, version: 1, domain: "node", state: "running" };
}
