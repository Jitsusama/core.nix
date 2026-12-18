// Drives looks Joel clears in For You (modules/quickshell/launcher/Now.qml)
// through Quickshell itself, with the to-do daemon (modules/to-do) stood in
// on its socket: it streams two looks, refuses to settle the first and
// settles the second. Each leaves For You in the act's own frame, by its
// name, with the daemon asked nothing while the launcher is open, where u
// takes the clear back; as the launcher closes the daemon is asked, and
// each shows cleared in that frame.
// The one refused is put back as it read, rather than shown done until a
// later reading brings it back with nothing said (Y2YBTS, 2026-11-10); the
// one settled stays cleared once the stream tells it so, with nothing of
// Joel's act left laid over it, and the daemon's word on it, the same look
// written its own way at its own moment, makes nothing new, so For You
// isn't drawn again a moment after the act's own frame. A served terminal
// look whose session is gone opened nothing, so the daemon is never asked
// to settle it, while one whose session is held is.
// It exits 0 once every case holds, and otherwise 1, saying which didn't.
pragma ComponentBehavior: Bound
import qs
import Quickshell
import Quickshell.Io
import QtQuick
import "launcher" as Launcher
import "Expect.js" as Expect

ShellRoot {
    id: root

    // When the looks came: an hour before the case runs, since a fixed date
    // grows three days old and goes quiet (Looks.js's QUIET_AFTER).
    readonly property string lookedAt: new Date(Date.now() - 60 * 60 * 1000).toISOString()

    function look(id, title, state) {
        return { key: `look:${id}`, kind: "look", look: { v: 1, id: id, kind: "page",
            at: root.lookedAt, target: "https://example.com", title: title,
            why: "Because.", state: state, session: "" } };
    }

    // A look as the daemon writes it settled: what it read, then the
    // state and how asked, and when it wrote it (modules/to-do's looked.rs).
    function settled(ask) {
        const record = root.look(ask.look, "Read B", ask.state);
        Object.assign(record.look, { how: ask.how, resolvedAt: new Date().toISOString() });
        return record;
    }

    // The text the act laid over the second look, in its own frame.
    property string clearedText: ""

    // The settle-look asks the stand-in was sent, by look.
    property var settles: []

    // The to-do daemon as the shell hears it: a hello, a watch of its
    // looks answered whole, and settle-look, refused for "a" and done for
    // any other, which it then tells its watch as changed.
    SocketServer {
        active: true
        path: `${Quickshell.env("XDG_RUNTIME_DIR")}/daemons/to-do.sock`
        handler: Socket {
            id: asked

            parser: SplitParser {
                onRead: line => {
                    const ask = JSON.parse(line);
                    let answers = [{ id: ask.id, ok: true }];
                    if (ask.ask === "hello") {
                        answers = [{ id: ask.id, version: 1, domain: "to-do",
                            state: "running" }];
                    } else if (ask.ask === "watch") {
                        answers = [{ id: ask.id, records: [root.look("a", "Read A", "waiting"),
                            root.look("b", "Read B", "waiting")] }];
                        root.watch = ask.id;
                    } else if (ask.ask === "settle-look") {
                        root.settles = root.settles.concat([ask.look]);
                        answers = ask.look === "a"
                            ? [{ id: ask.id, error: { code: "refused",
                                message: "the looks folder is read-only" } }]
                            : [{ id: ask.id, done: true }, { id: root.watch,
                                changed: [root.settled(ask)] }];
                    }
                    for (const answer of answers)
                        asked.write(`${JSON.stringify(answer)}\n`);
                    asked.flush();
                }
            }
        }
    }
    property string watch: "all"

    // The launcher as Now reads it, shut but while a look is cleared
    // (clear), with no other source, counting
    // each time it's asked to say a Go's session is gone to whoever hears
    // it (Launcher.qml's toldGone): this pins Now's call, by name, not the
    // launcher's own.
    QtObject {
        id: theLauncher

        property bool open: false
        property var held: []
        readonly property var sources: []
        property int goneTold: 0

        property var told: []

        function toldGone(moved) {
            goneTold += 1;
            told = told.concat([`gone, moved on: ${moved}`]);
            return "opened";
        }

        function wants(source) {
            return true;
        }
        function resolved(id) {
            return null;
        }
    }

    Launcher.Now {
        id: now

        launcher: theLauncher
        settings: ({ name: "on" })
    }

    function waitingFiles() {
        return JSON.stringify(now.looks.waiting.map(one => one.file));
    }

    // The looks To Look At lists, which stands in For You's Might
    // Interest You, each by its row's key.
    function listed() {
        const menu = now.waiting.verbs().find(each => each.key
            === "on:waitingOnYou:menu:interest");
        return menu?.verbs().find(each => each.key === "on:waitingOnYou:kind:look")?.verbs()
            ?? [];
    }
    function listedKeys() {
        return JSON.stringify(root.listed().map(each => each.key));
    }

    // Clears the look of `id` through its row's own act, in To Look At,
    // with the launcher open, and then shuts the launcher: the row has
    // left by then, and the daemon is asked only as it shuts.
    function clear(id) {
        theLauncher.open = true;
        const row = root.listed().find(each => each.key === `on:look:${id}`);
        const clearing = (row?.verbs?.() ?? []).find(each => each.key
            === `verb:on:look:clear:${id}`);
        Expect.expect(`look ${id}'s row offers to clear it`, clearing !== undefined,
            JSON.stringify((row?.verbs?.() ?? []).map(each => each.key)));
        // Its d outlasts the colon on a foot short of room (Standing.restYielding).
        Expect.expect(`and look ${id}'s clearing lasts on the foot`, clearing.lasts === true,
            clearing.lasts);
        const before = root.waitingFiles();
        clearing.run();
        Expect.expect(`look ${id} leaves To Look At in the act's own frame, the daemon asked `
            + "nothing and its file as it read while u can take the clear back",
            !root.listedKeys().includes(`on:look:${id}`) && !root.settles.includes(id)
                && root.waitingFiles() === before,
            `${root.listedKeys()}, asked ${JSON.stringify(root.settles)}, `
                + root.waitingFiles());
        theLauncher.open = false;
    }

    property int step: 0
    readonly property var steps: [
        {
            what: "the looks come from the daemon's stream, both waiting on Joel",
            holds: () => root.waitingFiles() === "[\"a.json\",\"b.json\"]"
        },
        {
            what: "cleared, the first shows so as the launcher shuts",
            run: () => {
                root.clear("a");
                Expect.expect("cleared, it shows so in the frame the launcher shut in",
                    root.waitingFiles() === "[\"b.json\"]", root.waitingFiles());
            },
            holds: () => root.settles.includes("a")
        },
        {
            what: "refused, it's put back as it read",
            holds: () => root.waitingFiles() === "[\"a.json\",\"b.json\"]"
                && now.looks.waiting[0].title === "Read A"
                && Object.keys(now.looksSettling).length === 0
                && root.listedKeys().includes("on:look:a")
        },
        {
            what: "the second, cleared, shows so as the launcher shuts",
            run: () => {
                root.clear("b");
                root.clearedText = now.lookTexts["b.json"] ?? "";
                Expect.expect("the second shows cleared in the frame the launcher shut in",
                    root.waitingFiles() === "[\"a.json\"]", root.waitingFiles());
            },
            holds: () => root.settles.includes("b")
        },
        {
            what: "settled and told so, it stays cleared with nothing of the act laid over it",
            holds: () => root.waitingFiles() === "[\"a.json\"]"
                && Object.keys(now.looksSettling).length === 0
                && JSON.parse(now.lookTexts["b.json"] ?? "{}").state === "cleared"
        },
        {
            what: "the daemon's word on it, the same look, leaves the text the act showed",
            holds: () => now.lookTexts["b.json"] === root.clearedText
        },
        {
            what: "a served terminal look whose session is gone asks no settle; one held does",
            run: () => {
                Sessions.running = [{ address: "HERE01",
                    presence: { session: "s-h", quest: "QEST-H" } }];
                theLauncher.goneTold = 0;
                root.openServed("g", "GONEGG", "QEST-G");
                root.openServed("h", "HERE01", "QEST-H");
            },
            // Asked in order on one socket, so with h's here g's would be too.
            holds: () => root.settles.includes("h") && !root.settles.includes("g")
                && Sessions.wentTo?.address === "HERE01" && theLauncher.goneTold === 1
                && theLauncher.told.join() === "gone, moved on: false"
        }
    ]

    // Opens a served quiet terminal look of `id` on `cell` and `quest`
    // through its History row's own Open, as Joel would.
    function openServed(id, cell, quest) {
        now.lookServed({ held: { id: id, kind: "terminal", title: `Read ${id}`, target: "",
            state: "quiet", session: `s-${id}`, address: cell, quest: quest,
            cell: cell } }, `row:looks-history:${id}`).run();
    }

    // Each step polled for ten seconds before it's said not to hold.
    Timer {
        id: polling

        interval: 50
        repeat: true
        property int left: 200

        onTriggered: {
            const here = root.steps[root.step];
            if (root.tried(here.holds) === true) {
                root.step += 1;
                if (root.step === root.steps.length) {
                    stop();
                    Qt.exit(0);
                    return;
                }
                left = 200;
                root.tried(() => root.steps[root.step].run?.());
            } else if (--left === 0) {
                stop();
                root.tried(() => Expect.expect(here.what, false, `${root.waitingFiles()}, settling`
                    + ` ${JSON.stringify(Object.keys(now.looksSettling))}, asked`
                    + ` ${JSON.stringify(root.settles)}`));
            }
        }
    }

    Component.onCompleted: polling.start()

    // What the cases gave, or false, failing the check, when one threw.
    function tried(cases) {
        try {
            return cases();
        } catch (error) {
            Expect.fail(error.message ?? error);
            polling.stop();
            return false;
        }
    }
}
