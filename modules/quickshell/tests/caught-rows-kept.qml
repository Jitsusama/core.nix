pragma ComponentBehavior: Bound
// Drives the rows of what the receptors caught
// (modules/to-do/Caught.qml) through Quickshell itself, over a stand-in for
// the to-do daemon serving its `caught` records, with the launcher shut and
// niri stood in. A review asked is one row, worded and drawn from its
// repository, number and reason, and a call none; Return shuts the launcher
// and opens the change's page through xdg-open. It's a row typing finds,
// "reviews" among its words, and For You is given none of them, however
// many are caught and however each was, so its count counts none. A change
// only linked in Slack is named as linked, not as asked. Shut, a line
// that changes no record makes no row, a change caught anew makes its own
// row alone, and a change's cell named makes that row alone again. A review
// asked on another host, of the same name as GitHub's and alike in every
// word, is a row of its own that opens at its own place, and GitHub's row
// is kept. It exits 0 once every case holds, and otherwise 1, saying which
// didn't.
import QtQuick
import Quickshell
import Quickshell.Io
import "launcher" as Launcher
import "launcher/ForYou.js" as ForYou
import "Fuzzy.js" as Fuzzy
import "Watch.js" as Watch
import "Expect.js" as Expect

ShellRoot {
    id: root

    // The case waited for, by what it waits for.
    property string waiting: "the first row"

    // The launcher as a source reads it, shut, so nothing here is wanted.
    QtObject {
        id: theLauncher

        property bool open: false
        property var held: []
        property string typed: ""
        function wants(source) { return false; }
        function afterFrame(then) { then(); }
    }

    // A record as the to-do daemon serves one, by the change it names, keyed by its
    // source as the daemon keys it (caught.rs), which says review-asked for both.
    function caught(repo, number, fields) {
        const record = Object.assign({ kind: "caught", source: "github", item: "review",
            repo: repo, number: number, reason: "review-asked",
            since: "2026-12-06T20:00:00Z", order: 0, cell: null }, fields);
        return Object.assign({ key: `caught:${record.source}:${repo}#${number}` }, record);
    }
    readonly property var call: ({ key: "caught:calls:evt-7f3a", kind: "caught",
        source: "calls", item: "call", event: "evt-7f3a", reason: "summary-written",
        since: "2026-12-06T19:30:00Z", order: 1, cell: null })

    // The shell's watch, so the daemon can tell it more.
    property var watch: null

    // What the stand-in answers an ask on `socket`: its hello, the review
    // and the call to a watch of caught records, which it keeps to tell
    // more on, and anything else taken.
    function answered(ask, socket) {
        if (ask.ask === "hello")
            return { id: ask.id, version: 1, domain: "to-do", state: "running" };
        if (ask.ask !== "watch" || ask.kind !== "caught")
            return { id: ask.id, ok: true };
        root.watch = { socket: socket, id: ask.id };
        return { id: ask.id, records: [root.caught("jsama/tern", 12, {}), root.call] };
    }

    SocketServer {
        active: true
        path: `${Quickshell.env("XDG_RUNTIME_DIR")}/daemons/to-do.sock`
        handler: Socket {
            id: asked

            parser: SplitParser {
                onRead: line => {
                    asked.write(`${JSON.stringify(root.answered(JSON.parse(line), asked))}\n`);
                    asked.flush();
                }
            }
        }
    }

    // A case that never comes fails by name rather than waiting forever.
    Timer {
        interval: 30000
        running: true
        onTriggered: Expect.fail(`never came: ${root.waiting}`)
    }

    Launcher.Caught {
        id: theCaught

        launcher: theLauncher
        settings: ({ name: "caught" })
    }

    property var before: []
    property int counted: 0
    // When a line was heard, so a case that waits for nothing to be made
    // gives it a moment before counting.
    property real heardAt: 0

    Connections {
        target: theCaught

        function onChangesChanged() {
            root.heardAt = Date.now();
        }
    }

    function rows() {
        return theCaught.things;
    }
    // What For You is given of them, to do or done, as its count reads it
    // (ForYou.js's given); qmllint holds that the source has no `forYou`.
    function givenForYou() {
        const given = ForYou.given([theCaught], Date.now(), "");
        return [given.waiting.length, given.done.length];
    }
    // Whether typing `typed` finds a row, by its name or its words, as the
    // launcher's search asks a row (Fuzzy.js).
    function finds(row, typed) {
        return Fuzzy.match(row.keywords ?? row.prepared, typed).score >= 0;
    }
    function made() {
        return theCaught.tally.rows - root.counted;
    }
    // Counts from here, and tells the watch `change`.
    function tell(change) {
        root.before = rows().slice();
        root.counted = theCaught.tally.rows;
        root.heardAt = 0;
        Watch.tell(root.watch, change);
    }

    // The case waited for looks again every 20 ms until what it waits for
    // has come, and a case that doesn't hold ends the test.
    readonly property var cases: ({
        "the first row": () => root.first(),
        "nothing changed": () => root.unchanged(),
        "another change caught": () => root.another(),
        "a cell named": () => root.celled(),
        "a review asked elsewhere": () => root.elsewhere()
    })
    Timer {
        interval: 20
        repeat: true
        running: true
        onTriggered: root.waiting in root.cases && root.looked(root.cases[root.waiting])
    }
    function looked(look) {
        try {
            look();
        } catch (error) {
            root.waiting = "a failure";
            Expect.fail(error.message);
        }
        return true;
    }

    // The review is one row, and the call none: worded from what it names,
    // drawn so, and opening its page on Return.
    function first() {
        if (root.watch === null || rows().length === 0)
            return;
        root.waiting = "nothing changed";
        const row = rows()[0];
        Expect.same("one row, the review's", rows().map(one => one.name),
            ["Review jsama/tern#12"]);
        Expect.same("it says how it was caught and that no cell has it", row.side,
            "asked of you \u00b7 no cell has this");
        Expect.same("For You is given none of it, to do or done",
            [givenForYou(), row.forYou === undefined], [[0, 0], true]);
        Expect.same("typing finds it, by reviews, its name's words, and nothing unlike them",
            ["reviews", "review tern", "jsama", "pull requests", "weather"]
                .map(typed => finds(row, typed)),
            [true, true, true, true, false]);
        Expect.same("it says what it is beside the field, and is keyed as its own",
            [row.what, row.key], ["change", "caught:jsama/tern#12"]);
        Expect.same("it shuts the launcher before it opens",
            [row.later, row.stays === true], [true, false]);
        const drawer = row.drawer();
        Expect.same("its drawer names it and its page",
            [drawer.title, drawer.facts.map(fact => fact.value).slice(0, 2)],
            ["jsama/tern#12", ["asked of you \u00b7 no cell has this",
                "https://github.com/jsama/tern/pull/12"]]);
        row.run();
        Expect.same("Return opens its page", Niri.spawned,
            [["xdg-open", "https://github.com/jsama/tern/pull/12"]]);
        // The review told again as it was, then the call changed, which the
        // records hear, so the rows are worked out again once both are heard.
        root.tell({ changed: [root.caught("jsama/tern", 12, {})] });
        Watch.tell(root.watch, { changed: [Object.assign({}, root.call,
            { since: "2026-12-06T19:45:00Z" })] });
    }

    // The daemon tells the review again as it was, and a call: no row is
    // made, and the row there is the one there was.
    function unchanged() {
        if (root.heardAt === 0 || Date.now() - root.heardAt < 300)
            return;
        root.waiting = "another change caught";
        Expect.same("no row made for a line that changes nothing", made(), 0);
        Expect.expect("its row kept", rows()[0] === root.before[0], "made anew");
        root.tell({ changed: [root.caught("jsama/kiln", 3, { source: "slack",
            item: "slack-link", since: "2026-12-06T19:00:00Z" })] });
    }

    // A change linked in Slack is its own row, named as linked, the
    // longest waiting first, and the one before is kept.
    function another() {
        if (rows().length < 2)
            return;
        root.waiting = "a cell named";
        Expect.same("linked, and the longest waiting first",
            rows().map(one => [one.name, one.side]),
            [["Look at jsama/kiln#3", "linked in Slack \u00b7 no cell has this"],
                ["Review jsama/tern#12", "asked of you \u00b7 no cell has this"]]);
        Expect.expect("the review before kept", rows()[1] === root.before[0], "made anew");
        Expect.same("one row made for one change caught", made(), 1);
        root.tell({ changed: [root.caught("jsama/tern", 12, { cell: "ABC123" })] });
    }

    // A cell named for the first review makes its row alone again.
    function celled() {
        if (rows()[1]?.side !== "asked of you \u00b7 ABC123 has this")
            return;
        root.waiting = "a review asked elsewhere";
        Expect.expect("the other change's row kept", rows()[0] === root.before[0],
            "made anew");
        Expect.expect("the named one's made again", rows()[1] !== root.before[1], "kept");
        Expect.same("one row made for one cell named", made(), 1);
        // The same name, time and cell as GitHub's, so only where it
        // opens tells the two apart.
        root.tell({ changed: [root.caught("jsama/tern", 12, { source: "reviews",
            item: "review-elsewhere", at: "https://changes.example", cell: "ABC123" })] });
    }

    // A review asked on another host is a row of its own beside GitHub's
    // of the same name, opening at its own place, and GitHub's is kept.
    function elsewhere() {
        if (rows().length < 3)
            return;
        root.waiting = "the end";
        Expect.same("alike in every word, and each a row",
            rows().map(one => [one.name, one.side]),
            [["Look at jsama/kiln#3", "linked in Slack \u00b7 no cell has this"],
                ["Review jsama/tern#12", "asked of you \u00b7 ABC123 has this"],
                ["Review jsama/tern#12", "asked of you \u00b7 ABC123 has this"]]);
        Expect.expect("two rows, not one twice", rows()[1] !== rows()[2], "one row");
        Expect.expect("each keyed by itself", rows()[1].key !== rows()[2].key, "one key");
        Expect.expect("GitHub's row kept", rows()[2] === root.before[1], "made anew");
        Expect.same("one row made for one change caught elsewhere", made(), 1);
        Expect.same("and For You is still given none, three caught three ways",
            [givenForYou(), rows().every(one => finds(one, "reviews"))], [[0, 0], true]);
        rows()[1].run();
        rows()[2].run();
        Expect.same("each opens its own page", Niri.spawned.slice(-2),
            [["xdg-open", "https://changes.example/jsama/tern/pull/12"],
                ["xdg-open", "https://github.com/jsama/tern/pull/12"]]);
        Qt.callLater(() => Qt.exit(0));
    }
}
