pragma ComponentBehavior: Bound
// Drives the talks Agents shows (modules/quickshell/launcher/
// Orchestrators.qml) through Quickshell itself, over a stand-in for the
// realm's node that serves each talk as one record of its lines, as
// mycelium's does (its PROTOCOL.md, The Daemon Interface). Each talk is
// heard by its session's address, in either case, newest first; a line
// its session writes, told as only what differs, moves it on to its
// reply; one made since is heard; and one the node lets go goes. The
// orchestrators' file is read as it's written, the launcher shut. It
// exits 0 once every case holds, and otherwise 1, saying which didn't.
import qs
import Quickshell
import Quickshell.Io
import QtQuick
import "launcher" as Launcher

ShellRoot {
    id: root

    property string waiting: "the talks heard"

    function expect(what, holds, said) {
        if (!holds)
            throw new Error(`${what}: ${said}`);
    }

    function fail(message) {
        console.warn(`FAIL ${message}`);
        Qt.callLater(() => Qt.exit(1));
    }

    QtObject {
        id: theLauncher

        property bool open: false
        function enter(row) {
        }
    }

    Launcher.Orchestrators {
        id: orchestrators

        launcher: theLauncher
        settings: ({ name: "orchestrators" })
        onTalksChanged: Qt.callLater(root.check)
        onListedChanged: Qt.callLater(root.check)
    }

    // The harness's file beside the shell, written as the harness does.
    FileView {
        id: orchestratorsFile
        path: `${Sessions.state}/quest-workflow/orchestrators.json`
        printErrors: false
    }

    // Nothing here waits forever: a case that never comes fails, by name.
    Timer {
        running: true
        interval: 30000
        onTriggered: root.fail(`never came: ${root.waiting}`)
    }

    function heard(address) {
        return orchestrators.talksOf(address).map(talk => talk.name).join(", ");
    }

    // A talk as the node serves it: its address, its id and its lines.
    function talk(address, id, lines) {
        return { key: `talk:${address}/${id}`, kind: "talk", heard: Date.now(),
            address: address, id: id, lines: lines };
    }
    function delivered(at, words) {
        return { stage: "delivered", at: `2026-10-29T10:${at}:00Z`, text: words };
    }

    function check() {
        try {
            if (root.waiting === "the talks heard") {
                if (heard("A003") === "" || heard("A117") === "")
                    return;
                expect("each talk is heard by its session's address, newest first",
                    heard("a003") === "check the lights, wrap up the release", heard("a003"));
                expect("an inbox's talks are its own", heard("A117") === "look at the disk",
                    heard("A117"));
                // A talk record is a session's own file: one at a long s isn't filed
                // with the session at the S, nor under any name.
                expect("a talk record at a name out of an address's shape is no session's talk",
                    heard("S120") === "the real one" && heard("\u017f120") === ""
                        && Object.keys(orchestrators.talks).every(name => /^[A-Z0-9]+$/.test(name)),
                    JSON.stringify([heard("S120"), Object.keys(orchestrators.talks)]));
                // The record of how a session took an answer of his is no talk, though
                // its delivered line holds words: none is listed, none folded for the
                // rows and drafts that read the talks whole, and one named almost so is
                // a talk as any other. So is one whose id is a list holding an answer's:
                // only text names one (tests/talk-answers.qml holds the rule's edges), and
                // an id that isn't text is kept as none, as the agents daemon reads it.
                expect("the record of how a session took an answer is no talk of its session's,"
                    + " and one named almost so is, as is one whose id is a list holding one",
                    orchestrators.talks.A117.length === 1
                        && heard("A118") === "named almost as an answer"
                        && heard("A119") === "a list for its id"
                        && orchestrators.talks.A119[0].id === "",
                    JSON.stringify([orchestrators.talks.A117, heard("A118"),
                        orchestrators.talks.A119]));
                expect("a talk delivered says so", orchestrators.talksOf("A117")[0].side
                    === orchestrators.stageSaid({ stage: "delivered", after: "" }),
                    orchestrators.talksOf("A117")[0].side);
                // Each is a step and no act, so a closed orchestrator's drawer
                // names its own acts and never runs on into its talks.
                expect("each of an orchestrator's talks is marked a step and no act",
                    orchestrators.talksOf("A003").every(talk => talk.stepOnly === true)
                    && orchestrators.talksOf("A003").length === 2,
                    JSON.stringify(orchestrators.talksOf("A003").map(talk => talk.stepOnly)));
                root.waiting = "the reply heard";
                tell({ changed: [{ key: "talk:A117/t-3", lines: [delivered("20", "look at the disk"),
                    { stage: "replied", text: "It has room." }] }] });
            } else if (root.waiting === "the reply heard") {
                const told = orchestrators.talksOf("A117")[0];
                if (told?.reads !== "It has room.")
                    return;
                expect("a line its session writes moves it on", told.side
                    === orchestrators.stageSaid({ stage: "replied", after: "" }), told.side);
                root.waiting = "the talk made since";
                tell({ changed: [talk("A050", "t-4", [delivered("30", "keep the lamp lit")])] });
            } else if (root.waiting === "the talk made since") {
                if (heard("A050") === "")
                    return;
                expect("a talk made since is heard", heard("A050") === "keep the lamp lit",
                    heard("A050"));
                root.waiting = "the talk let go";
                tell({ gone: ["talk:A003/t-1"] });
            } else if (root.waiting === "the talk let go") {
                if (heard("A003") !== "check the lights")
                    return;
                root.waiting = "the orchestrators read while shut";
                orchestratorsFile.setText(JSON.stringify({ orchestrators: [
                    { address: "A003", quest: "QEST-A", title: "A lit" },
                    { address: "B001", quest: "QEST-B", title: "B lit" }] }));
            } else if (root.waiting === "the orchestrators read while shut") {
                if (orchestrators.listed[0]?.title !== "A lit")
                    return;
                console.log("PASS the talks are heard from the node");
                Qt.callLater(() => Qt.exit(0));
            }
        } catch (error) {
            root.fail(error.message);
        }
    }

    // The node's end of the shell's watch, so the node can tell it more.
    property var answering: null
    property var watchId: null

    // Tells the shell's watch a change, as the node does.
    function tell(change) {
        answering.write(`${JSON.stringify(Object.assign({ id: root.watchId }, change))}\n`);
        answering.flush();
    }

    // A stand-in for the machine's node, speaking the daemon interface:
    // hello, and a watch of talks answered with each whole, then each
    // change saying only what differs.
    SocketServer {
        active: true
        path: Sessions.nodePath
        handler: Socket {
            id: connection
            parser: SplitParser {
                onRead: line => {
                    const ask = JSON.parse(line);
                    let answer;
                    if (ask.ask === "hello") {
                        answer = { id: ask.id, version: 1, domain: "node", state: "running" };
                    } else if (ask.ask === "watch" && ask.kind === "talk") {
                        // The connection watching talks, which is told each
                        // change, among those pi's source makes to the node.
                        root.answering = connection;
                        root.watchId = ask.id;
                        answer = { id: ask.id, records: [
                            root.talk("A003", "t-1", [root.delivered("00", "wrap up the release")]),
                            root.talk("A003", "t-2", [root.delivered("10", "check the lights")]),
                            root.talk("A117", "t-3", [root.delivered("20", "look at the disk")]),
                            root.talk("S120", "t-8", [root.delivered("21", "the real one")]),
                            root.talk("\u017f120", "t-9",
                                [root.delivered("22", "the lookalike's")]),
                            // How A117 took an answer of his, its delivered line holding
                            // words as a talk's does, and a talk named almost so.
                            root.talk("A117", "answer-1796851844785-2",
                                [root.delivered("25", "merge it")]),
                            root.talk("A118", "answer-01-2",
                                [root.delivered("26", "named almost as an answer")]),
                            root.talk("A119", ["answer-5-5"],
                                [root.delivered("27", "a list for its id")])
                        ] };
                    } else if (ask.ask === "watch"
                        && ["session", "run", "machine"].includes(ask.kind)) {
                        // pi's source watches its sessions and runs too, and
                        // the realm's machines for the mark of whether Joel is
                        // at his desktop, which this node holds none of.
                        answer = { id: ask.id, records: [] };
                    } else {
                        root.fail(`an ask the talks have no need of: ${line}`);
                        answer = { id: ask.id, error: { code: "unknown-ask", message: line } };
                    }
                    connection.write(`${JSON.stringify(answer)}\n`);
                    connection.flush();
                }
            }
        }
    }
}
