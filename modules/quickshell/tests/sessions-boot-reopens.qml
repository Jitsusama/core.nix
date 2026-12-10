pragma ComponentBehavior: Bound
// Brings the last boot's sessions back as the shell first starts in a boot
// under Sessions (modules/quickshell/Sessions.qml's bootBrings), with niri
// stood in (modules/quickshell/tests/stand-ins/hosted-reopen-niri.qml) and
// the agents daemon stood in here. The boot the shell last started in is
// written as an earlier one before Sessions is made, so it finds another
// boot noted than this; the daemon then offers three the boot before ended,
// one of them with its folder gone, and one carried here, with the earlier
// boot's places kept. With no press, Reopen Them All's walk is begun over
// the two that can be reopened, each to open unfocused, the boot's other
// windows waiting to be put back; the one carried and the one whose folder
// is gone are left, and the shell notes this boot as the one it started in.
// Which sessions come, and when none does, is settled as rows in
// places.qml (SessionStarts.bootsOwn). It exits 0 once that holds, and
// otherwise 1, saying what didn't.
import qs
import Quickshell
import Quickshell.Io
import QtQuick
import "Expect.js" as Expect
import "screens-cases.js" as ScreensCases

ShellRoot {
    id: root

    property string stage: "noting"
    readonly property var laptop: ({ make: "Lark", model: "Book", serial: "1", logical: {} })
    readonly property var monitor: ({ make: "Gull", model: "Wide", serial: "2", logical: {} })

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

    // What the agents daemon serves: the last boot's three, the one
    // carried, the boot they're of, its places and how many it ended.
    function records() {
        const session = (id, title) => ({ id, address: id.slice(2).toUpperCase(), title,
            cwd: Quickshell.env("HOME"), lostAt: 1 });
        const offered = [["boot", session("s-sat", "Sat"), {}],
            ["boot", session("s-held", "Held"), {}],
            ["boot", session("s-adrift", "Adrift"), { gone: true }],
            ["carried", session("s-ferry", "Ferry"), {}]];
        return offered.map(([way, one, row], at) => ({ key: `reopen:agents:${one.id}`,
            kind: "reopen", order: (at + 1) * 1024, way, session: one, row }))
            .concat([{ key: "restoring:agents", kind: "restoring",
                restoring: { boot: "an-earlier-boot" } },
            { key: "arrangement:agents", kind: "arrangement", arrangement: { v: 1,
                boots: { "an-earlier-boot": { "s-sat": { output: "Virtual-2", workspace: 1,
                    column: 1, tile: 1 } } },
                others: { "an-earlier-boot": [{ app: "slack", title: "Slack" }] } } },
            { key: "to-reopen:agents", kind: "to-reopen", toReopen: { side: "4", note: "",
                there: 3, gone: 1, lastBoot: 3, allSide: "", allItems: [] } }]);
    }

    SocketServer {
        active: true
        path: `${Quickshell.env("XDG_RUNTIME_DIR")}/daemons/agents.sock`
        handler: Socket {
            id: asking
            parser: SplitParser {
                onRead: line => {
                    const ask = JSON.parse(line);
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

    function check() {
        try {
            if (stage === "noting") {
                noted.setText("an-earlier-boot\n");
                stage = "docked";
            } else if (stage === "docked") {
                ScreensCases.docked(Sessions, Niri);
                stage = "looked";
            } else if (stage === "looked") {
                looked();
            }
        } catch (error) {
            Expect.fail(error.message);
        }
    }

    // niri answers each look at its screens; the walk is begun by none of
    // this file's doing, once the daemon's records are all heard.
    function looked() {
        ScreensCases.answerOutputs(Niri, { "Virtual-1": root.laptop,
            "Virtual-2": root.monitor });
        if (Sessions.bootOnce.brought === null || Sessions.reopening === null)
            return;
        Expect.same("the shell found the boot it last started in", Sessions.bootBefore,
            "an-earlier-boot");
        noted.reload();
        Expect.same("and notes this boot as the one it started in",
            [noted.text().trim() === Sessions.bootId, Sessions.bootId !== ""], [true, true]);
        Expect.same("the last boot's two that can be reopened come back with no press, "
            + "not the one whose folder is gone nor the one carried here",
            Sessions.bootOnce.brought, ["s-sat", "s-held"]);
        const walked = Sessions.reopening.queue;
        Expect.expect("each still to open is the walk's own, to open unfocused and told as "
            + "Reopen Them All tells it",
            walked.length > 0 && walked.every(next => next.one.quiet === true
                && next.told === Sessions.carryOn
                && Sessions.bootOnce.brought.includes(next.one.id)),
            JSON.stringify(walked));
        Expect.same("and the boot's other windows wait to be put back, as his press has them",
            Sessions.puttingBack?.boot, "an-earlier-boot");
        Expect.same("once brought, the shell reads none left to bring, so none comes twice",
            Sessions.bootsOwn, { go: [], waits: "" });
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
            + `${Sessions.restoring.boot}, walk ${JSON.stringify(Sessions.reopening)}`)
    }
}
