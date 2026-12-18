pragma ComponentBehavior: Bound
// Holds what the shell does with a rehearsal's want (modules/quickshell/Sessions.qml,
// Daemon.qml and Rehearsals.js), with the machine's node, the agents daemon and niri
// stood in. A rehearsal is a session its node started as one, and what it asks is
// never the person's: the agents daemon serves it under a kind of its own,
// `rehearsal-want`, which no watch of the shell asks for, and never as a `want`.
//
// While the daemon has answered nothing, a session's ask is left off what waits on
// the person only where its node's record and its presence's want both say
// rehearsal and its kind is a question or a blocked run: one word alone, or a yes
// asked, leaves its row. Once the daemon answers, a `want` bearing the mark is
// never held, so it stops no session, rings no bell, is no row of an unheard ask
// and counts for nothing in For You, and one held that comes to bear it is let go;
// a rehearsal's want served under its own kind is no row either; and a session
// both words say a rehearsal shows its row where the daemon serves a `want` of
// it, and leaves again once the daemon serves none. Every case is weighed, and
// those that failed are said together, so one that fails hides none after it. It
// exits 0 once all hold, and otherwise 1, saying which didn't.
import qs
import Quickshell
import Quickshell.Io
import QtQuick
import "Expect.js" as Expect
import "go-to-cases.js" as GoToCases

