.pragma library

// Who holds the hypha a start names: what the harness's decider says of
// it, the row of the shell's that is that session, and the words that
// ask only that (Sessions.qml's startAsked, holderAsked and holderGoneTo).
// Kept apart from SessionStarts.js, which makes the start's words and has
// no room for more.

// What the harness's decider says last of a start on a hypha a session
// holds already (harness/scripts/spawn-decide.ts, its `--start` and its
// `--holder`): `held <address> <machine> <session-id> <live|parked>`, one
// space between each, the address or the machine `-` where it can say
// none. Null for any other line, `hosted` among them, and for one out of
// that shape, which names nobody to go to. A second session on a hypha
// one holds is what Joel forbade on 17 Dec 2026: "No session is started
// onto a hypha another live session extends, except to take that
// session's place".
function said(last) {
    const words = String(last ?? "").split(" ");
    if (words.length !== 5 || words[0] !== "held" || words.includes("")) {
        return null;
    }
    const [, address, machine, id, standing] = words;
    if (standing !== "live" && standing !== "parked") {
        return null;
    }
    const none = word => (word === "-" ? "" : word);
    return { address: none(address), machine: none(machine), id: none(id),
        parked: standing === "parked" };
}

// The row of the session the decider named (said, above), among those
// `running` and those `parked` as Sessions.qml lists them: the one at
// its address, else the one whose pi runs under its id, as one with a
// record and no presence is named by its id alone; of either, one
// running before one parked, whichever the decider said it was, since
// the row is what Go To and a wake act on. `resting` is the row to wake
// first, null for one running, and the whole is null where no row is it.
function among(running, parked, held) {
    const at = one => held.address !== "" && String(one.address ?? "") === held.address;
    const by = one => held.id !== "" && String(one.presence?.session ?? "") === held.id;
    for (const is of [at, by]) {
        const live = running.find(is);
        if (live !== undefined) {
            return { session: live, resting: null };
        }
        const resting = parked.find(is);
        if (resting !== undefined) {
            return { session: resting, resting };
        }
    }
    return null;
}

// The words that ask the decider, `decider` as Sessions.qml runs it, only
// who holds `quest`, opening nothing whatever the harness's settings say:
// asked before a start on another machine, which the decider's `--start`
// would open in this machine's host where sessions start hosted.
function asked(decider, quest) {
    return ["env", `QUEST_WORKFLOW_AUTOLOAD_ID=${quest}`].concat(decider, ["--holder"]);
}
