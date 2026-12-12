.pragma library

// Who brings back each session the last boot ended on this machine, as
// Sessions.qml asks before it begins one. Its node says who begins it
// again and the fence it ran in, and the agents daemon lays that on the
// session's record to reopen with a verdict of its own (modules/agents's
// returning.rs: `returning`, and in it `by`), so the shell weighs no
// fence and reads none of the node's rows for it. Until 2026-12-11 the
// shell walked every session the boot ended and asked each one's start,
// whoever else was beginning it.

const WHO = ["node", "hold", "shell", "press", "none"];

// The verdict on `one`, an entry to reopen: `node`, its node begins it;
// `hold`, its row names a hold that resumes it already, which a window
// joins; `shell`, the shell does, by itself after a boot and at his
// press; `press`, only his press, since it ran in a fence or its node
// says no word the daemon knows of who begins it; `none`, nothing here,
// since its node and the harness's list don't agree on a fence it ran
// in. "" where its record says no return at all, as under a node from
// before the word: the shell does then as it did before the word. A
// return with no verdict the shell knows is nothing's to begin: the
// daemon lays one on every return, and until #9897's round one it
// couldn't read was begun by the shell by itself.
function by(one) {
    if (one?.returning === undefined) {
        return "";
    }
    const said = one.returning?.by;
    return WHO.includes(said) ? said : "none";
}

// Whether `one` comes back in a walk, `pressed` where his press began
// it and not the boot's own start: one nothing here may begin never
// does, and one that ran in a fence only at his press (KP0L6A,
// 2026-12-11: by itself the shell begins only what ran in no fence).
function comes(one, pressed) {
    const who = by(one);
    return who !== "none" && (pressed === true || who !== "press");
}

// Why one that doesn't come in a walk is left, as the journal says it
// after "not reopened, since".
function left(one) {
    if (by(one) === "none") {
        return "nothing here may begin it, its node and its record not "
            + "saying one fence it ran in, as its row says";
    }
    return ["fence", "strict"].includes(one.returning?.ran)
        ? "it ran in a fence, which only his press begins it in again"
        : "only his press begins it again, as its row says";
}

// Whether the shell asks no start of `one` and begins no holder of it,
// however long its node takes: its node begins it, and a window joins
// the hold its node comes to list; or its row names a hold already,
// which a window joins whoever began it (Q6MSGA and KP0L6A, 2026-12-11).
function nodes(one) {
    return ["node", "hold"].includes(by(one));
}

// This machine's node's word on its first look of this boot at the
// sessions the boot before ended, among the machines' records
// `machines`, this one the record that says it is here or bears its
// name `machine` (as SessionLines.markedAway finds it): true once it is
// over and each session says its return, false until then, and undefined
// where no record of this machine says either, as a node from before
// the word leaves it. `machines` is null while its node hasn't yet said
// its machines, and so is the answer.
function lookOver(machines, machine) {
    if (machines === null) {
        return null;
    }
    const here = machines.find(one => one?.here === true
        || (machine !== "" && one?.name === machine));
    return typeof here?.first_look_over === "boolean" ? here.first_look_over : undefined;
}

// Whether a boot's own walk waits on that look: its node hasn't yet said
// its machines, so whether it has the word isn't known; or it says the
// look isn't over, and one the boot ended here says no return yet, which
// its node may not have read, or is one its node begins that names no
// hold yet: a walk that went on past it placed the next window where its
// own belonged, both then opening in one place (the boot's machine test
// with the word off, 2026-12-11). Nothing waits on a node that says
// neither.
function awaited(over, lost) {
    return over === null || (over === false && lost.some(one => one.machine === undefined
        && (one.returning === undefined
            || (nodes(one) && typeof one.returning.hold !== "string"))));
}
