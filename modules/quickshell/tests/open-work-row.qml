pragma ComponentBehavior: Bound
// Drives the launcher's row for the record of open work
// (modules/open-quests/OpenWork.qml) through Quickshell itself, with the
// launcher shut and niri stood in. Told the page, it is one row, named and
// drawn from the vocabulary, that typing finds by its name and by the
// words Joel would say for what it shows; Return shuts the launcher and
// opens that page through xdg-open and nothing else. Told no page, it
// makes no row. It exits 0 once every case holds, and otherwise 1, saying
// which didn't.
import QtQuick
import Quickshell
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

    Launcher.OpenWork {
        id: told

        launcher: theLauncher
        settings: ({ name: "open-work", page: root.page })
    }

    Launcher.OpenWork {
        id: untold

        launcher: theLauncher
        settings: ({ name: "open-work" })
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
    }

    // Run once the shell is loaded and hears an exit: one asked as the
    // root is made is asked of nothing, and the test never ends.
    Timer {
        interval: 1
        running: true
        onTriggered: Expect.run(root.cases)
    }
}
