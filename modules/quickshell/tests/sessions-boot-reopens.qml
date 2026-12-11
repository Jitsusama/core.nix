pragma ComponentBehavior: Bound
// Brings the last boot's sessions back as the shell first starts in a boot
// under Sessions (modules/quickshell/Sessions.qml's bootBrings), with niri
// stood in (modules/quickshell/tests/stand-ins/hosted-reopen-niri.qml) and
// the agents daemon and the realm's node stood in here. The boot the shell
// last started in is written as an earlier one before Sessions is made, so
// it finds another boot noted than this; the daemon then offers four the
// boot before ended, one of them with its folder gone and one another
// machine holds, and one carried here, with the earlier boot's places kept.
// With no press, Reopen Them All's walk is begun over the two held here
// that can be reopened: the one that had a window is opened classed as
// spawned, with no activation token, on its kept screen, niri asked to
// focus nothing, and told to carry on; the boot's other windows wait to be
// put back; the rest are left, and the shell notes this boot as the one it
// started in. Then the once itself: with none of the boot's left and the
// once put back by hand, as a first look that finds none has it, it is
// spent all the same, so one the daemon lists as the boot's afterwards is
// brought by nothing. Which sessions come, and when nothing is decided, is
// settled as rows in places.qml (SessionStarts.bootsOwn). It exits 0 once
// that holds, and otherwise 1, saying what didn't.
import qs
import Quickshell
import Quickshell.Io
import QtQuick
import "Expect.js" as Expect
import "screens-cases.js" as ScreensCases

