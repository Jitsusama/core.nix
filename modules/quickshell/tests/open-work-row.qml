pragma ComponentBehavior: Bound
// Drives the launcher's row for the record of open work
// (modules/open-quests/OpenWork.qml) through Quickshell itself, with the
// launcher shut and niri stood in. Told the page, it is one row, named and
// drawn from the vocabulary, that typing finds by its name and by the
// words Joel would say for what it shows; Return shuts the launcher and
// opens that page through xdg-open and nothing else. Told no page, it
// makes no row. Its side says how many items no live cell holds, heard
// from the file each pass that lays the page writes: over the files the
// page's own program wrote as the check began, of a record just come, one
// three hours old and none; and over one written here as a pass would
// write it, where a pass's date alone makes no new row, a count that moves
// is said to the launcher, a file forty minutes unwritten, as it is heard
// or as it ages with none since, is said as a count that stopped coming,
// and what the program wrote of no record, one
// that reads as no count, and one gone each leave the side empty. It
// exits 0 once every case holds, and otherwise 1, saying which didn't.
import QtQuick
import Quickshell
import Quickshell.Io
import "launcher" as Launcher
import "Fuzzy.js" as Fuzzy
import "Expect.js" as Expect

ShellRoot {
    id: root

    // The launcher as a source reads it, shut, so nothing here is wanted.
    QtObject {
        id: theLauncher

        property bool open: false
        property var held: []
        property string typed: ""
        function wants(source) { return false; }
        function afterFrame(then) { then(); }
    }

    readonly property string page: "http://sites.example:8484/open-work/"
    readonly property string here: Quickshell.env("PWD")

    Launcher.OpenWork {
        id: told

        launcher: theLauncher
        settings: ({ name: "open-work", page: root.page })
    }

    Launcher.OpenWork {
        id: untold

        launcher: theLauncher
        settings: ({ name: "open-work", count: `${root.here}/come/count.json` })
    }

    // Told the count the page's program wrote of a record of nine items
    // just come, and of the same record three hours old.
    Launcher.OpenWork {
        id: come

        launcher: theLauncher
        settings: ({ name: "open-work", page: root.page, count: `${root.here}/come/count.json` })
    }

    Launcher.OpenWork {
        id: old

        launcher: theLauncher
        settings: ({ name: "open-work", page: root.page, count: `${root.here}/old/count.json` })
    }

    // Told a file written here, as a pass would write it.
    Launcher.OpenWork {
        id: moving

        launcher: theLauncher
        settings: ({ name: "open-work", page: root.page, count: `${root.here}/moving/count.json` })
    }

    // How many times the moving row told the launcher its rows changed.
    property int changes: 0
    Connections {
        target: moving

        function onChanged() {
            root.changes += 1;
        }
    }

    // A pass's file: when it ran, in seconds before now, and what it says.
    function pass(ago, fields) {
        return JSON.stringify(Object.assign({ heartbeat: Math.floor(Date.now() / 1000) - ago,
            items: 51, stopped: false }, fields));
    }

    function cases() {
        Expect.same("one row, named as the record is", told.things.map(one => one.name),
            ["Open Work"]);
        const row = told.things[0];
        Expect.same("it says what it is beside the field, and is keyed as its own",
            [row.what, row.key, row.verb], ["page", "open-work:page", "open"]);
        Expect.same("it wears the theme's mark for a document read as a page",
            [row.glyph !== "", row.glyph], [true, Theme.glyph.document]);
        Expect.same("its note says what the page shows", row.note,
            "what's open, and what no cell is carrying");
        Expect.same("typing finds it, by its name, his words for it, and nothing unlike them",
            ["open work", "work", "balls", "dropped", "no owner", "unowned", "ledger",
                "record", "weather"]
                // As the launcher's search asks a row (Fuzzy.js).
                .map(typed => Fuzzy.match(row.keywords ?? row.prepared, typed).score >= 0),
            [true, true, true, true, true, true, true, true, false]);
        Expect.same("it is drawn as an act, in the action's hue", row.hue, "action");
        Expect.same("it shuts the launcher before it opens",
            [row.later, row.stays === true], [true, false]);
        Expect.same("nothing is opened before Return", Niri.spawned, []);
        row.run();
        Expect.same("Return opens the page it was told, and nothing else", Niri.spawned,
            [["xdg-open", root.page]]);
        Expect.same("told no page, it makes no row, and says so once",
            [untold.things.length, untold.unledSaid], [0, 1]);
        Expect.same("told the page, it says nothing of one missing", told.unledSaid, 0);
        Expect.same("told no file for its count, its side is empty", row.side, "");

        Expect.same("a pass's file is taken as when it ran and how many items it counts",
            [told.written(pass(0, {})).items, told.written(pass(0, { items: 0 })).items,
                told.written(pass(0, {})).stopped,
                told.written(pass(0, { heartbeat: 1796800000 })).heartbeat],
            [51, 0, false, 1796800000]);
        Expect.same("one that says the record stopped is taken as that, with no count",
            [told.written(pass(0, { stopped: true })).stopped,
                told.written(pass(0, { stopped: true })).items], [true, null]);
        Expect.same("a pass's word of how many of them are driving or active changes nothing",
            [pass(0, { active: 19 }), pass(0, { active: null }), pass(0, { active: "many" })]
                .map(file => [told.written(file).items, told.written(file).stopped]),
            [[51, false], [51, false], [51, false]]);
        const unread = [pass(0, { items: null }), pass(0, { items: -1 }), pass(0, { items: 1.5 }),
            pass(0, { items: "51" }), pass(0, { items: 2 ** 53 }), pass(0, { stopped: null }),
            pass(0, { stopped: "false" }), pass(0, { heartbeat: null }),
            pass(0, { heartbeat: "now" }), "51", "null", "[]", "not a pass's", ""];
        Expect.same("one that reads as neither is nothing said",
            unread.map(text => told.written(text)), unread.map(() => null));
    }

    // Writes the moving file whole, under another name first, as a pass
    // does; or lays there what the page's program wrote of no record; or
    // removes it. A stage holds only once its writer has ended, so none
    // is started over one still running.
    Process {
        id: writer
    }

    readonly property string file: `${root.here}/moving/count.json`

    function write(text) {
        writer.command = text === null ? ["rm", root.file]
            : ["sh", "-c", 'printf "%s\\n" "$1" > "$2.new" && mv "$2.new" "$2"', "sh", text,
                root.file];
        writer.running = true;
    }

    function writeNone() {
        writer.command = ["sh", "-c", 'cp "$1" "$2.new" && mv "$2.new" "$2"', "sh",
            `${root.here}/none/count.json`, root.file];
        writer.running = true;
    }

    // The moving row as it stood when a stage began, and the changes
    // counted then.
    property var stood: null
    property int changed: 0

    // What waits on a file being heard: each stage does something, then
    // holds once what it waits for is so, within five seconds.
    readonly property var stages: [{
        what: "the count the page's program wrote of a record just come is said at the side",
        does: () => {},
        holds: () => come.side === "9 with no owner" && come.things[0].side === "9 with no owner"
    }, {
        what: "of a record three hours old, that it stopped coming and no count",
        does: () => {},
        holds: () => old.things[0].side === "record stopped coming"
    }, {
        what: "a row told no page hears the count and says nothing",
        does: () => {},
        holds: () => untold.countFile.said?.items === 9 && untold.side === ""
    }, {
        what: "a file not yet written says nothing, and one written is heard",
        does: () => {
            Expect.same("nothing before a pass", moving.things[0].side, "");
            root.write(root.pass(60, { items: 3 }));
        },
        holds: () => moving.things[0].side === "3 with no owner"
    }, {
        what: "a count that moved under the launcher is said to it",
        does: () => {
            root.changed = root.changes;
            root.write(root.pass(30, { items: 4 }));
        },
        holds: () => moving.things[0].side === "4 with no owner" && root.changes > root.changed
    }, {
        what: "a later pass that says the same makes no new row and tells the launcher nothing",
        does: () => {
            root.stood = moving.things[0];
            root.changed = root.changes;
            root.write(root.pass(0, { items: 4 }));
        },
        holds: () => Date.now() / 1000 - moving.countFile.beat < 20
            && moving.things[0] === root.stood && root.changes === root.changed
    }, {
        what: "a record that stopped coming is said as that",
        does: () => root.write(root.pass(0, { stopped: true, items: null })),
        holds: () => moving.things[0].side === "record stopped coming"
    }, {
        what: "a pass a minute short of forty minutes ago still vouches for its count",
        does: () => root.write(root.pass(39 * 60, { items: 5 })),
        holds: () => moving.things[0].side === "5 with no owner"
    }, {
        // Two seconds short of silence, and nothing after it, so the
        // deadline it set says so (as disk.qml's guard). Heard later
        // than that, on a loaded builder, it is silent as it's heard
        // and holds the same.
        what: "with no pass since, forty minutes after one the count is said to have stopped",
        does: () => root.write(root.pass(0, { items: 5,
            heartbeat: Date.now() / 1000 - (40 * 60 - 2) })),
        holds: () => moving.countFile.silent && moving.things[0].side === "count stopped coming"
    }, {
        what: "a pass since is heard",
        does: () => root.write(root.pass(0, { items: 5 })),
        holds: () => moving.things[0].side === "5 with no owner"
    }, {
        what: "one a minute past forty minutes ago is said as a count that stopped coming",
        does: () => root.write(root.pass(41 * 60, { items: 5 })),
        holds: () => moving.countFile.silent && moving.things[0].side === "count stopped coming"
    }, {
        what: "and so is one that said the record stopped, which no pass vouches for either",
        does: () => root.write(root.pass(41 * 60, { stopped: true, items: null })),
        holds: () => moving.countFile.said?.stopped === true && moving.countFile.silent
            && moving.things[0].side === "count stopped coming"
    }, {
        what: "a pass since is heard again",
        does: () => root.write(root.pass(0, { items: 6 })),
        holds: () => moving.things[0].side === "6 with no owner"
    }, {
        what: "a file that reads as no count leaves the side empty",
        does: () => root.write("9 with no owner"),
        holds: () => moving.things[0].side === ""
    }, {
        what: "a pass since is heard once more",
        does: () => root.write(root.pass(0, { items: 7 })),
        holds: () => moving.things[0].side === "7 with no owner"
    }, {
        what: "what the page's program wrote of no record leaves the side empty",
        does: () => root.writeNone(),
        holds: () => moving.things[0].side === ""
    }, {
        what: "a pass since is heard a last time",
        does: () => root.write(root.pass(0, { items: 8 })),
        holds: () => moving.things[0].side === "8 with no owner"
    }, {
        what: "a file gone leaves the side empty",
        does: () => root.write(null),
        holds: () => moving.things[0].side === ""
    }]

    property int at: 0
    property int left: 0

    function begin() {
        try {
            stages[at].does();
        } catch (error) {
            Expect.fail(Expect.thrown(error));
            return;
        }
        left = 500;
        waiting.start();
    }

    Timer {
        id: waiting

        interval: 10
        repeat: true
        onTriggered: {
            const stage = root.stages[root.at];
            let held = false;
            try {
                held = !writer.running && stage.holds();
            } catch (error) {
                stop();
                Expect.fail(`${stage.what}: ${Expect.thrown(error)}`);
                return;
            }
            if (held) {
                stop();
                if (++root.at === root.stages.length)
                    Qt.exit(0);
                else
                    root.begin();
            } else if (--root.left === 0) {
                stop();
                Expect.fail(`${stage.what}: come says "${come.side}", old "${old.side}",`
                    + ` moving "${moving.side}", silent ${moving.countFile.silent}, told of`
                    + ` ${root.changes} changes, the writer running: ${writer.running}`);
            }
        }
    }

    // Run once the shell is loaded and hears an exit: one asked as the
    // root is made is asked of nothing, and the test never ends.
    Timer {
        interval: 1
        running: true
        onTriggered: {
            try {
                root.cases();
                root.begin();
            } catch (error) {
                Expect.fail(Expect.thrown(error));
            }
        }
    }
}