// The shell's own sessions and For You's holding, beside the stand-ins at
// this file's end.
ShellRoot {
    id: root

    // Where the cases are: before the daemon answers, once it has, and once it
    // has told its change.
    property string stage: "silent"
    // Each case that didn't hold, with what was held instead.
    property var failed: []
    function hold(what, holds, said) {
        if (!holds)
            failed = failed.concat([`${what}: ${said}`]);
    }

    // A session here that asks `wants`, as the node's record tells of it, with
    // whatever else its record says at its top level.
    function asking(address, wants, more) {
        const id = `s-${address.toLowerCase()}`;
        return GoToCases.record(Sessions.machine, id, Object.assign({
            presence: { session: id, addresses: [address], wants }
        }, more));
    }
    function question(more) {
        return Object.assign({ kind: "question", said: "Which tide?",
            since: "2026-12-01T00:00:00.000Z" }, more);
    }
    // The sessions the node holds: one that asks nothing, which the daemon serves
    // a marked want of; one both words say a rehearsal; one the same, which the
    // daemon serves a want of; one only its presence's want marks; one only its
    // node marks; one both mark that asks a yes; and one that asks as any does.
    readonly property var sessions: [
        GoToCases.held(Sessions.machine, "s-faulty", "FAULTY"),
        asking("REHRSL", question({ rehearsal: true }), { rehearsal: true }),
        asking("DISAGR", question({ rehearsal: true }), { rehearsal: true }),
        asking("HALFWD", question({ rehearsal: true }), {}),
        asking("ROWWRD", question({}), { rehearsal: true }),
        asking("APPRVL", { kind: "approval", said: "Push it?", rehearsal: true,
            since: "2026-12-01T00:00:00.000Z" }, { rehearsal: true }),
        asking("REAL01", question({}), {})
    ]

    // What the agents daemon serves of them, as its want records: an ordinary
    // want of two, one a session both words say a rehearsal; two bearing the
    // mark, which it never should, one that rings and one of a session unheard;
    // one unheard and unmarked, which a change then marks; and a rehearsal's
    // want under its own kind, which no watch asked for.
    function want(address, more) {
        return Object.assign({ key: `want:agents:${address}`, kind: "want", address,
            since: new Date().toISOString(), rings: false, known: `${address} question-1`,
            wants: "question", said: "Which tide?" }, more);
    }
    function served() {
        return [want("REAL01", {}), want("DISAGR", {}),
            want("FAULTY", { rehearsal: true, rings: true }),
            want("GONE01", { rehearsal: true, unheard: true }),
            want("HELD02", { unheard: true }),
            Object.assign(want("REHRSL", { rehearsal: true, unheard: true, rings: true }),
                { key: "rehearsal-want:agents:REHRSL", kind: "rehearsal-want" })];
    }

    // The shell's watch of wants, kept unanswered until the first cases are
    // weighed: { id, socket }.
    property var wantWatch: null
    function tell(lines) {
        for (const one of lines)
            wantWatch.socket.write(`${JSON.stringify(one)}\n`);
        wantWatch.socket.flush();
    }

    function addresses(sessions) {
        return sessions.map(one => String(one.address)).sort().join(" ");
    }
    // Whether the shell holds a want of the session at `address`.
    function holdsWant(address) {
        return Sessions.wants[address] !== undefined;
    }

    function check() {
        try {
            if (stage === "silent")
                silent();
            else if (stage === "served")
                answered();
            else if (stage === "changed")
                changed();
        } catch (error) {
            Expect.fail(Expect.thrown(error));
        }
    }

    // Before the daemon answers: every session listed, the watch asked and
    // nothing served.
    function silent() {
        if (Sessions.running.length < sessions.length || wantWatch === null)
            return;
        hold("with the daemon silent, an ask both words say a rehearsal's is left off, and "
            + "one word alone, or a yes asked, leaves its row",
            addresses(Sessions.wanting) === "APPRVL HALFWD REAL01 ROWWRD",
            addresses(Sessions.wanting));
        stage = "served";
        tell([{ id: wantWatch.id, records: served() }]);
    }

    // Once the daemon has answered whole.
    function answered() {
        if (!holdsWant("REAL01"))
            return;
        hold("a want bearing a rehearsal's mark is never held",
            !holdsWant("FAULTY") && !holdsWant("GONE01") && holdsWant("HELD02"),
            Object.keys(Sessions.wants).sort().join(" "));
        hold("so it stops no session and rings no bell",
            addresses(Sessions.stopped) === "" && Sessions.rung === ""
                && Object.keys(Sessions.rings).length === 0,
            JSON.stringify([addresses(Sessions.stopped), Sessions.rung,
                Object.keys(Sessions.rings)]));
        hold("and is no row of an unheard ask", addresses(Sessions.unheardAsks) === "HELD02",
            addresses(Sessions.unheardAsks));
        hold("a rehearsal's want served under its own kind is held as no want",
            !holdsWant("REHRSL") && !Sessions.unheardAsks.some(one => one.address === "REHRSL"),
            JSON.stringify([Object.keys(Sessions.wants), addresses(Sessions.unheardAsks)]));
        hold("an ask both words say a rehearsal's shows its row where the daemon serves a "
            + "want of it",
            addresses(Sessions.wanting) === "APPRVL DISAGR HALFWD REAL01 ROWWRD",
            addresses(Sessions.wanting));
        hold("For You counts the five rows and the one unheard ask, and nothing marked",
            ForYouHolds.count === 6, ForYouHolds.count);
        stage = "changed";
        // The unheard want comes to bear the mark, the marked one is said
        // again, and the daemon serves no want of the rehearsal any more.
        tell([{ id: wantWatch.id, gone: ["want:agents:DISAGR"], changed: [
            want("HELD02", { unheard: true, rehearsal: true }),
            want("FAULTY", { rehearsal: true, rings: true, said: "Which shore?" })] }]);
    }

    // Once the daemon's change is taken.
    function changed() {
        if (holdsWant("DISAGR"))
            return;
        hold("a want held that comes to bear the mark is let go",
            !holdsWant("HELD02") && addresses(Sessions.unheardAsks) === "",
            JSON.stringify([Object.keys(Sessions.wants), addresses(Sessions.unheardAsks)]));
        hold("a marked want said again is held no more than the first",
            !holdsWant("FAULTY") && addresses(Sessions.stopped) === "",
            JSON.stringify([Object.keys(Sessions.wants), addresses(Sessions.stopped)]));
        hold("an ask both words say a rehearsal's leaves again once the daemon serves no "
            + "want of it",
            addresses(Sessions.wanting) === "APPRVL HALFWD REAL01 ROWWRD",
            addresses(Sessions.wanting));
        hold("For You counts the four rows left", ForYouHolds.count === 4, ForYouHolds.count);
        stage = "done";
        if (failed.length > 0) {
            Expect.fail(failed.join("\nFAIL "));
            return;
        }
        console.log("a rehearsal's want reaches no list, bell or count");
        Qt.exit(0);
    }

    Timer {
        running: true
        repeat: true
        interval: 100
        onTriggered: root.check()
    }

    // The machine's node, stood in, holding the sessions.
    GoToNode {
        sessions: root.sessions
    }

    // What the agents daemon, stood in below, answers a line asked of it on
    // `socket`: hello, the watch of wants kept until the first cases are
    // weighed, and any other watch answered with nothing. A watch naming a
    // rehearsal's kind fails the case: the shell asks for none.
    function answer(line, socket) {
        const ask = JSON.parse(line);
        const kinds = [].concat(ask.kind ?? []);
        if (ask.ask === "watch" && kinds.includes("rehearsal-want"))
            Expect.fail(`a watch of the agents daemon asks for a rehearsal's wants: ${line}`);
        if (ask.ask === "watch" && kinds.includes("want")) {
            root.wantWatch = { id: ask.id, socket: socket };
            return;
        }
        socket.write(`${JSON.stringify(ask.ask === "hello"
            ? { id: ask.id, version: 1, domain: "agents", state: "answering" }
            : ask.ask === "watch" ? { id: ask.id, records: [] }
            : { id: ask.id })}\n`);
        socket.flush();
    }

    // The agents daemon, stood in over the daemon interface.
    SocketServer {
        active: true
        path: `${Quickshell.env("XDG_RUNTIME_DIR")}/daemons/agents.sock`
        handler: Socket {
            id: agentsAsk
            parser: SplitParser {
                onRead: line => root.answer(line, agentsAsk)
            }
        }
    }

    Timer {
        running: true
        interval: 50000
        onTriggered: Expect.fail(`still at ${root.stage}: ${root.failed.join("; ")}`)
    }
}