ShellRoot {
    id: root

    property string stage: "noting"
    // The boot the shell is found to have last started in: shaped as the
    // kernel's id for one, and no boot the daemon restores.
    readonly property string before: "0b0b0b0b-0000-4000-8000-00000000000a"
    readonly property var laptop: ({ make: "Lark", model: "Book", serial: "1", logical: {} })
    readonly property var monitor: ({ make: "Gull", model: "Wide", serial: "2", logical: {} })
    // The line the shell watches the agents daemon on, to tell it changes.
    property var watched: null
    // Each hello the node hasn't answered yet, and whether it answers now.
    property var unanswered: []
    property bool nodeUp: false

    // The file the shell notes its boot in, written here before Sessions
    // is made and read again once it has started.
    FileView {
        id: noted
        path: Quickshell.statePath("started-in-boot")
        preload: false
        blockLoading: true
        blockWrites: true
        printErrors: false
    }

    function offer(way, id, fields, row, at) {
        const one = Object.assign({ id, address: id.slice(2).toUpperCase(), title: id,
            cwd: Quickshell.env("HOME"), lostAt: 1 }, fields);
        return { key: `reopen:agents:${id}`, kind: "reopen", order: at * 1024, way,
            session: one, row };
    }
    function counted(lastBoot) {
        return { key: "to-reopen:agents", kind: "to-reopen", toReopen: { side: "", note: "",
            there: lastBoot, gone: 0, lastBoot, allSide: "", allItems: [] } };
    }
    // What the agents daemon serves: the last boot's four, the one
    // carried, the boot they're of, its places and how many it ended.
    function records() {
        const far = { machine: "lighthouse",
            attach: ["ssh", "-t", "lighthouse", "mycelium", "attach", "s-far"] };
        return [offer("boot", "s-sat", {}, {}, 1), offer("boot", "s-held", {}, {}, 2),
            offer("boot", "s-adrift", {}, { gone: true }, 3), offer("boot", "s-far", far, {}, 4),
            offer("carried", "s-ferry", {}, {}, 5),
            { key: "restoring:agents", kind: "restoring", restoring: { boot: "an-earlier-boot" } },
            { key: "arrangement:agents", kind: "arrangement", arrangement: { v: 1,
                boots: { "an-earlier-boot": { "s-sat": { output: "Virtual-2", workspace: 1,
                    column: 1, tile: 1 } } },
                others: { "an-earlier-boot": [{ app: "slack", title: "Slack" }] } } },
            root.counted(4)];
    }
    // A change the daemon tells of what it serves.
    function tells(changed, gone) {
        root.watched.write(`${JSON.stringify({ id: "all", changed, gone })}\n`);
        root.watched.flush();
    }

    SocketServer {
        active: true
        path: `${Quickshell.env("XDG_RUNTIME_DIR")}/daemons/agents.sock`
        handler: Socket {
            id: asking
            parser: SplitParser {
                onRead: line => {
                    const ask = JSON.parse(line);
                    if (ask.ask === "watch")
                        root.watched = asking;
                    const answer = ask.ask === "hello"
                        ? { id: ask.id, version: 1, domain: "agents", state: "answering" }
                        : ask.ask === "watch" ? { id: ask.id, records: root.records() }
                        : { id: ask.id };
                    asking.write(`${JSON.stringify(answer)}\n`);
                    asking.flush();
                }
            }
        }
    }

    // The realm's node, which answers once the case lets it and holds no
    // session, so the shell then knows none running or parked here.
    function greets(line, id) {
        line.write(`${JSON.stringify({ id, version: 1, domain: "node", state: "answering" })}\n`);
        line.flush();
    }
    SocketServer {
        active: true
        path: `${Quickshell.env("XDG_RUNTIME_DIR")}/mycelium/harbour.sock`
        handler: Socket {
            id: nodeAsking
            parser: SplitParser {
                onRead: line => {
                    const ask = JSON.parse(line);
                    if (ask.ask === "hello" && root.nodeUp) {
                        root.greets(nodeAsking, ask.id);
                        return;
                    }
                    if (ask.ask === "hello") {
                        root.unanswered = root.unanswered.concat([{ line: nodeAsking,
                            id: ask.id }]);
                        return;
                    }
                    const answer = ask.ask === "watch" ? { id: ask.id, records: [] }
                        : { id: ask.id };
                    nodeAsking.write(`${JSON.stringify(answer)}\n`);
                    nodeAsking.flush();
                }
            }
        }
    }

    function check() {
        try {
            if (stage === "noting") {
                noted.setText(`${root.before}\n`);
                stage = "docked";
            } else if (stage === "docked") {
                ScreensCases.docked(Sessions, Niri);
                stage = "unheard";
            } else {
                root[stage]();
            }
        } catch (error) {
            Expect.fail(error.message);
        }
    }

    // The daemon's list is whole and the boot it restores named, but the
    // node hasn't answered: a look later nothing is decided, and then the
    // node answers.
    function unheard() {
        if (Sessions.lastBoot.length === 4 && Sessions.restoring.boot !== "")
            stage = "silent";
    }
    function silent() {
        Expect.same("nothing is decided or begun before the node has answered",
            [Sessions.bootOnce.brought, Niri.spawns], [null, []]);
        root.nodeUp = true;
        root.unanswered.forEach(one => root.greets(one.line, one.id));
        stage = "looked";
    }

    // niri answers each look at its screens; the walk is begun by none of
    // this file's doing, once the daemon and the node are heard, and is
    // looked at once it has begun the one that had a window.
    function looked() {
        ScreensCases.answerOutputs(Niri, { "Virtual-1": root.laptop,
            "Virtual-2": root.monitor });
        if (Sessions.bootOnce.brought === null || Niri.spawns.length === 0)
            return;
        Expect.same("the shell found the boot it last started in", Sessions.bootBefore,
            root.before);
        noted.reload();
        Expect.same("and notes this boot as the one it started in, once it has decided",
            [noted.text().trim() === Sessions.bootId, Sessions.bootId !== ""], [true, true]);
        Expect.same("the last boot's two held here that can be reopened come back with no "
            + "press: not the one whose folder is gone, the one another machine holds, nor "
            + "the one carried here", Sessions.bootOnce.brought, ["s-sat", "s-held"]);
        const spawned = Niri.spawns;
        Expect.expect("the one that had a window is opened classed as spawned, with no "
            + "activation token, which is how niri gives it no focus, and none other is",
            spawned.length === 1 && spawned[0].startsWith("env -u XDG_ACTIVATION_TOKEN ")
                && spawned[0].includes(" pi-spawned.") && !spawned[0].includes("pi-session.")
                && spawned[0].includes(" pi --session s-sat "), JSON.stringify(spawned));
        Expect.expect("it is told to carry on, as his press tells it",
            spawned[0].includes(Sessions.carryOn), spawned[0]);
        const opens = Niri.acts.filter(act => act.OpenNextWindowOn !== undefined);
        Expect.expect("niri is asked to open it on its kept screen, and to focus nothing",
            opens.length === 1
                && Niri.workspace(opens[0].OpenNextWindowOn.reference?.Id)?.output === "Virtual-2"
                && Niri.acts.every(act => Object.keys(act).every(key => !key.startsWith("Focus"))),
            JSON.stringify(Niri.acts));
        Expect.same("the boot's other windows wait to be put back, as his press has them",
            Sessions.puttingBack?.boot, "an-earlier-boot");
        Expect.same("once brought, the shell decides nothing more, so none comes twice",
            Sessions.bootsOwn, null);
        // None of the boot's is left, as the daemon says once each is back.
        root.tells([], ["s-sat", "s-held", "s-adrift", "s-far"]
            .map(id => `reopen:agents:${id}`).concat(["to-reopen:agents"]));
        stage = "emptied";
    }

    // The once is put back by hand, which stands this shell where a first
    // look that finds none of the boot's left stands.
    function emptied() {
        if (Sessions.lastBoot.length !== 0)
            return;
        Sessions.bootOnce.brought = null;
        Sessions.bootOnceRevision += 1;
        stage = "decided";
    }

    function decided() {
        if (Sessions.bootOnce.brought === null)
            return;
        Expect.same("with none of the boot's left to bring, the once is spent all the same",
            Sessions.bootOnce.brought, []);
        // One the daemon lists as the boot's afterwards, as one he stops
        // hours on is.
        root.tells([root.offer("boot", "s-later", {}, {}, 1), root.counted(1)], []);
        stage = "later";
    }

    function later() {
        if (Sessions.lastBoot.some(one => one.id === "s-later"))
            stage = "last";
    }

    // A look later than the one that heard it, so what it set going ran.
    function last() {
        Expect.same("one listed as the boot's after the once is spent is brought by nothing",
            [Sessions.bootsOwn, Sessions.bootOnce.brought,
                Niri.spawns.filter(one => one.includes("s-later"))], [null, [], []]);
        console.log("the shell's first start in a boot reopens what the boot before ended");
        Qt.exit(0);
    }

    // The daemon is heard and the screens learned on Sessions' own time, so
    // each step is looked at often rather than heard.
    Timer {
        interval: 100
        repeat: true
        running: true
        onTriggered: root.check()
    }

    Timer {
        interval: 20000
        running: true
        onTriggered: Expect.fail(`still at ${root.stage}: brought `
            + `${JSON.stringify(Sessions.bootOnce.brought)}, before ${Sessions.bootBefore}, `
            + `${Sessions.lastBoot.length} of ${Sessions.reopenPlace.lastBoot}, restoring `
            + `${Sessions.restoring.boot}, heard ${Sessions.node?.state}, spawns `
            + `${JSON.stringify(Niri.spawns)}, acts ${JSON.stringify(Niri.acts)}`)
    }
}
