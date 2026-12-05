// Drives the launcher's Asked For (modules/cadence/Asked.qml) over what the
// cadence-spec daemon itself serves, through Quickshell itself, with a
// stand-in for cadence (modules/cadence/tests/asked-stand-in.sh). Before the
// daemon has answered, "asked" says it's still asking rather than nothing.
// With ASKED_READ=rows the daemon serves two seats and a head saying two of
// three have no one on them, which Asked For gives as the daemon says it,
// warning, a row a seat in the order served, each a step in to what it has
// open. With no Agents to talk through, a seat says once that it has no
// session to talk to and Return on what it has open copies his words; once
// Agents holds a seat's session, that seat says nothing of it and Return
// talks to it, as Agents makes the talk, while the other seat stays as it
// was. With ASKED_READ=unread cadence can't run, and the daemon heads Asked
// For unread in the launcher's words, which it gives as a warning with no
// rows, rather than asking forever. Either way, once the daemon stops
// answering, "asked" is no answer of its own, so the launcher says the
// daemon is down rather than showing what it last held (round 6 on #6875,
// F112). It exits 0 once every case holds, and otherwise 1, saying which
// didn't.
import qs
import Quickshell
import Quickshell.Io
import QtQuick
import "launcher" as Launcher
import "Expect.js" as Expect

PlaceCase {
    id: root

    readonly property bool unread: Quickshell.env("ASKED_READ") === "unread"

    // What a seat with no session says, as the launcher's words have it.
    readonly property string unreached: "no session to talk to"

    // The launcher as Asked For asks it: open, with "asked" typed, so the
    // daemon is watched.
    launcher.typed: "asked"

    Launcher.Asked {
        id: asked
        settings: ({ name: "asked" })
        launcher: root.launcher
    }

    // Agents as Asked For asks it, holding the first seat's session alone
    // and making its talk an act that names who it talks to.
    QtObject {
        id: agents

        function sessionAt(address) {
            return address === "SEAT01" ? { address: address } : null;
        }

        function sessionAct(session, id) {
            return { name: `${id} to ${session.address}` };
        }
    }

    // The daemon, as its unit runs it, asking the stand-in for the rows;
    // what it says of itself goes on the check's log. It starts once the
    // first case has read Asked For with no daemon yet.
    Process {
        id: daemon

        running: false
        command: [Quickshell.env("CADENCE_SPEC"), `${root.runtime}/daemons/cadence-spec.sock`,
            Quickshell.env("CADENCE"), Quickshell.env("WORDS")]
        stderr: SplitParser {
            onRead: line => console.warn(`cadence-spec: ${line}`)
        }
    }

    Until {
        id: waits
    }

    // What a row steps into, as the launcher reads it.
    function inside(row) {
        return (typeof row?.targets === "function" ? row.targets() : row?.targets) ?? [];
    }

    // Once the daemon is gone, Asked For gives no answer of its own.
    function gone() {
        daemon.running = false;
        waits.until("the daemon not answering", () => asked.served.state === "not answering",
            () => {
                expect("a daemon not answering gives no answer of Asked For's own",
                    asked.answer("asked") === null, asked.answer("asked")?.headline);
                Qt.exit(0);
            });
    }

    // Its seats with no Agents to talk through: each says so once, and
    // what it has open copies his words.
    function unheld() {
        const said = asked.answer("asked");
        expect("the head as the daemon says it", said?.headline === "2 of 3 with no one on it",
            said?.headline);
        expect("warning while a seat isn't on what it has", said?.warns === true, said?.warns);
        expect("wearing the alert glyph", said?.glyph === Theme.glyph.failed, said?.glyph);
        const seats = said?.rows ?? [];
        same("a row a seat, in the order served", seats.map(row => row.name),
            ["Split the Launcher's Words", "Keep the Bar Fast"]);
        same("each saying once that it has no session", seats.map(row => row.note),
            [root.unreached, root.unreached]);
        expect("a seat steps in", seats[0]?.verb === "more", seats[0]?.verb);
        const open = inside(seats[0]);
        same("to what it has open, in his words", open.map(row => row.name),
            ["why is every word in one file", "say what moved"]);
        same("none saying again that its seat has no session", open.map(row => row.note),
            ["", ""]);
        expect("Return on one copies his words, with nobody to talk to",
            open[0]?.copies?.() === "why is every word in one file", open[0]?.copies?.());
        expect("and is no talk", open[0]?.returns === undefined, open[0]?.returns?.name);
    }

    // Once Agents holds the first seat's session, its rows are made again:
    // Return talks to it, and the seat Agents doesn't hold stays as it was.
    function held() {
        asked.agents = agents;
        waits.until("the first seat's session held", () => asked.reached === "SEAT01", () => {
            const seats = asked.answer("asked")?.rows ?? [];
            same("a seat with a session says nothing of it, the other still does",
                seats.map(row => row.note), ["", root.unreached]);
            const open = inside(seats[0]);
            expect("Return on what it has open talks to its seat, as Agents makes it",
                open[0]?.returns?.name === "talk to SEAT01", open[0]?.returns?.name);
            const other = inside(seats[1]);
            expect("what the other seat has open still copies his words",
                other[0]?.copies?.() === "the bar is slow", other[0]?.copies?.());
            root.gone();
        });
    }

    Component.onCompleted: {
        // Until says what a stage threw; these run before any stage. An
        // answer holds its provider, so each says only what it's read by.
        try {
            const before = asked.answer("asked");
            expect("before the daemon answers, Asked For says it's still asking",
                before?.headline === "\u2026" && before?.asking === true,
                `${before?.headline} asking ${before?.asking}`);
            expect("words that don't ask it are no answer", asked.answer("weather") === null,
                asked.answer("weather")?.headline);
        } catch (error) {
            Expect.fail(Expect.thrown(error));
            return;
        }
        daemon.running = true;
        waits.until("Asked For's head served", () => asked.headed, () => {
            if (root.unread) {
                const said = asked.answer("asked");
                expect("cadence unread is headed unread, in the launcher's words",
                    said?.headline === "can't read what you asked for now", said?.headline);
                expect("and warns", said?.warns === true, said?.warns);
                same("with no rows", (said?.rows ?? []).map(row => row.name), []);
                root.gone();
                return;
            }
            root.unheld();
            root.held();
        });
    }
}
